use std::{cmp::Reverse, collections::BinaryHeap};

use macroquad::prelude::*;
use slotmap::SlotMap;

use crate::unit::*;

pub struct World {
    grid_size: (u32, u32),
    tile_size: u32,
    world_size: (f32, f32),

    pub tiles: Vec<u32>,

    units: SlotMap<UnitID, Unit>,
    tasks: SlotMap<TaskID, Task>,

    rng: rand::RandGenerator,
}

impl World {
    pub fn new(size: (u32, u32), tile_size: u32) -> Self {
        Self {
            grid_size: size,
            tile_size: tile_size,
            tiles: vec![0; (size.0 * size.1) as usize],
            world_size: (
                (size.0 * tile_size) as f32, 
                (size.1 * tile_size) as f32
            ),
            units: SlotMap::with_key(), 
            tasks: SlotMap::with_key(),
            rng: rand::RandGenerator::new(),
        }
    }

    pub fn get_units_near(&self, unitid: UnitID, max_distance: f32) -> impl Iterator<Item = &Unit> {
        let unit = self.units.get(unitid).unwrap();
        let max_distance_squared = max_distance * max_distance;

        self.units.iter()
            .filter(
                move |&(id, u)| {
                    u.distance_squared(unit) <= max_distance_squared && id != unitid
                }
            )
            .map(|(_, u)| u)
    }

    pub fn spawn_unit(&mut self, unit: Unit) -> UnitID {
        self.units.insert(unit)
    }

    pub fn spawn_test_unit(&mut self) -> UnitID {
        let unit = Unit::new(
            Vec2 { 
            x: self.rng.gen_range(0.0, self.world_size.0 as f32), 
            y: self.rng.gen_range(0.0, self.world_size.1 as f32) },
            UnitStats::TEST0
        );

        self.spawn_unit(unit)
    }

    pub fn entask_units(&mut self, units: &[UnitID], task: Task) {
        let taskid = self.tasks.insert(task);
        for &id in units {
            if let Some(unit) = self.units.get_mut(id) {
                unit.add_task(taskid);
            }
        }
    }

    pub fn detask_units(&mut self, units: &[UnitID]) {
        for &id in units {
            if let Some(unit) = self.units.get_mut(id) {
                unit.clear_tasks();
            }
        }
    }

    pub fn get_task(&self, taskid: TaskID) -> Option<&Task> {
        self.tasks.get(taskid)
    }

    pub fn update(&mut self) {
        let update_results: Vec<(UnitID, UnitUpdateResult)> = self.units.iter()
            .map(
                |(id, unit)| { (id, unit.compute_update(id, &self)) }
            ).collect();

        for (id, update) in update_results {
            if let Some(unit) = self.units.get_mut(id) {
                unit.apply_update(update);
            }
        }
    }

    pub fn draw(&self) {
        for (index, &tile) in self.tiles.iter().enumerate() {
            let topleft = self.index_to_position(index);
            let c = match tile {
                u32::MAX => WHITE,
                _ => GRAY
            };
            draw_rectangle(
                topleft.x, topleft.y, 
                self.tile_size as f32, self.tile_size as f32, c
            );
        }

        if let Some(
            Task::Walk {
                destination: _,
                max_distance: _,
                flow_field
            }) = self.tasks.values().last() && is_key_down(KeyCode::LeftAlt) {
            flow_field.draw(self);
        }

        for unit in self.units.values() {
            unit.draw();
        }
    }

    pub fn tile_to_index(&self, tile: UVec2) -> usize {
        (tile.y * self.grid_size.0) as usize + tile.x as usize
    }

    pub fn tile_to_position(&self, tile: UVec2) -> Vec2 {
        Vec2::new((tile.x * self.tile_size) as f32, (tile.y * self.tile_size) as f32)
    }

    pub fn index_to_position(&self, index: usize) -> Vec2 {
        self.tile_to_position(self.index_to_tile(index))
    }

