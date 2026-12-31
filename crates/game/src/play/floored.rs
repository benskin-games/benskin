//! Those whom a bike knocks over, and what it does to the bike. When someone falls is in
//! `benskin_sim::crossing`. How they fall is only for the eyes, in [`floored_view`](crate::floored_view).

use avian3d::prelude::LinearVelocity;
use benskin_sim::{contact::Wobble, crash::Obstacle, crossing::graze, lying::Lying, shock::Shock};
use bevy::prelude::*;

use crate::{
    bike::{self, Bike, Motorbike, Wobbling},
    client::Client,
    crossing::{self, Crossing},
    knock::{Knocked, Struck},
    noise::Clash,
    parts::Smashed,
};

/// How fast a kicked animal slides at first, as a share of the speed at which it runs.
const SLIDES: f32 = 0.6;

/// Share of the speed of a bike that a client feels like a jolt when it falls over someone.
const FALLS: f32 = 0.5;

/// Someone who is not on their feet after a hit.
#[derive(Component, Debug, Clone, Copy, PartialEq)]
pub struct Floored {
    /// Since the hit, in seconds.
    pub seconds: f32,
    /// How the hit threw them, in metres per second.
    pub thrown: Vec3,
    /// How long they stay on the ground.
    pub lying: Lying,
}

impl Floored {
    /// The second of a fall without a pause that looks like this one.
    #[must_use]
    pub fn second(&self) -> f32 {
        self.lying.second(self.seconds)
    }

    /// How fast an animal acts that the driver kicked away, from 0 to 1. It slides on, lies still, and
    /// runs off when it is on its feet again.
    pub(crate) fn pace(floored: Option<&Self>) -> f32 {
        floored.map_or(1.0, |it| SLIDES * Lying::slides(it.seconds))
    }

    /// Whether they are on their feet again.
    #[must_use]
    pub fn is_over(&self) -> bool {
        self.lying.is_over(self.seconds)
    }
}

/// A bike knocked someone over.
#[derive(Message, Debug, Clone, Copy, PartialEq)]
pub struct KnockedOver {
    /// Who fell.
    pub who: Entity,
    /// A person or an animal.
    pub what: Obstacle,
    /// The bike.
    pub bike: Entity,
    /// How fast the bike went, in metres per second.
    pub speed: f32,
}

/// Lets bikes and herds feel a hit.
pub struct FlooredPlugin;

impl Plugin for FlooredPlugin {
    fn build(&self, app: &mut App) {
        app.add_message::<KnockedOver>()
            .add_message::<Struck>()
            .add_message::<Smashed>()
            .add_message::<Clash>()
            .add_systems(
                FixedUpdate,
                (shake, thud, startle).after(crossing::cross).before(bike::drive),
            );
    }
}

type Shaken = (
    &'static Transform,
    &'static mut LinearVelocity,
    &'static mut Wobbling,
    Has<Bike>,
    Has<Knocked>,
);

/// An animal only makes the bike a little slower. A person takes more of its speed, and breaks parts of the
/// player's bike. A fast bike falls, and its clients mind that.
pub(crate) fn shake(
    mut commands: Commands,
    mut falls: MessageReader<KnockedOver>,
    people: Query<&Transform, Without<Motorbike>>,
    mut bikes: Query<Shaken, With<Motorbike>>,
    mut clients: Query<&mut Client>,
    mut smashed: MessageWriter<Smashed>,
) {
    for fall in falls.read() {
        let Ok((bike, mut velocity, mut wobbling, is_the_players, lies)) = bikes.get_mut(fall.bike)
        else {
            continue;
        };
        let Ok(who) = people.get(fall.who) else { continue };
        let ahead = bike::heading(bike);
        let to = who.translation - bike.translation;
        let clients_on_board = if is_the_players { clients.iter().count() as u8 } else { 0 };
        let shock = Shock { obstacle: fall.what, closing: fall.speed, clients: clients_on_board };
        if is_the_players && fall.what == Obstacle::Person {
            smashed.write(Smashed { obstacle: fall.what, closing: fall.speed });
        }
        // A bike that slides on its side already goes on sliding.
        if lies {
            continue;
        }
        if fall.what == Obstacle::Person && shock.falls() {
            // Whoever stands ahead pushes the bike back, and a little to the other side.
            let away = (-ahead - to.with_y(0.0).normalize_or_zero()).normalize_or(-ahead);
            let knocked = Knocked::new(shock, away, velocity.0, ahead);
            commands.entity(fall.bike).insert(knocked);
            if is_the_players {
                let jolt = FALLS * fall.speed;
                clients.iter_mut().for_each(|mut it| it.comfort_mut().jolt(jolt));
            }
            info!("the bike falls over someone");
            continue;
        }
        let speed = velocity.dot(ahead);
        let slower = if fall.what == Obstacle::Person {
            shock.lost().min(speed.abs()).copysign(speed)
        } else {
            graze(speed)
        };
        velocity.0 -= ahead * slower;
        wobbling.0 = Wobble::after_a_touch(fall.speed, to.dot(*bike.right()) < 0.0);
    }
}

/// Everyone near hears the hit.
fn thud(
    mut falls: MessageReader<KnockedOver>,
    bikes: Query<&Transform, With<Motorbike>>,
    mut clashes: MessageWriter<Clash>,
) {
    clashes.write_batch(falls.read().filter_map(|fall| {
        let at = bikes.get(fall.bike).ok()?.translation;
        Some(Clash { at, one: Obstacle::Bike, other: fall.what, closing: fall.speed })
    }));
}

/// A herd hurries away when a bike runs into one of them.
fn startle(mut struck: MessageReader<Struck>, mut crossings: Query<&mut Crossing>) {
    for hit in struck.read().filter(|hit| hit.shock.obstacle == Obstacle::Cattle) {
        crossings.iter_mut().for_each(|mut party| party.flee(hit.entity));
    }
}
