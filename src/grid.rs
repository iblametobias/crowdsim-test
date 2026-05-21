use std::ops::Index;

use macroquad::math::{Vec2, IVec2};

pub struct Grid {
    pub grid_size: IVec2,
    pub tile_size: f32,
    tiles: Vec<u32>,
}

impl Grid {
    pub fn new(size: (u32, u32), tile_size: u32) -> Self {
        Self {
            grid_size: (size.0 as i32, size.1 as i32).into(), tile_size: tile_size as f32,
            tiles: vec![0; (size.0 * size.1) as usize]
        }
    }

    pub fn tile_to_index(&self, tile: IVec2) -> Option<usize> {
        if !self.in_bounds(tile) { return None; }
        Some((tile.y * self.grid_size.x + tile.x) as usize)
    }

    pub fn tile_to_position(&self, tile: IVec2) -> Vec2 {
        tile.as_vec2() * self.tile_size
    }

    pub fn index_to_position(&self, index: usize) -> Vec2 {
        self.tile_to_position(self.index_to_tile(index))
    }

    pub fn index_to_tile(&self, index: usize) -> IVec2 {    
        IVec2::new(index as i32 % self.grid_size.x, index as i32 / self.grid_size.x)
    }

    pub fn position_to_tile(&self, position: Vec2) -> IVec2 {
        position.div_euclid(Vec2::splat(self.tile_size)).as_ivec2()
    }

    pub fn position_to_index(&self, position: Vec2) -> Option<usize> {
        self.tile_to_index(self.position_to_tile(position))
    }

    pub fn in_bounds(&self, tile: IVec2) -> bool {
        0 <= tile.x && tile.x < self.grid_size.x && 0 <= tile.y && tile.y < self.grid_size.y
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