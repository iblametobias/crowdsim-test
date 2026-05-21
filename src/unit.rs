use std::collections::VecDeque;

use macroquad::math::Vec2;
use macroquad::time::get_frame_time;
use macroquad::{shapes::*, color::*};
use slotmap::new_key_type;

use crate::{flowfield::*, world::*};

#[derive(Debug)]
pub struct Unit {
    position: Vec2,
    velocity: Vec2,
    tasks: VecDeque<TaskID>,
    stats: UnitStats,
}

impl Unit {
    pub fn new(position: Vec2, stats: UnitStats) -> Self {
        Self { position, velocity: Vec2::ZERO, stats, tasks: VecDeque::new() }
    }

    pub fn compute_update(&self, self_id: UnitID, world: &World) -> UnitUpdateResult {
        let mut result = UnitUpdateResult::default();

        let mut avoidance = Vec2::ZERO;

        for unit in world.get_units_near(self_id, self.stats.avoidance_view_range) {
            let rel_pos = unit.position - self.position;
            let rel_vel = unit.velocity - self.velocity;
            let rel_speed_sq = rel_vel.length_squared();

            if rel_speed_sq < 0.0001 { continue; }
            
            let t = (-rel_pos.dot(rel_vel) / rel_speed_sq)
                .clamp(0.0, self.stats.avoidance_prediction_time);
    
            let safe_dist = self.stats.radius + unit.stats.radius + self.stats.avoidance_margin;
            
            let future_offset = rel_pos + rel_vel * t;
            let future_dist = future_offset.length();
    
            if future_dist < safe_dist {
                let strength = 1.0 - future_dist / safe_dist;
                avoidance += -future_offset.normalize_or_zero() * strength;
            }
        }

        let task_movement = if let Some(task_result) = self.get_current_taskid()
            .and_then( |&taskid| world.get_task(taskid))
            .map( |task| task.get_task_result(self, world)) {
                result.completed_tasks += task_result.completed as u8;
                task_result.move_direction
        } else { Vec2::ZERO };
    
        result.movement = task_movement + avoidance * self.stats.avoidance_priority;

        result
    }

    pub fn apply_update(&mut self, update: UnitUpdateResult) {
        for _ in 0..update.completed_tasks { self.tasks.pop_front(); }
                
        let dt = get_frame_time();
        

        self.velocity += update.movement.clamp_length_max(1.0) * self.stats.acceleration * dt;
        self.velocity /= 1.0 + self.stats.drag * dt;
        self.velocity = self.velocity.clamp_length_max(self.stats.speed);
        self.position += self.velocity * dt;

    }

    pub fn draw(&self) {
        draw_circle(
            self.position.x, self.position.y, self.stats.radius,
            Color::new(1.0, 1.0, 1.0, 1.0)
        );
    }

    pub fn get_current_taskid(&self) -> Option<&TaskID> {
        self.tasks.front()
    }

    pub fn add_task(&mut self, taskid: TaskID) {
        self.tasks.push_back(taskid);
    }

    pub fn clear_tasks(&mut self) {
        self.tasks.clear();
    }

    pub fn distance_squared(&self, other: &Self) -> f32 {
        (self.position - other.position).length_squared()
    }

    pub fn get_radius(&self) -> f32 {
        self.stats.radius
    }

    pub fn get_position(&self) -> Vec2 {
        self.position
    }

    pub fn translate(&mut self, offset: Vec2) {
        self.velocity += offset;
    }
}

#[derive(Debug)]
pub struct UnitStats {
    pub speed: f32,
    pub acceleration: f32,
    pub drag: f32,
    pub radius: f32,
    pub avoidance_view_range: f32,
    pub avoidance_priority: f32,
    pub avoidance_margin: f32,
    pub avoidance_prediction_time: f32,
}

impl UnitStats {
    pub const TEST0: Self = Self {
        speed: 120.0,
        acceleration: 500.0,
        drag: 6.0,
        radius: 5.0,
        avoidance_view_range: 64.0,
        avoidance_priority: 3.0,
        avoidance_margin: 8.0,
        avoidance_prediction_time: 0.6,
    };
}

pub enum Task {
    Walk { destination: Vec2, max_distance: f32, flow_field: FlowField }
}

impl Task {
    fn get_task_result(&self, unit: &Unit, world: &World) -> TaskResult {
        match self {
            Self::Walk {
                destination,
                max_distance,
                flow_field,
            } => {
                let destination = *destination;
                let max_distance = *max_distance;

                let mut result = TaskResult::default();

                let diff = destination - unit.position;

                if diff.length() < max_distance {
                    result.completed = true;
                } else {
                    result.move_direction = flow_field
                        .try_get_direction(&world.grid, unit.position)
                        .unwrap_or(diff.normalize_or_zero());
                }

                result
            }
        }
    }
}

#[derive(Default)]
struct TaskResult {
    completed: bool,
    move_direction: Vec2,
}

#[derive(Default, Debug)]
pub struct UnitUpdateResult {
    movement: Vec2,
    completed_tasks: u8,
}

new_key_type! { pub struct UnitID; }
new_key_type! { pub struct TaskID; }