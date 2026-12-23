//! How other riders look, in grey boxes: their bike, and the arm, the head and the light that
//! show what they are about to do.

use std::f32::consts::FRAC_PI_2;

use benskin_sim::traffic::{Side, Signals};
use bevy::prelude::*;

use crate::{
    bike,
    riders::OtherRider,
    view::{CHARCOAL, CREAM, DRIVER_SIZE, bike_mesh_in, painted},
};

// The approved colours, from `style/palette.toml` in the `benskin-assets` repository. None is the
// yellow of the player's bike.
const BIKE_COLORS: [Color; 4] = [
    Color::srgb_u8(0x2f, 0x62, 0xa8),
    Color::srgb_u8(0x9f, 0xa8, 0xab),
    Color::srgb_u8(0x3f, 0x7d, 0x3a),
    Color::srgb_u8(0xea, 0xdf, 0xc8),
];
const LIGHT: Color = Color::srgb_u8(0xff, 0xc8, 0x70);

const HEAD: f32 = 0.3;
/// Length and thickness of an arm, in metres.
const ARM: Vec2 = Vec2::new(0.9, 0.2);
const LIGHT_SIZE: Vec3 = Vec3::new(0.6, 0.45, 0.1);
/// How far a rider turns their head to look at the side where they overtake, in radians.
const LOOKS_ASIDE: f32 = 1.2;

/// Shows the other riders and their signals.
pub struct RidersViewPlugin;

impl Plugin for RidersViewPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, prepare).add_systems(Update, (dress, show_signals).chain());
    }
}

/// The part of a rider that shows a signal.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
enum Part {
    Head,
    Arm(Side),
    Light,
}

/// The meshes and materials that all riders share.
#[derive(Resource)]
struct Looks {
    bikes: [Handle<Mesh>; BIKE_COLORS.len()],
    head: Handle<Mesh>,
    arm: Handle<Mesh>,
    light: Handle<Mesh>,
    /// White: the colours are in the corners of each mesh.
    painted: Handle<StandardMaterial>,
    glowing: Handle<StandardMaterial>,
}

fn prepare(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    commands.insert_resource(Looks {
        bikes: BIKE_COLORS.map(|color| meshes.add(bike_mesh_in(color))),
        head: meshes.add(head_mesh()),
        arm: meshes.add(painted(Cuboid::new(ARM.x, ARM.y, ARM.y).into(), CHARCOAL)),
        light: meshes.add(Cuboid::from_size(LIGHT_SIZE)),
        painted: materials.add(Color::WHITE),
        glowing: materials.add(StandardMaterial { base_color: LIGHT, unlit: true, ..default() }),
    });
}

/// A head with a dark cap whose peak shows where the rider looks.
fn head_mesh() -> Mesh {
    let mut head = painted(Cuboid::from_length(HEAD).into(), CREAM);
    let cap = painted(Cuboid::new(HEAD + 0.04, 0.1, HEAD + 0.25).into(), CHARCOAL);
    // All parts have the same attributes, so merging them cannot fail.
    let _ = head.merge(&cap.translated_by(Vec3::new(0.0, HEAD / 2.0, -0.1)));
    head
}

fn dress(
    mut commands: Commands,
    looks: Res<Looks>,
    riders: Query<(Entity, &OtherRider), Without<Mesh3d>>,
) {
    for (entity, rider) in &riders {
        let bike = looks.bikes[rider.number() as usize % looks.bikes.len()].clone();
        let part = |part, mesh: &Handle<Mesh>, material: &Handle<StandardMaterial>| {
            (
                part,
                Mesh3d(mesh.clone()),
                MeshMaterial3d(material.clone()),
                pose(part, Signals::default()),
                Visibility::Hidden,
            )
        };
        commands
            .entity(entity)
            .insert((Mesh3d(bike), MeshMaterial3d(looks.painted.clone())))
            .with_child(part(Part::Head, &looks.head, &looks.painted))
            .with_child(part(Part::Arm(Side::Left), &looks.arm, &looks.painted))
            .with_child(part(Part::Arm(Side::Right), &looks.arm, &looks.painted))
            .with_child(part(Part::Light, &looks.light, &looks.glowing));
    }
}

/// The arm that a rider holds up: the one they do not hold out.
fn arm_up(signals: Signals) -> Option<Side> {
    let free = if signals.arm_out == Some(Side::Right) { Side::Left } else { Side::Right };
    signals.arm_up.then_some(free)
}

fn is_shown(part: Part, signals: Signals) -> bool {
    match part {
        Part::Head => true,
        Part::Arm(side) => signals.arm_out == Some(side) || arm_up(signals) == Some(side),
        Part::Light => signals.light,
    }
}

/// Where a part is on the bike, which points towards -z.
fn pose(part: Part, signals: Signals) -> Transform {
    let to_the = |side| if side == Side::Right { 1.0 } else { -1.0 };
    let shoulders = bike::SIZE.y / 2.0 + DRIVER_SIZE.y * 0.8;
    match part {
        Part::Head => {
            let turned = signals.head.map_or(0.0, |side| -to_the(side) * LOOKS_ASIDE);
            let top = bike::SIZE.y / 2.0 + DRIVER_SIZE.y + HEAD / 2.0;
            Transform::from_xyz(0.0, top, 0.0).with_rotation(Quat::from_rotation_y(turned))
        }
        Part::Arm(side) if arm_up(signals) == Some(side) => {
            let shoulder = to_the(side) * (DRIVER_SIZE.x + ARM.y) / 2.0;
            Transform::from_xyz(shoulder, shoulders + ARM.x / 2.0, 0.0)
                .with_rotation(Quat::from_rotation_z(FRAC_PI_2))
        }
        Part::Arm(side) => {
            Transform::from_xyz(to_the(side) * (DRIVER_SIZE.x + ARM.x) / 2.0, shoulders, 0.0)
        }
        Part::Light => Transform::from_xyz(0.0, 0.35, -(bike::SIZE.z + LIGHT_SIZE.z) / 2.0),
    }
}

fn show_signals(
    riders: Query<&OtherRider>,
    mut parts: Query<(&Part, &ChildOf, &mut Transform, &mut Visibility)>,
) {
    for (&part, rider, mut place, mut visibility) in &mut parts {
        let Ok(rider) = riders.get(rider.parent()) else { continue };
        let signals = rider.signals();
        let shown = is_shown(part, signals);
        // A hidden rider hides their parts too.
        visibility.set_if_neq(if shown { Visibility::Inherited } else { Visibility::Hidden });
        place.set_if_neq(pose(part, signals));
    }
}

#[cfg(test)]
mod tests {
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
    fn eight_riders_take_less_than_a_tenth_of_the_triangles() {
        let arm = Mesh::from(Cuboid::default());
        let parts = [bike_mesh_in(CREAM), head_mesh(), arm.clone(), arm.clone(), arm];
        let one: usize = parts.iter().map(|mesh| mesh.triangles().unwrap().count()).sum();
        assert!(8 * one < 6_000, "{one} triangles for one rider");
    }
}
