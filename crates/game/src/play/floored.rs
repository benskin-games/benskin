//! Those whom a bike knocks over, and what it does to the bike. When someone falls is in
//! `benskin_sim::crossing`. How they fall is only for the eyes, in [`floored_view`](crate::floored_view).

use avian3d::prelude::LinearVelocity;
use benskin_sim::{contact::Wobble, crash::Obstacle, crossing::graze, lying::Lying};
use bevy::prelude::*;

use crate::{
    bike::{self, Motorbike, Wobbling},
    crossing::{self, Crossing},
    knock::Struck,
    noise::Clash,
};

/// How fast a kicked animal slides at first, as a share of the speed at which it runs.
const SLIDES: f32 = 0.6;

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
            .add_message::<Clash>()
            .add_systems(
                FixedUpdate,
                (shake, thud, startle).after(crossing::cross).before(bike::drive),
            );
    }
}

type Shaken = (&'static Transform, &'static mut LinearVelocity, &'static mut Wobbling);

/// The bike goes on, a little slower, and its handlebars shake.
fn shake(
    mut falls: MessageReader<KnockedOver>,
    people: Query<&Transform, Without<Motorbike>>,
    mut bikes: Query<Shaken, With<Motorbike>>,
) {
    for fall in falls.read() {
        let Ok((bike, mut velocity, mut wobbling)) = bikes.get_mut(fall.bike) else { continue };
        let Ok(who) = people.get(fall.who) else { continue };
        let ahead = bike::heading(bike);
        let slower = graze(velocity.dot(ahead));
        velocity.0 -= ahead * slower;
        let is_left = (who.translation - bike.translation).dot(*bike.right()) < 0.0;
        wobbling.0 = Wobble::after_a_touch(fall.speed, is_left);
    }
}

/// Everyone near hears the hit. A person is as soft as a goat.
fn thud(
    mut falls: MessageReader<KnockedOver>,
    bikes: Query<&Transform, With<Motorbike>>,
    mut clashes: MessageWriter<Clash>,
) {
    clashes.write_batch(falls.read().filter_map(|fall| {
        let at = bikes.get(fall.bike).ok()?.translation;
        Some(Clash { at, one: Obstacle::Bike, other: Obstacle::Animal, closing: fall.speed })
    }));
}

/// A herd hurries away when a bike runs into one of them.
fn startle(mut struck: MessageReader<Struck>, mut crossings: Query<&mut Crossing>) {
    for hit in struck.read().filter(|hit| hit.shock.obstacle == Obstacle::Cattle) {
        crossings.iter_mut().for_each(|mut party| party.flee(hit.entity));
    }
}
