//! The driver and the clients of the player's tricycles: they sit on chairs, and not as on a bike. Only the
//! driver in front of a box still rides as on a bike.

use std::f32::consts::PI;

use bevy::{app::AnimationSystems, prelude::*, transform::TransformSystems};

use crate::{
    bike::{Bike, Fitted},
    bike_motion::{Moving, move_the_people},
    chair::{Bones, Chair, bend_the_limbs, seen},
    client::{self, Passenger},
    driver_view::Astride,
    foot_down::put_down,
    passenger_view::{Sits, lean_out, sit},
    second_client::Seat,
};

/// The feet of the driver on the floor. His hands follow the handlebar in his clip, which also holds his
/// hips.
const DRIVES: Chair = Chair { hips: Vec3::ZERO, foot: Vec3::new(0.17, -0.37, 0.34), hand: None };
/// Clients keep their hands on their knees. Their hips are this far above the ground, and this far from their
/// place in the rules, in metres.
const RIDES: Chair = Chair {
    hips: Vec3::new(0.0, 0.80, -0.08),
    foot: Vec3::new(0.09, -0.35, 0.42),
    hand: Some(Vec3::new(0.11, 0.10, 0.34)),
};

/// The bench in the box is higher, and its floor as well.
const IN_THE_BOX: Chair = Chair { hips: Vec3::new(0.0, 1.145, -0.08), ..RIDES };

/// A full bag on their back needs this much of the bench, in metres.
const BAG: f32 = 0.12;

/// Shows the people in the tricycle. It needs `DriverViewPlugin` and `PassengerViewPlugin`.
pub struct CabinPlugin;

impl Plugin for CabinPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, find_the_bones).add_systems(
            PostUpdate,
            sit_down
                .after(AnimationSystems)
                .after(move_the_people)
                .after(sit)
                .after(lean_out)
                .after(put_down)
                .before(TransformSystems::Propagate),
        );
    }
}

type JustThere = (With<Astride>, Without<Bones>);

/// The clients get theirs once their model sits.
fn find_the_bones(
    mut commands: Commands,
    drivers: Query<Entity, JustThere>,
    clients: Query<(Entity, &Sits), Without<Bones>>,
    children: Query<&Children>,
    names: Query<&Name>,
) {
    let clients = clients.iter().filter_map(|(client, sits)| Some((client, sits.model()?)));
    for (who, model) in drivers.iter().map(|driver| (driver, driver)).chain(clients) {
        if let Some(bones) = Bones::of(model, &children, &names) {
            commands.entity(who).insert(bones);
        }
    }
}

type Client = (Entity, &'static Sits, &'static Seat, &'static Passenger, &'static Bones);

/// Runs after everything that seats people on a bike.
pub(crate) fn sit_down(
    time: Res<Time<Fixed>>,
    bikes: Query<(&Moving, &Fitted), With<Bike>>,
    drivers: Query<(Entity, &Bones), With<Astride>>,
    clients: Query<Client>,
    parents: Query<&ChildOf>,
    mut places: Query<&mut Transform>,
) {
    let Ok((moving, fitted)) = bikes.single() else { return };
    let kind = fitted.0.rides();
    if !kind.has_a_roof() && !kind.has_a_box() {
        return;
    }
    let chair = if kind.has_a_box() { IN_THE_BOX } else { RIDES };
    for driver in drivers.iter().filter(|_| kind.has_a_roof()) {
        bend_the_limbs(driver, &DRIVES, &parents, &mut places);
    }
    let pose = moving.shown(time.overstep_fraction());
    for (client, sits, seat, &who, bones) in &clients {
        let Some(model) = sits.model() else { continue };
        let Ok(holder) = places.get(client).copied() else { continue };
        let bag = if who == Passenger::LateStudent { BAG } else { 0.0 };
        let behind = client::seat().z + seat.behind() + chair.hips.z - bag;
        let hips = Vec3::new(seat.aside(), chair.hips.y + pose.hop, behind);
        // They look towards `+z` in their file, and the bike towards `-z`.
        let there = pose.look()
            * Transform::from_translation(hips).with_rotation(Quat::from_rotation_y(PI));
        let there =
            there * Transform::from_translation(-seen((model, bones.hips), &parents, &places));
        if let Ok(mut place) = places.get_mut(model) {
            *place = Transform::from_matrix(holder.to_matrix().inverse() * there.to_matrix());
        }
        bend_the_limbs((model, bones), &chair, &parents, &mut places);
    }
}
