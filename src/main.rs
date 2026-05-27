mod unit; mod world; mod flowfield; mod grid; mod time;

use std::thread::sleep;
use std::time::{Duration};

use macroquad::input::*;
use macroquad::miniquad::window::set_window_size;
use macroquad::math::Vec2;

use crate::{unit::*, world::*, flowfield::*, time::*};

const WORLD_SIZE: (u32, u32) = (60, 45);
const UNIT_COUNT: usize = 32;
const MAP_TILE_SIZE: u32 = 16;


#[macroquad::main("CrowdSim")]
async fn main() {
    set_window_size(
        WORLD_SIZE.0 * MAP_TILE_SIZE, 
        WORLD_SIZE.1 * MAP_TILE_SIZE
    );
    
    let mut world = World::new((WORLD_SIZE.0, WORLD_SIZE.1), MAP_TILE_SIZE);
    let mut all = Vec::new();

    let mut time = TimeManager::new(60.0);
    
    for _ in 0..UNIT_COUNT { all.push(world.spawn_test_unit()); }

    loop {
        time.begin_frame();

        if is_mouse_button_pressed(MouseButton::Right) {
            let dest = Vec2::from(mouse_position());
            let task = Task::Walk {
                destination: dest,
                max_distance: 32.0,
                flow_field: FlowField::new_precomputed(&world.grid, dest),
            };

            world.detask_units(&all);
            world.entask_units(&all, task);
        }
        // if is_mouse_button_pressed(MouseButton::Left) {
        if is_key_pressed(KeyCode::Escape) {
            world.detask_units(&all);
        }

        if is_mouse_button_down(MouseButton::Left) {
            let t = world.grid.position_to_tile(mouse_position().into());
            
            if let Some(i) = world.grid.tile_to_index(t) {
                world.grid.try_set_tile(i, u32::MAX);
            }
            for offset in NEIGHBOURS {
                if let Some(i) = world.grid.tile_to_index(t + offset) {
                    if world.grid[i] > 100u32 { continue; }
                    world.grid.try_set_tile(i, 100u32);
                }
            }
        }

        if is_key_down(KeyCode::LeftControl) { sleep(Duration::from_millis(100)); } // artificial lag for testing        
        
        time.tick(|dt | {
            world.tick(dt);
        });
        
        world.update(&time);

        world.draw(is_key_down(KeyCode::LeftAlt));
        
        macroquad::window::next_frame().await;
    }
}
