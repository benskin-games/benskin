//! How a client who flees looks, in grey boxes: they lean out before they jump, and hold the fare
//! up while the player can still catch them.

use std::f32::consts::FRAC_PI_2;

use bevy::{prelude::*, transform::TransformSystems};

use crate::{
    bike_motion,
    client::{self, Client},
    mirror::Eye,
    runaway::{Flees, Runner},
    view::{CHARCOAL, RIPE_PLANTAIN, painted},
    walking::StandIn,
    way_home::WalksHome,
};

/// How far a client leans out before they jump, in radians.
const LEAN: f32 = 0.45;
/// How much they fidget around it, in radians, and how fast, in radians per second.
const FIDGET: (f32, f32) = (0.12, 9.0);
/// Radius of the fare, in metres. It is large, so the player sees it from the other side of the
/// street.
const COIN: f32 = 0.28;
/// From the middle of a client on the bike to the middle of the fare, in metres.
const ABOVE_A_CLIENT: f32 = client::SIZE.y / 2.0 + 0.4;
/// The same for a runner, who stands: above the head of the tallest passenger.
const ABOVE_A_RUNNER: f32 = 1.75;

/// The fare that a runner holds up.
#[derive(Component)]
pub struct Fare;

/// Shows the clue, the runner and the fare.
pub struct RunawayViewPlugin;

impl Plugin for RunawayViewPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, prepare).add_systems(Update, (dress, hold_the_fare)).add_systems(
            PostUpdate,
            lean.after(bike_motion::move_the_people).before(TransformSystems::Propagate),
        );
    }
}

#[derive(Resource)]
pub(crate) struct Looks {
    runner: Handle<Mesh>,
    cloth: Handle<StandardMaterial>,
    coin: Handle<Mesh>,
    shining: Handle<StandardMaterial>,
}

fn prepare(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    commands.insert_resource(Looks {
        runner: meshes.add(Cuboid::from_size(client::SIZE)),
        // The colour of a calm client on the bike.
        cloth: materials.add(Color::srgb(0.18, 0.38, 0.66)),
        coin: meshes.add(coin()),
        shining: materials.add(StandardMaterial { unlit: true, ..default() }),
    });
}

/// A thick coin with a dark edge, which reads on dust as well as on asphalt.
fn coin() -> Mesh {
    let disc = |radius, thickness, color| {
        painted(Cylinder::new(radius, thickness).mesh().resolution(20).into(), color)
            .rotated_by(Quat::from_rotation_x(FRAC_PI_2))
    };
    let mut mesh = disc(COIN, 0.14, RIPE_PLANTAIN);
    // Both parts have the same attributes, so merging them cannot fail.
    let _ = mesh.merge(&disc(COIN + 0.06, 0.1, CHARCOAL));
    mesh
}

/// The fare of a client on the bike, beside their head. Nobody sees it at first.
pub(crate) fn coin_beside(looks: &Looks) -> impl Bundle {
    (
        Fare,
        Mesh3d(looks.coin.clone()),
        MeshMaterial3d(looks.shining.clone()),
        Transform::from_xyz(0.55, ABOVE_A_CLIENT, 0.0),
        Visibility::Hidden,
    )
}

/// A runner who walks home keeps what they already have.
type JustGotOff = Or<(Added<Runner>, (Added<WalksHome>, Without<Children>))>;

fn dress(
    mut commands: Commands,
    looks: Res<Looks>,
    people: Query<(Entity, Has<Runner>), JustGotOff>,
) {
    for (entity, runs) in &people {
        let mut person = commands.entity(entity);
        person.with_child((
            StandIn,
            Mesh3d(looks.runner.clone()),
            MeshMaterial3d(looks.cloth.clone()),
        ));
        if runs {
            person.with_child((
                Fare,
                Mesh3d(looks.coin.clone()),
                MeshMaterial3d(looks.shining.clone()),
                Transform::from_xyz(0.0, ABOVE_A_RUNNER, 0.0),
                Visibility::default(),
            ));
        }
    }
}

/// How far a client leans out now, in radians around the axis `z` of the bike.
pub(crate) fn leans(flees: &Flees, time: &Time) -> Option<f32> {
    let (much, fast) = FIDGET;
    let angle = LEAN + much * (time.elapsed_secs_wrapped() * fast).sin();
    Some(-flees.clue()?.sign() * angle)
}

/// `BikeMotionPlugin` places each client again in every frame. The client leans from there.
pub(crate) fn lean(time: Res<Time>, mut clients: Query<(&Flees, &mut Transform), With<Client>>) {
    for (flees, mut place) in &mut clients {
        if let Some(angle) = leans(flees, &time) {
            place.rotate_local_z(angle);
        }
    }
}

/// The fare turns to the camera, and disappears once the chase is over.
fn hold_the_fare(
    camera: Single<&Transform, (Eye, Without<Fare>)>,
    runners: Query<(&Runner, &Children)>,
    mut fares: Query<(&mut Transform, &mut Visibility), With<Fare>>,
) {
    for (runner, children) in &runners {
        let shown = if runner.end().is_none() { Visibility::Inherited } else { Visibility::Hidden };
        for child in children {
            if let Ok((mut place, mut visibility)) = fares.get_mut(*child) {
                // The runner never turns, so the fare can take the rotation of the camera.
                place.rotation = camera.rotation;
                visibility.set_if_neq(shown);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The budget is 60,000 triangles for the whole street.
    #[test]
    fn the_fare_takes_few_triangles() {
        let count = coin().triangles().map(Iterator::count);
        assert!(count.as_ref().is_ok_and(|count| (1..=200).contains(count)), "{count:?}");
    }
}
