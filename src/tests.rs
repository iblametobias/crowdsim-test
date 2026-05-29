use macroquad::math::Vec2;
use crate::{unit::*, world::*};

#[test]
fn avoidance_and_collisions() {
    let mut w = World::new((1024, 1024).into(), 16.0);

    for _ in 0..64 {
        let u = Unit::new(
            Vec2::new(
                w.rng.gen_range(0.0, 64.0),
                w.rng.gen_range(0.0, 64.0)
            ),
            UnitStats::TEST0
        );
        w.spawn_unit(u);
    }

    let tick = 1.0 / 60.0;
    for _ in 0..600 {
        w.tick(tick);
    }

    todo!();
}