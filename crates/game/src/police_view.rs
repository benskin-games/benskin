//! What the player sees of a police check, in grey boxes. The uniform is always the same: what is
//! around the officer tells who they are.
//!
//! - An honest officer has a service car and cones.
//! - A corrupt one sits in the shade of a parasol, and has no car.
//! - A thief in uniform has a branch on the road, and an accomplice ready on a bike.
//!
//! Long before that, a colleague beside the road flashes their headlamp at the player. Nobody warns
//! about a second officer on the way around.

use std::f32::consts::PI;

use benskin_sim::{
    checkpoint::{Officer, PULLED_OVER, WARNED},
    spots::{COLLEAGUE_BESIDE, SEEN_FROM},
};
use bevy::prelude::*;

use crate::{
    bike::{self, Bike},
    ground::Shape,
    police::{BESIDE, Check},
    riders_view::{SIGNAL_GLOW, round_light},
    view::{CHARCOAL, CREAM, RIPE_PLANTAIN, bike_mesh_in, painted},
};

// The approved colours, from `style/palette.toml` in the `benskin-assets` repository.
const BLUE: Color = Color::srgb_u8(0x2f, 0x62, 0xa8);
const GREEN: Color = Color::srgb_u8(0x3f, 0x7d, 0x3a);
const LIGHT: Color = Color::srgb_u8(0xff, 0xc8, 0x70);
const SKIN: Color = Color::srgb_u8(0x5a, 0x3a, 0x28);

/// How often the headlamp flashes, per second.
const FLASHES: f32 = 3.0;

/// Shows the checks and the colleague.
pub struct PoliceViewPlugin;

impl Plugin for PoliceViewPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, (dress, flash).chain());
    }
}

/// The headlamp of the colleague.
#[derive(Component)]
struct Flash;

fn dress(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    shape: Res<Shape>,
    checks: Query<(Entity, &Check, &Transform), Without<Mesh3d>>,
) {
    for (entity, check, line) in &checks {
        // How high the ground is at a place of the scene, above the middle of the line.
        let ground = |x: f32, z: f32| {
            let there = line.transform_point(Vec3::new(x, 0.0, z));
            shape.0.height(there.x, there.z) - line.translation.y
        };
        let paint = MeshMaterial3d(materials.add(Color::WHITE));
        let glow = materials.add(StandardMaterial { base_color: LIGHT, unlit: true, ..default() });
        let mesh = scene(check.officer(), check.side(), ground);
        let x = -COLLEAGUE_BESIDE * check.side();
        let place = Vec3::new(x, ground(x, WARNED) + bike::SIZE.y / 2.0, WARNED);
        // They look at the player.
        let facing = Quat::from_rotation_y(PI);
        let colleague = (
            Name::new("Colleague"),
            Mesh3d(meshes.add(bike_mesh_in(GREEN))),
            paint.clone(),
            Transform::from_translation(place).with_rotation(facing),
        );
        let lamp = (
            Flash,
            SIGNAL_GLOW,
            Mesh3d(meshes.add(round_light())),
            MeshMaterial3d(glow),
            Transform::from_xyz(0.0, 0.35, -bike::SIZE.z / 2.0 - 0.1),
            Visibility::Hidden,
        );
        commands.entity(entity).insert((Mesh3d(meshes.add(mesh)), paint));
        if !check.is_second() {
            commands.entity(entity).with_children(|check| {
                check.spawn(colleague).with_child(lamp);
            });
        }
    }
}

fn flash(
    time: Res<Time>,
    bike: Single<&Transform, With<Bike>>,
    checks: Query<(&Check, &Transform), Without<Flash>>,
    parents: Query<&ChildOf>,
    mut lamps: Query<(Entity, &GlobalTransform, &mut Visibility), With<Flash>>,
) {
    for (lamp, place, mut visibility) in &mut lamps {
        let check = parents.iter_ancestors(lamp).find_map(|parent| checks.get(parent).ok());
        let Some((check, line)) = check else { continue };
        let ahead = (bike.translation - place.translation()).dot(line.rotation * Vec3::Z);
        let warns = check.answer().is_none() && (0.0..SEEN_FROM).contains(&ahead);
        let on = warns && (time.elapsed_secs_wrapped() * FLASHES).fract() < 0.5;
        visibility.set_if_neq(if on { Visibility::Inherited } else { Visibility::Hidden });
    }
}

/// A part of a scene: its shape, its colour and where its middle is.
type Piece = (Mesh, Color, Vec3);

fn boxed(size: Vec3, color: Color, middle: Vec3) -> Piece {
    (Cuboid::from_size(size).into(), color, middle)
}

/// Someone in the only uniform there is, at `x`, `z`. A lower `up` makes them sit.
fn officer(x: f32, z: f32, up: f32) -> [Piece; 3] {
    [
        boxed(Vec3::new(0.5, 1.4, 0.35), BLUE, Vec3::new(x, 0.7 + up, z)),
        boxed(Vec3::splat(0.3), SKIN, Vec3::new(x, 1.55 + up, z)),
        boxed(Vec3::new(0.38, 0.12, 0.45), CHARCOAL, Vec3::new(x, 1.75 + up, z)),
    ]
}

