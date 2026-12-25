use benskin_sim::quality::Level;

use super::*;
use crate::{street, town};

/// How bright each of these lamps is for a camera at `x`, `z`.
fn shares(lamps: &[map::StreetLamp], x: f32, z: f32, at_once: u8) -> Vec<f32> {
    let away = |lamp: &map::StreetLamp| (lamp.at.0 - x).hypot(lamp.at.1 - z);
    let reach = reach_of_lamps(lamps.iter().map(away), at_once);
    lamps.iter().map(|lamp| share_at(away(lamp), reach, LIGHTS_UP_OVER)).collect()
}

#[test]
fn no_level_lights_more_lamps_than_it_can_pay_for() {
    let lamps = street::map().lamps();
    for level in Level::ALL {
        let at_once = level.settings().street_lamps;
        for metre in -300..=300i16 {
            let metre = f32::from(metre);
            for (x, z) in [(0.0, metre), (metre, -150.0), (metre, 90.0), (120.0, metre)] {
                let lit = shares(&lamps, x, z, at_once).into_iter().filter(|share| *share > 0.0);
                assert!(lit.count() <= usize::from(at_once), "{level:?} at {x}, {z}");
            }
        }
    }
}

#[test]
fn a_lamp_lights_up_slowly_as_the_player_comes_closer() {
    let lamps = street::map().lamps();
    for metre in -1_200..=1_200i16 {
        let at = |step: i16| shares(&lamps, 0.5, f32::from(step) / 4.0, 4);
        for (one, next) in at(metre).into_iter().zip(at(metre + 1)) {
            assert!((one - next).abs() < 0.1, "{one} then {next} at {metre}");
        }
    }
}

#[test]
fn the_arm_reaches_over_the_road() {
    let shape = Shape::default();
    for lamp in street::map().lamps() {
        let mut world = World::new();
        let entity = world.spawn(street_lamp(&lamp, &shape)).id();
        let place = world.get::<Transform>(entity).copied().unwrap_or_default();
        let arm = place.right().xz();
        assert!(arm.distance(Vec2::from(lamp.towards)) < 1e-3, "{arm} and {lamp:?}");
    }
}

#[test]
fn no_level_lights_more_bulbs_than_it_can_pay_for() {
    let shape = Shape::default();
    let bulbs: Vec<Vec2> = street::map()
        .buildings()
        .iter()
        .flat_map(|it| {
            let place = town::place_of(&it.area, it.towards, &shape);
            let bulbs = Look::of(it.kind, it.variant).bulbs().iter();
            bulbs.map(move |&bulb| (place * bulb).xz()).collect::<Vec<_>>()
        })
        .collect();
    for level in Level::ALL {
        let at_once = level.settings().bulbs;
        let mut most = 0;
        for metre in (-300..=300i16).map(f32::from) {
            for eye in [Vec2::new(0.0, metre), Vec2::new(metre, 90.0)] {
                let away = |bulb: &Vec2| bulb.distance(eye);
                let reach = reach(bulbs.iter().map(away), at_once, BULB_REACH);
                let share = |bulb| share_at(away(bulb), reach, BULB_LIGHTS_UP_OVER);
                most = most.max(bulbs.iter().filter(|bulb| share(bulb) > 0.0).count());
            }
        }
        assert!((1..=usize::from(at_once)).contains(&most), "{level:?}: {most}");
    }
}

#[test]
fn every_bulb_hangs_above_the_counter_and_on_its_own_ground() {
    for look in Look::all() {
        let half = look.size() / 2.0;
        for bulb in look.bulbs() {
            assert!((1.6..2.6).contains(&bulb.y), "{look:?}: {bulb}");
            // Roofs and parasols reach a little further.
            assert!(bulb.x.abs() < half.x && bulb.z < half.z + 0.6, "{look:?}: {bulb}");
            assert!(bulb.z > 0.0, "{look:?}: {bulb} is behind the counter");
        }
    }
}
