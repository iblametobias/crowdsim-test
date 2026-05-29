use macroquad::math::{IVec2, UVec2, Vec2};
use slotmap::SlotMap;

use crate::{grid::Grid, timemanager::TimeManager, unit::*};

pub struct UnitManager {
    units: SlotMap<UnitID, Unit>,
    tasks: SlotMap<TaskID, Task>,
    grid: Grid<Vec<UnitID>>,
}

impl UnitManager {
    pub fn new(size: UVec2, tile_size: f32) -> Self {
        Self {
            units: SlotMap::with_key(), 
            tasks: SlotMap::with_key(),
            grid: Grid::new(size, tile_size),
        }
    }

    pub fn tick(&mut self, dt: f32, grid: &Grid<u32>) {
        for tile in &mut self.grid {
            tile.clear();
        }
        for (id, unit) in &self.units {
            if let Some(index) = self.grid
                .position_to_index(unit.get_position()) {
                self.grid[index].push(id);
            }
        }

        let tick_results: Vec<(UnitID, UnitTickResult)> = self.units.iter()
            .map(
                |(id, unit)| { (id, unit.compute_tick(id, &self, grid)) }
            ).collect();

        for (id, tick) in tick_results {
            self.units[id].apply_tick(dt, tick);
        }

        for _ in 0..3 {
            self.resolve_unit_collisions();
            self.resolve_grid_collisions(grid);
        }
    }

    pub fn update(&mut self, time: &TimeManager) {
        for unit in self.units.values_mut() {
            unit.update(time);
        }
    }

    pub fn draw(&self) {
        for unit in self.units.values() {
            unit.draw();
        }
    }

    pub fn resolve_unit_collisions(&mut self) {
        let ids: Vec<_> = self.units.keys().collect();

        for id_a in ids {
            let r = 2.0 * self.units[id_a].get_radius();
            let neighbours: Vec<_> = self.get_ids_near(id_a, r).collect();

            for id_b in neighbours {
                let [a, b] = self.units.get_disjoint_mut([id_a, id_b]).unwrap();
                a.resolve_unit_collision(b);
            }
        }
    }

    pub fn resolve_grid_collisions(&mut self, grid: &Grid<u32>) {
        for (_, unit) in self.units.iter_mut() {
            let p = unit.get_position();
            let r = Vec2::splat(unit.get_radius());
            
            let delta = p.clamp(r, grid.world_bounds() - r) - p;
            unit.translate(delta);
            
            unit.resolve_grid_collision(grid);
        }
    }

    pub fn get_units_near(&self, id: UnitID, max_distance: f32) -> impl Iterator<Item = &Unit> + '_ {
        self.get_ids_near(id, max_distance).map(|id| &self.units[id])
    }

    pub fn get_ids_near(&self, id: UnitID, max_distance: f32) -> impl Iterator<Item = UnitID> + '_ {
        let u = &self.units[id];

        let r = Vec2::splat(max_distance);
        let pos = u.get_position();

        let min = self
            .grid
            .position_to_tile(pos - r)
            .max(IVec2::ZERO);

        let max = self
            .grid
            .position_to_tile(pos + r)
            .min(self.grid.get_size() - IVec2::ONE);

        (min.y..=max.y).flat_map(move |y| {
            (min.x..=max.x).flat_map(move |x| {
                let tile = IVec2::new(x, y);

                self.grid
                    .get(tile)
                    .into_iter()
                    .flat_map(|units| units.iter().copied())
            })
        }).filter(move |&other| {
            other != id &&
            self.units[other].distance_squared(u)
            <= max_distance * max_distance
        })
    }

    pub fn get_task(&self, id: TaskID) -> Option<&Task> {
        self.tasks.get(id)
    }

    pub fn get(&self, id: UnitID) -> Option<&Unit> {
        self.units.get(id)
    }

    pub fn get_mut(&mut self, id: UnitID) -> Option<&mut Unit> {
        self.units.get_mut(id)
    }

    pub fn add_unit(&mut self, unit: Unit) -> UnitID {
        self.units.insert(unit)
    }

    pub fn remove_unit(&mut self, id: UnitID) {
        self.units.remove(id);
    }

    pub fn entask_units(&mut self, task: Task, units: &[UnitID]) -> TaskID {
        let taskid = self.tasks.insert(task);

        for &id in units {
            self.units[id].add_task(taskid);
        }

        taskid
    }

    pub fn detask_units(&mut self, units: &[UnitID]) {
        for &id in units {
            self.units[id].clear_tasks();
        }
    }
}