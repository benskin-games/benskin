use bevy::ecs::system::RunSystemOnce;

use super::*;

const OUT_LEFT: Signals =
    Signals { arm_out: Some(Side::Left), arm_up: false, head: None, light: false };

fn shown(signals: Signals) -> Vec<Part> {
    [Part::Arm(Side::Left), Part::Arm(Side::Right), Part::Light]
        .into_iter()
        .filter(|&part| is_shown(part, signals))
        .collect()
}

#[test]
fn riders_with_the_same_colour_and_load_share_a_mesh() {
    let mut world = World::new();
    world.init_resource::<Assets<Mesh>>();
    world.init_resource::<Assets<StandardMaterial>>();
    world.run_system_once(prepare).unwrap();
    let colours = BIKE_COLORS.len() as u32;
    let mut mesh_of = |number, manner| {
        let rider = world.spawn(TaxiLook { number, manner }).id();
        world.run_system_once(dress).unwrap();
        let bike = world.get::<Children>(rider).unwrap()[0];
        world.get::<Mesh3d>(bike).unwrap().0.clone()
    };
    let first = mesh_of(0, Manner::Ordinary);
    assert_eq!(mesh_of(colours, Manner::Hurried), first);
    assert_ne!(mesh_of(1, Manner::Ordinary), first);
    assert_ne!(mesh_of(0, Manner::WithGoat), first);
}

#[test]
fn a_rider_without_a_signal_shows_no_arm_and_no_light() {
    assert_eq!(shown(Signals::default()), []);
}

#[test]
fn an_arm_out_points_to_the_side_where_the_rider_goes() {
    for (side, points_right) in [(Side::Left, false), (Side::Right, true)] {
        let signals = Signals { arm_out: Some(side), ..Signals::default() };
        assert_eq!(shown(signals), [Part::Arm(side)]);
        let arm = pose(Part::Arm(side), signals);
        assert_eq!(arm.translation.x > 0.0, points_right);
    }
}

#[test]
fn an_arm_up_is_above_the_shoulders() {
    let signals = Signals { arm_up: true, ..Signals::default() };
    assert_eq!(shown(signals), [Part::Arm(Side::Right)]);
    let out = pose(Part::Arm(Side::Left), OUT_LEFT).translation.y;
    assert!(pose(Part::Arm(Side::Right), signals).translation.y > out + 0.3);
}

#[test]
fn a_rider_who_turns_and_brakes_shows_both_arms() {
    for side in [Side::Left, Side::Right] {
        let signals = Signals { arm_out: Some(side), arm_up: true, ..Signals::default() };
        assert_eq!(shown(signals).len(), 2);
    }
}

#[test]
fn the_peak_of_the_cap_points_to_the_side_where_the_rider_overtakes() {
    for (side, points_right) in [(Side::Left, false), (Side::Right, true)] {
        let signals = Signals { head: Some(side), ..Signals::default() };
        let looks = pose(Part::Head, signals).forward();
        assert_eq!(looks.x > 0.5, points_right);
        assert_eq!(looks.x < -0.5, !points_right);
    }
}

#[test]
fn a_rider_who_keeps_their_line_shows_a_light_in_front() {
    let signals = Signals { light: true, ..Signals::default() };
    assert_eq!(shown(signals), [Part::Light]);
    assert!(pose(Part::Light, signals).translation.z < -bike::SIZE.z / 2.0);
}

#[test]
fn a_rider_flashes_only_a_headlamp_that_is_already_on() {
    let seen = |headlamp| [0.0, 0.15].map(|at| flashes(headlamp, at));
    assert_eq!(seen(false), [true, true]);
    assert_eq!(seen(true), [true, false]);
}

#[test]
fn a_load_looks_as_wide_as_what_it_touches() {
    for manner in Manner::ALL {
        let bike = loaded_bike(CREAM, manner);
        let corners = bike.attribute(Mesh::ATTRIBUTE_POSITION).unwrap().as_float3().unwrap();
        let widest = corners.iter().map(|at| at[0].abs()).fold(0.0, f32::max);
        assert!((widest - manner.half_width()).abs() < 0.05, "{manner:?}: {widest} m");
    }
}

#[test]
fn a_signal_shows_from_behind_a_mattress() {
    let mattress = Manner::WithMattress.half_width();
    let out = pose(Part::Arm(Side::Left), OUT_LEFT).translation.x.abs() + ARM / 2.0;
    assert!(out > mattress + 0.2, "the arm ends at {out} m");
    let bike = loaded_bike(CREAM, Manner::WithMattress);
    let corners = bike.attribute(Mesh::ATTRIBUTE_POSITION).unwrap().as_float3().unwrap();
    let top = corners.iter().map(|at| at[1]).fold(0.0, f32::max);
    let head = pose(Part::Head, Signals::default()).translation.y;
    assert!(head > top, "the head is at {head} m, behind a load of {top} m");
}

#[test]
fn a_waving_arm_swings_above_the_shoulder() {
    let arms = (0..100u8).map(|step| waving_arm(f32::from(step) * 0.05).translation);
    let arms: Vec<_> = arms.collect();
    assert!(arms.iter().all(|arm| arm.y > client::SIZE.y / 2.0));
    let sides = arms.iter().map(|arm| arm.x);
    assert!(sides.clone().fold(f32::MIN, f32::max) - sides.fold(f32::MAX, f32::min) > 0.3);
}

#[test]
fn eight_riders_take_less_than_a_tenth_of_the_triangles() {
    let arm = figure::arm(ARM);
    let light = Mesh::from(Cuboid::default());
    let head = figure::turning_head();
    let parts = [loaded_bike(CREAM, Manner::ThreeClients), head, arm.clone(), arm, light];
    let one: usize = parts.iter().map(|mesh| mesh.triangles().unwrap().count()).sum();
    assert!(8 * one < 6_000, "{one} triangles for one rider");
}
