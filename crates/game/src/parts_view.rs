//! What the player sees of a broken part: a piece flies off, and the part is missing, bent or torn
//! until the repair. `town_view.rs` shows the workshop.
//!
//! The boxes that stand in for the bike have only some of the parts.

use avian3d::prelude::LinearVelocity;
use benskin_sim::parts::Part;
use bevy::{prelude::*, transform::TransformSystems};

use crate::{
    bike::Bike,
    bike_motion,
    bike_view::HasParts,
    ground::Shape,
    parts::{Damage, PartBroke},
    view::{CHARCOAL, CREAM, RIPE_PLANTAIN, painted},
};

/// Angle of a bent wheel or mudguard, in radians.
const BENT: f32 = 0.22;
/// How fast a piece flies off to the right and up, in metres per second. The bike hides less of it
/// there.
const THROW: Vec3 = Vec3::new(2.2, 4.0, 0.0);
/// How fast a piece turns, in radians per second.
const TUMBLE: f32 = 7.0;
/// How long a piece stays, in seconds.
const PIECE_SECONDS: f32 = 2.5;
/// Pieces are larger than the part, so the player sees them behind a moving bike.
const PIECE_SCALE: f32 = 1.5;
const GRAVITY: f32 = 9.81;

/// A part of the bike that can look broken.
#[derive(Component)]
struct Fragile(Part);

/// What hangs out of a torn seat.
#[derive(Component)]
struct Tear;

/// A piece that flew off the bike.
#[derive(Component)]
pub struct Piece {
    velocity: Vec3,
    /// In seconds.
    age: f32,
}

/// Shows broken parts.
pub struct PartsViewPlugin;

impl Plugin for PartsViewPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, (find_the_parts, take_parts_off, throw_pieces, move_pieces))
            .add_systems(
                PostUpdate,
                bend_parts.after(bike_motion::move_the_parts).before(TransformSystems::Propagate),
            );
    }
}

/// A tyre around `y`.
fn tyre(radius: f32, width: f32) -> Mesh {
    let ring = Torus::new(radius - width, radius).mesh().major_resolution(16).minor_resolution(8);
    painted(ring.into(), CHARCOAL)
}

fn find_the_parts(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    looks: Query<Entity, Added<HasParts>>,
    children: Query<&Children>,
    names: Query<&Name>,
) {
    for look in &looks {
        for entity in children.iter_descendants(look) {
            let part = match names.get(entity).map(Name::as_str) {
                Ok("headlamp") => Part::Headlamp,
                Ok("mirror_left") => Part::Mirror,
                Ok("mudguard_front") => Part::Mudguard,
                Ok("wheel_front") => Part::Wheel,
                Ok("seat") => Part::Seat,
                _ => continue,
            };
            commands.entity(entity).insert(Fragile(part));
            if part == Part::Seat {
                // Foam that comes out on both sides, between the driver and the client.
                let foam = painted(Cuboid::new(0.2, 0.16, 0.36).into(), CREAM);
                commands.entity(entity).with_child((
                    Name::new("Tear"),
                    Tear,
                    Mesh3d(meshes.add(foam)),
                    MeshMaterial3d(materials.add(Color::WHITE)),
                    Transform::from_xyz(0.52, 0.76, 0.0),
                    Visibility::Hidden,
                ));
            }
        }
    }
}

fn take_parts_off(
    bike: Single<&Damage, With<Bike>>,
    mut parts: Query<(&Fragile, &mut Visibility), Without<Tear>>,
    mut tears: Query<&mut Visibility, With<Tear>>,
) {
    let shown = |shown| if shown { Visibility::Inherited } else { Visibility::Hidden };
    for (Fragile(part), mut visibility) in &mut parts {
        if matches!(part, Part::Headlamp | Part::Mirror) {
            visibility.set_if_neq(shown(!bike.0.has(*part)));
        }
    }
    for mut visibility in &mut tears {
        visibility.set_if_neq(shown(bike.0.has(Part::Seat)));
    }
}

/// `BikeMotionPlugin` places each of these parts again in every frame. They bend from there.
fn bend_parts(bike: Single<&Damage, With<Bike>>, mut parts: Query<(&Fragile, &mut Transform)>) {
    for (Fragile(part), mut place) in &mut parts {
        if matches!(part, Part::Wheel | Part::Mudguard) && bike.0.has(*part) {
            place.rotate_local_x(BENT);
        }
    }
}

/// What flies off when this part breaks.
fn piece_of(part: Part) -> Mesh {
    match part {
        Part::Headlamp => painted(Cylinder::new(0.16, 0.12).into(), RIPE_PLANTAIN),
        Part::Wheel => tyre(0.31, 0.08),
        Part::Mudguard => painted(Cuboid::new(0.18, 0.05, 0.6).into(), RIPE_PLANTAIN),
        Part::Seat => painted(Cuboid::new(0.3, 0.15, 0.3).into(), CREAM),
        Part::Mirror => painted(Cuboid::new(0.24, 0.16, 0.04).into(), CHARCOAL),
    }
}

fn throw_pieces(
    mut commands: Commands,
    mut broke: MessageReader<PartBroke>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    bike: Single<(&Transform, &LinearVelocity), With<Bike>>,
) {
    let (place, ridden) = *bike;
    for PartBroke(part) in broke.read() {
        commands.spawn((
            Name::new("Piece"),
            Piece { velocity: ridden.0 + place.rotation * THROW, age: 0.0 },
            Mesh3d(meshes.add(piece_of(*part))),
            MeshMaterial3d(materials.add(Color::WHITE)),
            Transform::from_translation(place.translation + Vec3::Y * 0.5)
                .with_scale(Vec3::splat(PIECE_SCALE)),
        ));
    }
}

fn move_pieces(
    mut commands: Commands,
    time: Res<Time>,
    shape: Res<Shape>,
    mut pieces: Query<(Entity, &mut Piece, &mut Transform)>,
) {
    let seconds = time.delta_secs();
    for (entity, mut piece, mut place) in &mut pieces {
        piece.age += seconds;
        if piece.age > PIECE_SECONDS {
            commands.entity(entity).despawn();
            continue;
        }
        let Vec3 { x, z, .. } = place.translation;
        if place.translation.y <= shape.0.height(x, z) + 0.05 {
            continue;
        }
        piece.velocity.y -= GRAVITY * seconds;
        place.translation += piece.velocity * seconds;
        place.rotate_x(TUMBLE * seconds);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The budget is 60,000 triangles for the whole street.
    #[test]
    fn the_pieces_take_few_triangles() {
        let meshes = Part::ALL.map(piece_of).into_iter();
        let count = meshes.map(|mesh| mesh.triangles().map_or(usize::MAX, Iterator::count)).max();
        assert!(count.is_some_and(|count| (100..=1_500).contains(&count)), "{count:?}");
    }
}
