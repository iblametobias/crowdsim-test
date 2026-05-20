use std::ops::Index;

use macroquad::prelude::*;
use slotmap::SlotMap;
use itertools::Itertools;

use crate::unit::*;

pub struct Grid {
    pub grid_size: (u32, u32),
    pub tile_size: u32,
    tiles: Vec<u32>,
}

impl Grid {
    pub fn new(size: (u32, u32), tile_size: u32) -> Self {
        Self {
            grid_size: size, tile_size,
            tiles: vec![0; (size.0 * size.1) as usize]
        }
    }

    pub fn tile_to_index(&self, tile: UVec2) -> usize {
        (tile.y * self.grid_size.0 + tile.x) as usize
    }

    pub fn tile_to_position(&self, tile: UVec2) -> Vec2 {
        tile.as_vec2() * self.tile_size as f32
    }

    pub fn index_to_position(&self, index: usize) -> Vec2 {
        self.tile_to_position(self.index_to_tile(index))
    }

    pub fn index_to_tile(&self, index: usize) -> UVec2 {    
        UVec2::new(index as u32 % self.grid_size.0, index as u32 / self.grid_size.0)
    }

    pub fn position_to_tile(&self, position: Vec2) -> UVec2 {
        position.as_uvec2() / self.tile_size
    }

    pub fn position_to_index(&self, position: Vec2) -> usize {
        self.tile_to_index(self.position_to_tile(position))
    }

    pub fn in_bounds(&self, tile: UVec2) -> bool {
        tile.x < self.grid_size.0 && tile.y < self.grid_size.1
    }

    pub fn try_set_tile(&mut self, index: usize, value: u32) {
        self.tiles[index] = value;
    }

    pub fn iter(&self) -> impl Iterator<Item = &u32> {
        self.tiles.iter()
    }
}

impl Index<usize> for Grid {
    type Output = u32;
    fn index(&self, index: usize) -> &Self::Output {
        &self.tiles[index]
    }
}

pub struct World {
    world_bounds: (f32, f32),
    
    pub grid: Grid,

    units: SlotMap<UnitID, Unit>,
    tasks: SlotMap<TaskID, Task>,

    rng: rand::RandGenerator,
}

impl World {
    pub fn new(size: (u32, u32), tile_size: u32) -> Self {
        Self {
            grid: Grid::new(size, tile_size),
            world_bounds: (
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
            x: self.rng.gen_range(0.0, self.world_bounds.0 as f32), 
            y: self.rng.gen_range(0.0, self.world_bounds.1 as f32) },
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

        for _ in 0..3 {
            self.resolve_unit_collisions();
            self.resolve_grid_collisions();
        }
    }

    // temporary collision solver before i implement spacial hashing and an UnitManager to clean everything up
    fn resolve_unit_collisions(&mut self) {
        let ids: Vec<UnitID> = self.units.keys().collect();

        for (&id_a, &id_b) in ids.iter().tuple_combinations() {
            let Some([a, b]) = self.units
                .get_disjoint_mut([id_a, id_b]) else { continue };
    
            Self::resolve_unit_collision(a, b);
        }
    }
    
    fn resolve_unit_collision(a: &mut Unit, b: &mut Unit) {
        let diff = a.get_position() - b.get_position();
        let dir = diff.normalize_or(Vec2::X); 
        
        let collision = a.get_radius() + b.get_radius() - diff.length();
        
        if collision <= 0.0 { return; }
        
        a.translate(dir *  collision);
        b.translate(dir * -collision);
    }

    fn resolve_grid_collisions(&mut self) {
        for (_, unit) in self.units.iter_mut() {
            Self::resolve_grid_collision(&self.grid, unit);
        }
    }
    
    fn resolve_grid_collision(grid: &Grid, unit: &mut Unit) {
        let radius = unit.get_radius();

        let min = unit.get_position() - Vec2::splat(radius);
        let max = unit.get_position() + Vec2::splat(radius);

        let min_tile = grid.position_to_tile(min);
        let max_tile = grid.position_to_tile(max);

        for y in min_tile.y..=max_tile.y {
            for x in min_tile.x..=max_tile.x {
                let t = UVec2::new(x, y);

                if !grid.in_bounds(t) { continue; }
                if grid[grid.tile_to_index(t)] == 0 { continue; }

                Self::resolve_unit_tile(grid, unit, t);
            }
        }
    }

    fn resolve_unit_tile(grid: &Grid, unit: &mut Unit, t: UVec2) {
        let tile_min = grid.tile_to_position(t);
        let tile_max = grid.tile_to_position(t) + Vec2::splat(grid.tile_size as f32);
        let closest = unit.get_position().clamp(tile_min, tile_max);

        let delta = unit.get_position() - closest;
        let dist_sq = delta.length_squared();

        let radius = unit.get_radius();

        if dist_sq >= radius * radius || dist_sq == 0.0 {
            return;
        }

        let dist = dist_sq.sqrt();
        let normal = delta / dist;

        let collision = radius - dist;

        unit.translate(normal * collision);
    }

    pub fn draw(&self) {
        for (index, &tile) in self.grid.iter().enumerate() {
            let topleft = self.grid.index_to_position(index);
            let c = match tile {
                0 => GRAY,
                _ => WHITE,
            };
            draw_rectangle(
                topleft.x, topleft.y, 
                self.grid.tile_size as f32, self.grid.tile_size as f32, c
            );
        }

        if let Some(
            Task::Walk {
                destination: _,
                max_distance: _,
                flow_field
            }) = self.tasks.values().last() && is_key_down(KeyCode::LeftAlt) {
            flow_field.draw(&self.grid);
        }

        for unit in self.units.values() {
            unit.draw();
        }
    }
}
