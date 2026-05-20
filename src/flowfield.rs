use std::{cmp::Reverse, collections::BinaryHeap};

use macroquad::prelude::*;

use crate::world::*;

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
    pub fn new(grid: &Grid, start_point: Vec2) -> Self {
        let start_tile = grid.position_to_index(start_point);
        let size = (grid.grid_size.0 * grid.grid_size.1) as usize;

        let mut queue = BinaryHeap::new();
        queue.push((Reverse(0u32), start_tile));

        let mut costs = vec![u32::MAX; size];
        costs[start_tile] = 0;

        Self {
            directions: vec![Vec2::ZERO; size],
            costs, queue,
        }
    }

    pub fn new_precomputed(grid: &Grid, start_point: Vec2) -> Self {
        let mut s = Self::new(grid, start_point);
        s.compute(grid, None);
        s
    }

    pub fn compute(&mut self, grid: &Grid, max_steps: Option<usize>) {
        let max_steps = max_steps.unwrap_or(usize::MAX);

        let mut steps = 0;

        while let Some((Reverse(cost), current)) = self.queue.pop() {
            if cost > self.costs[current] { continue; }

            let current_pos = grid.index_to_tile(current).as_ivec2();

            for offset in NEIGHBOURS {
                let next_pos = current_pos + offset;
                if next_pos.x < 0 || next_pos.y < 0 { continue; }
                let next_pos = next_pos.as_uvec2();
                if !grid.in_bounds(next_pos) { continue; }

                let next = grid.tile_to_index(next_pos);
                let tile_cost = grid[next];
                
                if tile_cost == u32::MAX { continue; }

                let movement_cost = (offset.as_vec2().length() * 10.0) as u32;

                let new_cost = cost + movement_cost + tile_cost;
                if new_cost < self.costs[next] {
                    self.costs[next] = new_cost;

                    self.queue.push((Reverse(new_cost), next));

                    self.directions[next] = (current_pos - next_pos.as_ivec2())
                        .as_vec2().normalize_or_zero();
                }
            }
            steps += 1;
            if steps >= max_steps { break; }
        }
    }

    pub fn try_get_direction(&self, grid: &Grid, position: Vec2) -> Option<Vec2> {
        if position.x < 0.0 || position.y < 0.0
            || !grid.in_bounds(grid.position_to_tile(position)) { return None; }

        let t = grid.position_to_index(position);
        if self.costs[t] == u32::MAX { return None; }

        Some(self.directions[t])
    }

    pub fn draw(&self, grid: &Grid) {
        let scale = 4f32;
        for (i, &dir) in self.directions.iter().enumerate() {
            let center = grid.index_to_position(i)
                 + Vec2::splat(grid.tile_size as f32) * 0.5;

            let tip = center + dir * scale;
            let back1 = center - (dir + dir.perp()) * scale;
            let back2 = center - (dir - dir.perp()) * scale;

            draw_triangle(tip, back1, back2, BLACK);
        }
    }
}