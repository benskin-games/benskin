//! The client who rides away behind another rider. Who that is, is in `riders/pillion.rs`.

use bevy::prelude::*;

use crate::{
    bike::{self, Bike},
    client, passenger_view,
    rider_models::FIRST_SEAT,
    riders::{RidesWith, Waving},
    walking::{Keeps, Model, RIDE, looking},
};

/// How long it takes from the side of the bike to the seat, in seconds.
const GETS_ON: f32 = 0.6;

/// How long this client has been on the way to the seat, in seconds.
#[derive(Component, Debug, Clone, Copy, Default)]
struct OnTheSeat(f32);

/// Shows the clients of the other riders on their bikes. It needs `PassengerViewPlugin`.
#[derive(Debug, Clone, Copy, Default)]
pub struct PillionViewPlugin;

impl Plugin for PillionViewPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, (sit, get_off).chain().after(passenger_view::look_around));
    }
}

type Rides = (
    Entity,
    &'static RidesWith,
    &'static mut Transform,
    Option<&'static OnTheSeat>,
    &'static Children,
);
type NotABike = (With<Waving>, Without<Bike>, Without<Model>);
type OfAClient = (&'static Model, &'static mut Transform, Has<Keeps>);

fn sit(
    mut commands: Commands,
    time: Res<Time>,
    bikes: Query<&Transform, (Without<Waving>, Without<Model>)>,
    mut clients: Query<Rides, NotABike>,
    mut models: Query<OfAClient, Without<Waving>>,
) {
    for (client, rides, mut place, since, children) in &mut clients {
        let Ok(bike) = bikes.get(rides.bike) else { continue };
        let since = since.map_or(0.0, |it| it.0) + time.delta_secs();
        commands.entity(client).insert(OnTheSeat(since));
        let seat = bike.transform_point(FIRST_SEAT) + Vec3::Y * client::SIZE.y / 2.0;
        let share = (since / GETS_ON).min(1.0);
        place.translation = rides.from.lerp(seat, share * share * (3.0 - 2.0 * share));
        for &child in children {
            let Ok((model, mut turned, keeps)) = models.get_mut(child) else { continue };
            turned.rotation = looking(bike::heading(bike).xz()) * model.ahead();
            if !keeps {
                commands.entity(child).insert(Keeps { clip: RIDE, at: Some(0.0) });
            }
        }
    }
}

type NoLonger = (With<OnTheSeat>, Without<RidesWith>);

/// Whoever waits here next stands again.
fn get_off(
    mut commands: Commands,
    clients: Query<(Entity, &Children), NoLonger>,
    models: Query<(), (With<Model>, With<Keeps>)>,
) {
    for (client, children) in &clients {
        commands.entity(client).remove::<OnTheSeat>();
        for child in children.iter().filter(|&it| models.contains(it)) {
            commands.entity(child).remove::<Keeps>();
        }
    }
}
