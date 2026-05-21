mod unit; mod world; mod flowfield; mod grid;

use std::time::{Instant};

use macroquad::{input::*, color::*, text::*};
use macroquad::miniquad::window::set_window_size;
use macroquad::math::Vec2;

use crate::{unit::*, world::*, flowfield::*};

const WORLD_SIZE: (u32, u32) = (60, 45);
const UNIT_COUNT: usize = 128;
const MAP_TILE_SIZE: u32 = 16;

#[macroquad::main("CrowdSim")]
async fn main() {
    set_window_size(
        WORLD_SIZE.0 * MAP_TILE_SIZE, 
        WORLD_SIZE.1 * MAP_TILE_SIZE
    );
    
    let mut world = World::new((WORLD_SIZE.0, WORLD_SIZE.1), MAP_TILE_SIZE);
    let mut all = Vec::new();

    let mut update_times = Vec::new();
    let mut last_update_time_ms = 0f32;
    let mut last_text_update = Instant::now();

    prevent_quit();
    
    for _ in 0..UNIT_COUNT { all.push(world.spawn_test_unit()); }

    loop {
        if is_quit_requested() {
            let avg_update_time = update_times
                .iter().sum::<f32>() / update_times.len() as f32;
            println!("Average world update time: {:.2} ms", avg_update_time);
            break;
        }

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

        if is_mouse_button_down(MouseButton::Left) &&
           let Some(t) = world.grid.position_to_index(mouse_position().into()) {
            world.grid.try_set_tile(t, 100000u32);
        }
        
        let t = Instant::now();
        world.update();
        let update_time_ms = t.elapsed().as_secs_f32() * 1000.0;
        update_times.push(update_time_ms);

        if last_text_update.elapsed().as_millis() > 200 {
            last_text_update = Instant::now();
            last_update_time_ms = update_time_ms;
        } 

        world.draw(is_key_down(KeyCode::LeftAlt));

        draw_text(
            format!("World update time {:.2} ms", last_update_time_ms).as_str(), 
            12.0, 32.0, 40.0, WHITE
        );
        
        macroquad::window::next_frame().await;
    }
}