    pub fn index_to_tile(&self, index: usize) -> UVec2 {    
        UVec2::new(index as u32 % self.grid_size.0, index as u32 / self.grid_size.0)
    }

    pub fn position_to_tile(&self, position: Vec2) -> UVec2 {
        UVec2::new(position.x as u32 / self.tile_size, position.y as u32 / self.tile_size)
    }

    pub fn position_to_index(&self, position: Vec2) -> usize {
        self.tile_to_index(self.position_to_tile(position))
    }

    pub fn in_bounds(&self, tile: UVec2) -> bool {
        tile.x < self.grid_size.0 && tile.y < self.grid_size.1
    }
}

const NEIGHBOURS: [IVec2; 8] = [
    IVec2 { x:  1, y:  0 },
    IVec2 { x: -1, y:  0 },
    IVec2 { x:  0, y:  1 },
    IVec2 { x:  0, y: -1 },
    IVec2 { x:  1, y:  1 },
    IVec2 { x: -1, y: -1 },
    IVec2 { x: -1, y:  1 },
    IVec2 { x:  1, y: -1 },
];

pub struct FlowField {
    directions: Vec<Vec2>,
    costs: Vec<u32>,
    queue: BinaryHeap<(Reverse<u32>, usize)>
}

impl FlowField {
    pub fn new(world: &World, start_point: Vec2) -> Self {
        let start_tile = world.position_to_index(start_point);

        let mut queue = BinaryHeap::new();
        queue.push((Reverse(0u32), start_tile));

        let mut costs = vec![u32::MAX; world.tiles.len()];
        costs[start_tile] = 0;

        Self {
            directions: vec![Vec2::ZERO; world.tiles.len()],
            costs,
            queue,
        }
    }

    pub fn new_precomputed(world: &World, start_point: Vec2) -> Self {
        let mut s = Self::new(world, start_point);
        s.compute(world, None);
        s
    }

    pub fn compute(&mut self, world: &World, max_steps: Option<usize>) {
        let max_steps = max_steps.unwrap_or(usize::MAX);

        let mut steps = 0;

        while let Some((Reverse(cost), current)) = self.queue.pop() {
            if cost > self.costs[current] { continue; }

            let current_pos = world.index_to_tile(current).as_ivec2();

            for offset in NEIGHBOURS {
                let next_pos = current_pos + offset;
                if next_pos.x < 0 || next_pos.y < 0 { continue; }
                let next_pos = next_pos.as_uvec2();
                if !world.in_bounds(next_pos) { continue; }

                let next = world.tile_to_index(next_pos);
                let tile_cost = world.tiles[next];
                
                if tile_cost == u32::MAX { continue; }

                let movement_cost = (offset.as_vec2().length() * 10.0) as u32;

                let new_cost = cost + movement_cost + tile_cost;
                if new_cost < self.costs[next] {
                    self.costs[next] = new_cost;

                    self.queue.push((Reverse(new_cost), next));

                    self.directions[next] = (current_pos - next_pos.as_ivec2())
                        .as_vec2()
                        .normalize_or_zero();
                }
            }
            steps += 1;
            if steps >= max_steps { break; }
        }
    }

    pub fn try_get_direction(&self, world: &World, position: Vec2) -> Option<Vec2> {
        let t = world.position_to_index(position);
        if self.costs[t] == u32::MAX { return None; }

        Some(self.directions[t])
    }

    fn draw(&self, world: &World) {
        let scale = 4f32;
        for (i, &dir) in self.directions.iter().enumerate() {
            let center = world.index_to_position(i)
                 + UVec2::new(world.tile_size, world.tile_size).as_vec2() * 0.5;

            let tip = center + dir * scale;
            let back1 = center - (dir + dir.perp()) * scale;
            let back2 = center - (dir - dir.perp()) * scale;

            draw_triangle(tip, back1, back2, BLACK);
        }
    }
}