use macroquad::math::{IVec2, Vec2, Vec4};
use macroquad::rand::RandGenerator;
use macroquad::{color::*, shapes::*};

use slotmap::SlotMap;
use itertools::Itertools;

use crate::{unit::*, grid::*, time::*};


pub struct World {
    world_bounds: Vec2,
    
    pub grid: Grid,

    units: SlotMap<UnitID, Unit>,
    tasks: SlotMap<TaskID, Task>,

    pub rng: RandGenerator,
}

impl World {
    pub fn new(size: (u32, u32), tile_size: u32) -> Self {
        Self {
            grid: Grid::new(size, tile_size),
            world_bounds: (
                (size.0 * tile_size) as f32, 
                (size.1 * tile_size) as f32
            ).into(),
            units: SlotMap::with_key(), 
            tasks: SlotMap::with_key(),
            rng: RandGenerator::new(),
        }
    }

    pub fn get_units(&self) -> &SlotMap<UnitID, Unit> {
        &self.units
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

    pub fn spawn_random_test_unit(&mut self) -> UnitID {
        let unit = Unit::new(
            Vec2 { 
                x: self.rng.gen_range(0.0, self.world_bounds.x / 2 as f32), 
                y: self.rng.gen_range(0.0, self.world_bounds.y / 2 as f32), 
            }, UnitStats::TEST0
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
        let dir = diff.normalize_or(Vec2::ONE); 
        
        let collision = a.get_radius() + b.get_radius() - diff.length();
        
        if collision <= 0.0 { return; }
        
        a.translate(dir *  collision * 0.5);
        b.translate(dir * -collision * 0.5);
    }

    fn resolve_grid_collisions(&mut self) {
        for (_, unit) in self.units.iter_mut() {
            let p = unit.get_position();
            let r = Vec2::splat(unit.get_radius());
            
            let delta = p.clamp(r, self.world_bounds - r) - p;
            unit.translate(delta);
            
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
                let t = IVec2::new(x, y);
                let Some(idx) = grid.tile_to_index(t) else { continue; };

                if grid[idx] != u32::MAX { continue; }
                
                unit.resolve_tile_collision(grid, t);
            }
        }
    }

    pub fn update(&mut self, time: &TimeManager) {
        for unit in self.units.values_mut() {
            unit.update(time);
        }
    }
    
    pub fn tick(&mut self, dt: f32) {
        let update_results: Vec<(UnitID, UnitTickResult)> = self.units.iter()
            .map(
                |(id, unit)| { (id, unit.compute_tick(id, &self)) }
            ).collect();
    
        for (id, update) in update_results {
            if let Some(unit) = self.units.get_mut(id) {
                unit.apply_tick(dt, update);
            }
        }
        
        for _ in 0..3 {
            self.resolve_unit_collisions();
            self.resolve_grid_collisions();
        }
    }

    pub fn draw(&self, draw_flowfield: bool) {
        for (index, &tile) in self.grid.iter().enumerate() {
            let topleft = self.grid.index_to_position(index);
            let s = tile as f32 / u32::MAX as f32;
            let c = Color::from_vec(Vec4::splat(0.51).lerp(Vec4::splat(0.89), s));
            draw_rectangle(
                topleft.x, topleft.y, 
                self.grid.tile_size as f32, self.grid.tile_size as f32, c
            );
        }

        if draw_flowfield && let Some(
            Task::Walk {
                destination: _,
                max_distance: _,
                flow_field
            }) = self.tasks.values().last() {
            flow_field.draw(&self.grid);
        }

        for unit in self.units.values() {
            unit.draw();
        }
    }
}