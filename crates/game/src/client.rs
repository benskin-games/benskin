//! Clients on the bike: they feel each jolt, complain, then get off.

use avian3d::prelude::*;
use benskin_sim::comfort::{Comfort, Mood};
use bevy::prelude::*;

use crate::bike::{self, Bike};

/// Size of a grey-box client, in metres.
pub const SIZE: Vec3 = Vec3::new(0.45, 0.9, 0.45);

/// Someone sitting behind the driver.
#[derive(Component, Default)]
pub struct Client {
    comfort: Comfort,
}

impl Client {
    /// How this client feels now.
    #[must_use]
    pub fn mood(&self) -> Mood {
        self.comfort.mood()
    }
}

/// A client asked to get off: this ride is lost.
#[derive(Message, Debug)]
pub struct RideLost;

/// Seats the first client and lets clients feel the road.
pub struct ClientPlugin;

impl Plugin for ClientPlugin {
    fn build(&self, app: &mut App) {
        app.add_message::<RideLost>()
            .add_systems(PostStartup, seat_first_client)
            .add_systems(FixedUpdate, (feel_the_road.after(bike::drive), get_off).chain());
    }
}

fn seat_first_client(mut commands: Commands, bike: Single<Entity, With<Bike>>) {
    let seat = Vec3::new(0.0, (bike::SIZE.y + SIZE.y) / 2.0, bike::SIZE.z / 4.0);
    commands.entity(*bike).with_child((
        Name::new("Client"),
        Client::default(),
        Transform::from_translation(seat),
    ));
}

fn feel_the_road(
    bike: Single<&LinearVelocity, With<Bike>>,
    mut clients: Query<&mut Client>,
    mut last_velocity: Local<Vec3>,
) {
    let velocity = bike.0;
    let jolt = velocity.distance(*last_velocity);
    *last_velocity = velocity;
    for mut client in &mut clients {
        client.comfort.jolt(jolt);
    }
}

fn get_off(
    mut commands: Commands,
    clients: Query<(Entity, &Client)>,
    mut lost: MessageWriter<RideLost>,
) {
    for (entity, client) in &clients {
        if client.mood() == Mood::WantsOff {
            commands.entity(entity).despawn();
            lost.write(RideLost);
            info!("the client asked to get off: this ride is lost");
        }
    }
}
