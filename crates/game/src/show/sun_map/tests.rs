use bevy::prelude::*;

use super::{
    heights::{CELL, Crown, Heights},
    sweep::{half, shade},
};

const SIDE: usize = 128;

/// Level ground around the middle of the map, at this height.
fn field(height: f32) -> Heights {
    Heights::of_the_ground(Vec2::ZERO, SIDE, |_, _| height)
}

/// A flat roof, 6 m wide, over the middle of the map.
fn roof(heights: &mut Heights, height: f32) {
    let at = |x: f32, z: f32| Vec3::new(x, height, z);
    heights.cover([at(-3.0, -3.0), at(3.0, -3.0), at(3.0, 3.0)]);
    heights.cover([at(-3.0, -3.0), at(3.0, 3.0), at(-3.0, 3.0)]);
}

/// What the picture holds at this place of the map.
fn found(picture: &[[f32; 4]], at: Vec2) -> [f32; 4] {
    let cell = (at / CELL).floor().as_ivec2();
    let side = SIDE as i32;
    picture[(cell.y.rem_euclid(side) * side + cell.x.rem_euclid(side)) as usize]
}

/// The sun at 45 degrees, in the east.
fn east() -> Vec3 {
    Vec3::new(1.0, 1.0, 0.0).normalize()
}

#[test]
fn a_house_throws_its_shade_away_from_the_sun() {
    let mut heights = field(0.0);
    roof(&mut heights, 4.0);
    let picture = shade(&heights, east());
    let [top, ..] = found(&picture, Vec2::new(-5.0, 0.0));
    assert!((top - 2.0).abs() < 0.7, "2 m behind a house of 4 m, the shade is {top} m high");
    assert!(found(&picture, Vec2::new(-8.5, 0.0))[0] < 0.1);
    assert!(found(&picture, Vec2::new(5.0, 0.0))[0] < 0.1);
}

#[test]
fn a_shade_is_as_long_whichever_way_the_sun_shines() {
    let mut heights = field(0.0);
    roof(&mut heights, 4.0);
    for step in 0..16_u8 {
        let way = Vec2::from_angle(f32::from(step) * 0.39);
        let picture = shade(&heights, Vec3::new(way.x, 1.0, way.y).normalize());
        // From the middle of the roof, the shade reaches 4 m past its edge.
        let edge = 3.0 / way.abs().max_element();
        let [near, ..] = found(&picture, -way * (edge + 2.0));
        let [far, ..] = found(&picture, -way * (edge + 5.5));
        assert!(near > 0.8 && far < 0.1, "towards {way}: {near} m, then {far} m");
    }
}

#[test]
fn light_passes_below_the_crown_of_a_tree() {
    let mut heights = field(10.0);
    heights.grow(&Crown { at: Vec2::ZERO, reach: 2.0, low: 13.0, high: 17.0 });
    let picture = shade(&heights, east());
    // The leaves on the side of the sun also shade the trunk, about a metre lower than they hang.
    let [_, top, bottom, _] = found(&picture, Vec2::new(-0.3, 0.3));
    assert!(top > 16.0 && (11.0..13.0).contains(&bottom), "from {bottom} m to {top} m");
    // The shade meets the ground some metres away from the trunk.
    let [_, top, bottom, _] = found(&picture, Vec2::new(-5.0, 0.0));
    assert!(top > 10.0 && bottom < 10.0, "from {bottom} m to {top} m");
}

#[test]
fn houses_change_below_the_trees_that_stay() {
    let crown = Crown { at: Vec2::new(12.0, 0.0), reach: 2.0, low: 3.0, high: 7.0 };
    let mut both = field(0.0);
    both.grow(&crown);
    let without = both.clone();
    roof(&mut both, 9.0);
    both.clear();
    assert!(both.solid == without.solid && both.crowns == without.crowns);
    roof(&mut both, 4.0);
    let mut new = field(0.0);
    roof(&mut new, 4.0);
    new.grow(&crown);
    assert!(both.solid == new.solid && both.crowns == new.crowns);
}

#[test]
fn a_hill_in_the_sun_has_no_shade_of_its_own() {
    let heights = Heights::of_the_ground(Vec2::ZERO, SIDE, |x, _| x * 0.2);
    let picture = shade(&heights, east());
    let at = Vec2::new(4.5, 0.3);
    // Below the ground: no shade.
    assert!(found(&picture, at)[0] < at.x * 0.2 - 0.5);
}

#[test]
fn a_number_in_16_bits_stays_close_to_what_it_was() {
    let back = |bits: u16| {
        let part = f32::from(bits & 0x3ff) / 1024.0;
        let power = i32::from((bits >> 10) & 0x1f) - 15;
        let sign = if bits & 0x8000 == 0 { 1.0 } else { -1.0 };
        sign * (1.0 + part) * 2.0_f32.powi(power)
    };
    for value in [1.0, -1.0, 0.31, 7.77, -63.9, 2.0 - 1e-5, 350.0] {
        let near = back(half(value));
        assert!((near - value).abs() <= value.abs() / 1024.0, "{value} became {near}");
    }
    assert_eq!(half(0.0), 0);
}