/// Everything around the line of a check, for a player who comes from `+z`. `side` is the side of
/// the officer: -1 or 1. Each piece stands on the ground below it.
fn scene(who: Officer, side: f32, ground: impl Fn(f32, f32) -> f32) -> Mesh {
    let aside = |x: f32| x * side;
    // Whoever wants to talk stops on the mat, beside the officer.
    let mat = Vec3::new(3.0, 0.3, 3.5);
    let mat_at = Vec3::new(aside(PULLED_OVER + mat.x / 2.0), 0.06, 5.0);
    let mut pieces = vec![boxed(mat, CREAM, mat_at)];
    let at = aside(BESIDE);
    match who {
        Officer::Honest => {
            pieces.extend(officer(at, 1.0, 0.0));
            let car = Vec3::new(aside(BESIDE), 0.9, -2.1);
            pieces.push(boxed(Vec3::new(2.0, 1.0, 4.6), CREAM, car));
            pieces.push(boxed(Vec3::new(2.04, 0.3, 4.64), BLUE, car));
            pieces.push(boxed(Vec3::new(1.8, 0.8, 2.2), CREAM, car + Vec3::Y * 0.9));
            pieces.push(boxed(Vec3::new(1.2, 0.2, 0.3), BLUE, car + Vec3::Y * 1.4));
            for x in [-3.5, -1.2, 1.2, 3.5] {
                let cone = Cone::new(0.3, 0.8).mesh().resolution(10).into();
                pieces.push((cone, RIPE_PLANTAIN, Vec3::new(x, 0.4, 0.0)));
            }
        }
        Officer::Corrupt => {
            pieces.extend(officer(at, 1.0, -0.4));
            let pole = Vec3::new(at, 1.3, 0.4);
            pieces.push(boxed(Vec3::new(0.08, 2.6, 0.08), CHARCOAL, pole));
            let shade = Cone::new(1.25, 0.7).mesh().resolution(12).into();
            pieces.push((shade, RIPE_PLANTAIN, Vec3::new(at, 2.8, 0.4)));
            // The table where the money goes.
            pieces.push(boxed(
                Vec3::new(0.9, 0.7, 0.6),
                CHARCOAL,
                Vec3::new(aside(BESIDE - 1.1), 0.35, 1.0),
            ));
            pieces.push(boxed(Vec3::new(8.0, 0.1, 0.25), CREAM, Vec3::Y * 0.1));
        }
        Officer::Impostor => {
            pieces.extend(officer(at, 1.0, 0.0));
            pieces.push(boxed(Vec3::new(6.0, 0.25, 0.3), GREEN, Vec3::new(0.0, 0.15, 0.0)));
            pieces.push(boxed(Vec3::new(0.3, 0.2, 1.8), GREEN, Vec3::new(aside(1.5), 0.15, 0.4)));
        }
    }
    let mut mesh = painted(Cuboid::from_length(0.01).into(), CREAM);
    for (shape, color, mut middle) in pieces {
        middle.y += ground(middle.x, middle.z);
        // All parts have the same attributes, so merging them cannot fail.
        let _ = mesh.merge(&painted(shape, color).translated_by(middle));
    }
    if who == Officer::Impostor {
        let (x, z) = (aside(BESIDE), -3.0);
        let place = Vec3::new(x, ground(x, z) + bike::SIZE.y / 2.0, z);
        let _ = mesh.merge(&bike_mesh_in(CHARCOAL).translated_by(place));
    }
    mesh
}

#[cfg(test)]
mod tests {
    use benskin_sim::spots::{LENGTH, ROOM};

    use super::*;

    const OFFICERS: [Officer; 3] = [Officer::Honest, Officer::Corrupt, Officer::Impostor];

    fn triangles(mesh: &Mesh) -> usize {
        mesh.triangles().map_or(usize::MAX, Iterator::count)
    }

    /// Beside a small street, the houses start where this room ends.
    #[test]
    fn each_check_fits_in_the_room_that_the_map_keeps_free() {
        for who in OFFICERS {
            let mesh = scene(who, 1.0, |_, _| 0.0);
            let places = mesh.attribute(Mesh::ATTRIBUTE_POSITION).and_then(|it| it.as_float3());
            for [x, _, z] in places.unwrap_or_default() {
                let fits = *x <= ROOM && (-LENGTH.1..=LENGTH.0).contains(z);
                assert!(fits, "{who:?} at {x}, {z}");
            }
        }
    }

    /// The budget is 60,000 triangles for the whole street.
    #[test]
    fn each_check_takes_few_triangles_and_looks_different() {
        let counts = OFFICERS.map(|who| triangles(&scene(who, 1.0, |_, _| 0.0)));
        assert!(counts.iter().all(|count| (50..1_000).contains(count)), "{counts:?}");
        assert!(counts[0] != counts[1] && counts[1] != counts[2] && counts[0] != counts[2]);
    }
}
