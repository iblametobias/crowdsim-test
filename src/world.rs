use macroquad::math::{UVec2, Vec2, Vec4};
use macroquad::rand::RandGenerator;
use macroquad::{color::*, shapes::*};

use crate::{unit::*, grid::*, timemanager::*, unitmanager::*};

pub struct World {
    world_bounds: Vec2,
    
    pub grid: Grid<u32>,

    pub rng: RandGenerator,

    unit_manager: UnitManager
}

impl World {
    pub fn new(size: UVec2, tile_size: f32) -> Self {
        Self {
            grid: Grid::new(size, tile_size),
            world_bounds: size.as_vec2() * tile_size,
            unit_manager: UnitManager::new(size, tile_size),
            rng: RandGenerator::new(),
        }
    }

    pub fn spawn_unit(&mut self, unit: Unit) -> UnitID {
        self.unit_manager.add_unit(unit)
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
        self.unit_manager.entask_units(task, units);
    }

    pub fn detask_units(&mut self, units: &[UnitID]) {
        self.unit_manager.detask_units(units);
    }

    pub fn update(&mut self, time: &TimeManager) {
        self.unit_manager.update(time);
    }
    
    pub fn tick(&mut self, dt: f32) {
        self.unit_manager.tick(dt, &self.grid);
    }

    pub fn draw(&self) {
        for (index, &tile) in self.grid.into_iter().enumerate() {
            let topleft = self.grid.index_to_position(index);
            let s = tile as f32 / u32::MAX as f32;
            let c = Color::from_vec(Vec4::splat(0.51).lerp(Vec4::splat(0.89), s));
            draw_rectangle(
                topleft.x, topleft.y, 
                self.grid.get_tile_size(), self.grid.get_tile_size(), c
            );
        }

        self.unit_manager.draw();
    }
}