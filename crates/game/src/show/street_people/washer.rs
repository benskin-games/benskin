//! Who washes bikes beside the road: after the player paid, they carry their bucket to the bike, work
//! on it on one knee, and go back to the water. The rule is in `play/washing.rs`.

use bevy::prelude::*;

use super::{
    AtWork, Worker,
    mechanic::{self, Errand},
};
use crate::{
    bike::Bike,
    view::{RIPE_PLANTAIN, SHEET_METAL, painted},
    washing::Washing,
};

/// Half the width of a bucket at its foot and at its rim, and its height, in metres.
const FOOT: f32 = 0.11;
const RIM: f32 = 0.15;
const HIGH: f32 = 0.27;
/// How far under the rim the water is.
const EMPTY: f32 = 0.04;
const BLUE: Color = Color::srgb_u8(0x2f, 0x62, 0xa8);
/// The sponge on the rim, in metres.
const SPONGE: Vec3 = Vec3::new(0.13, 0.05, 0.08);
/// Where the bucket is while he walks, and while he stands or kneels, from his feet, in metres.
const IN_THE_HAND: Vec3 = Vec3::new(-0.36, 0.36, 0.05);
const ON_THE_GROUND: Vec3 = Vec3::new(-0.45, 0.0, 0.2);

/// The bucket, a child of the one who carries it.
#[derive(Component)]
struct Bucket;

/// How it looks.
#[derive(Resource)]
struct Look(Handle<Mesh>, Handle<StandardMaterial>);

pub(super) struct WasherPlugin;

impl Plugin for WasherPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, prepare)
            .add_systems(Update, (take_a_bucket, carry).chain())
            .add_systems(FixedUpdate, notice_the_wash.before(mechanic::mend));
    }
}

fn prepare(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    commands.insert_resource(Look(meshes.add(bucket()), materials.add(Color::WHITE)));
}

/// A blue bucket with water in it and a sponge on its rim. Its foot is at the origin.
fn bucket() -> Mesh {
    let side = ConicalFrustum { radius_top: RIM, radius_bottom: FOOT, height: HIGH };
    let side = side.mesh().resolution(12).build().translated_by(Vec3::Y * HIGH / 2.0);
    let mut mesh = painted(side, BLUE);
    let water = Cylinder::new(RIM - 0.015, EMPTY).mesh().resolution(12).build();
    let sponge = Mesh::from(Cuboid::from_size(SPONGE));
    let parts = [
        painted(water.translated_by(Vec3::Y * (HIGH - EMPTY / 2.0 + 0.002)), SHEET_METAL),
        painted(sponge.translated_by(Vec3::new(0.1, HIGH + SPONGE.y / 2.0, 0.0)), RIPE_PLANTAIN),
    ];
    // All parts have the same attributes, so merging them cannot fail.
    parts.iter().for_each(|part| _ = mesh.merge(part));
    mesh
}

fn take_a_bucket(
    mut commands: Commands,
    look: Res<Look>,
    workers: Query<(Entity, &AtWork), Added<AtWork>>,
    buckets: Query<&ChildOf, With<Bucket>>,
) {
    for (body, work) in &workers {
        let has_one = buckets.iter().any(|it| it.parent() == body);
        if work.post.who == Worker::Washer && !has_one {
            commands.entity(body).with_child((
                Bucket,
                Name::new("Bucket"),
                Mesh3d(look.0.clone()),
                MeshMaterial3d(look.1.clone()),
                Transform::from_translation(ON_THE_GROUND),
            ));
        }
    }
}

/// The bucket hangs in his hand while he walks.
fn carry(
    walkers: Query<Option<&Errand>, With<AtWork>>,
    mut buckets: Query<(&ChildOf, &mut Transform), With<Bucket>>,
) {
    for (carrier, mut place) in &mut buckets {
        let errand = walkers.get(carrier.parent()).ok().flatten();
        let at =
            if errand.is_some_and(Errand::is_on_the_way) { IN_THE_HAND } else { ON_THE_GROUND };
        if place.translation != at {
            place.translation = at;
        }
    }
}

/// He comes when the player paid, and goes back when the bike is clean or gone.
fn notice_the_wash(
    mut commands: Commands,
    washing: Res<Washing>,
    bike: Single<&Transform, (With<Bike>, Without<AtWork>)>,
    mut workers: Query<(Entity, &AtWork, &Transform, Option<&mut Errand>)>,
) {
    let washers = workers.iter_mut().filter(|it| it.1.post.who == Worker::Washer);
    for (body, work, place, errand) in washers {
        let is_wanted = washing.0.is_some_and(|job| job.drum == work.workplace);
        match errand {
            Some(mut errand) if !is_wanted => errand.end(),
            None if is_wanted => {
                // The wash itself says when it is over.
                let errand = Errand::to(&bike, place.translation, *place, f32::INFINITY);
                commands.entity(body).insert(errand);
            }
            _ => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use bevy::camera::primitives::MeshAabb;

    use super::*;

    #[test]
    fn the_bucket_stands_on_the_ground_and_is_small() {
        let mesh = bucket();
        let bounds = mesh.get_aabb().unwrap();
        assert!(bounds.min().y.abs() < 0.01 && bounds.max().y < 0.4, "{bounds:?}");
        assert!(mesh.indices().unwrap().len() / 3 < 200);
    }
}
