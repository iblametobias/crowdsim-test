use macroquad::math::Vec2;
use crate::{unit::*, world::*};

#[test]
fn avoidance_and_collisions() {
    let mut w = World::new((1024, 1024), 16);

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

    for (id1, u1) in w.get_units() {
        assert!(u1.get_position().is_finite());
        
        let r1 = u1.get_radius();
        for (id2, u2) in w.get_units() {
            if id1 == id2 { continue; }

            let r2 = u2.get_radius();


            let min_dist = r1 + r2;

            assert!(u1.distance_squared(u2) >= min_dist * min_dist * 0.99);
        } 
    } 
}