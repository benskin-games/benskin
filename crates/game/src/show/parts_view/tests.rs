use std::f32::consts::TAU;

use super::bent::{BENT, EDGE, around, buckled};
use super::*;

#[test]
fn every_broken_part_shows() {
    for part in Part::ALL {
        let shows = REPLACED.iter().any(|it| it.0 == part)
            || BENT.iter().any(|it| it.0 == part)
            || part == Part::Shocks;
        assert!(shows, "{part:?}");
    }
}

#[test]
fn a_bent_part_still_hangs_from_what_holds_it() {
    for (_, name, held, turn) in BENT {
        let bent = around(held, turn);
        assert!((bent * held).distance(held) < 1e-6, "{name}");
        assert!(bent.rotation.angle_between(Quat::IDENTITY) > 0.2, "{name}");
    }
}

#[test]
fn a_buckled_wheel_keeps_its_hub_and_loses_its_shape() {
    assert_eq!(buckled(Vec3::new(0.0, 0.0, 0.03)), Vec3::new(0.0, 0.0, 0.03));
    let edge = (0..36u8).map(|step| Vec2::from_angle(f32::from(step) / 36.0 * TAU) * EDGE);
    let edge: Vec<_> = edge.map(|at| buckled(at.extend(0.0))).collect();
    let far = |at: &Vec3| at.xy().length();
    let out = edge.iter().map(|at| at.z.abs()).fold(0.0, f32::max);
    assert!(edge.iter().any(|at| far(at) < EDGE - 0.04) && (0.06..0.08).contains(&out));
    assert!(edge.iter().all(|at| far(at) <= EDGE + 1e-4), "it would go into the ground");
}
