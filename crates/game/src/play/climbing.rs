//! Someone gets on the player's bike, or off it: the driver or a client. How long it takes is in
//! `benskin_sim::climb`, and `climbing_view` shows it.
//!
//! The player's bike stands still meanwhile. Whoever was hit on it loses their seat at once.

use avian3d::prelude::RigidBody;
use benskin_sim::{
    climb::{Climb, Room, Side},
    hurry::Hurry,
};
use bevy::prelude::*;

use crate::{
    bike::{self, Bike},
    bike_motion::OnStand,
    busy::{self, Busy},
    client::{self, Client, Passenger},
    floor::Floor,
    knock::Knocked,
    moving::{Beyond, Moves},
    on_foot::{self, OnFoot},
    riders::Waving,
    rides::{GoesTo, Patience, Travels},
    runaway::Flees,
    strangers::OnBoard,
    way_home::{self, WalksHome},
};

/// Where the driver stands beside the bike, behind its middle, in metres: near the handlebar, and where
/// he gets off.
const DRIVER_SEAT: f32 = 0.0;
/// How much faster than their walk someone comes to a bike that waits.
const HURRIES: f32 = 1.4;

/// The one on foot who gets on the bike, or who just got off. Until they walk, the one on the seat
/// shows what they do.
#[derive(Component, Debug, Clone, Copy, PartialEq)]
pub struct Climbs {
    /// The one on the seat: a client, or the bike itself for its driver.
    pub(crate) seat: Entity,
    pub(crate) climb: Climb,
}

impl Climbs {
    /// The driver, who stands at `walker`.
    pub(crate) fn driver(
        bike: (Entity, &Transform),
        room: Room,
        walker: Vec3,
        gets_off: bool,
    ) -> Self {
        let side = Side::of(seen_from(bike.1, walker).0);
        let climb = if gets_off { Climb::off } else { Climb::on };
        Self { seat: bike.0, climb: climb(side, DRIVER_SEAT, None).around(room) }
    }

    /// A client, who stands at `walker`.
    pub(crate) fn client(
        (seat, who): (Entity, Option<Passenger>),
        behind: f32,
        (bike, room): (&Transform, Room),
        walker: Vec3,
        gets_off: bool,
    ) -> Self {
        let near = Side::of(seen_from(bike, walker).0);
        let side = who.and_then(Passenger::only_side).unwrap_or(near);
        let climb = if gets_off { Climb::off } else { Climb::on };
        let hurry = who.map_or(Hurry::Ordinary, Passenger::hurry);
        let from = room.door.unwrap_or(client::seat().z + behind);
        Self { seat, climb: climb(side, from, Some(hurry)).around(room).as_a_client() }
    }

    /// How far they are on the way from their feet to the seat, or `None` while they walk.
    pub(crate) fn share(&self) -> Option<f32> {
        self.climb.share()
    }

    /// Which way someone at `walker` goes to get on.
    pub(crate) fn way(&self, bike: &Transform, walker: Vec3) -> Option<Vec2> {
        if self.share().is_some() {
            return None;
        }
        let (x, z) = self.climb.next_place(seen_from(bike, walker));
        let to = bike.translation + *bike.right() * x - bike::heading(bike) * z;
        Some((to - walker).xz())
    }
}

/// A place, seen from the middle of the bike: to its right, and to its back.
fn seen_from(bike: &Transform, place: Vec3) -> (f32, f32) {
    let away = place - bike.translation;
    (away.dot(*bike.right()), -away.dot(bike::heading(bike)))
}

/// Someone who was a client and still sits on the bike, until they are off.
#[derive(Component, Debug, Clone, Copy)]
pub struct Leaves;

/// The ride of this client is over. They stay on the seat until they are off, but their things are
/// on the ground first.
pub(crate) fn end_the_ride(commands: &mut Commands, client: Entity) {
    commands
        .entity(client)
        .remove::<(Client, Travels, Flees, GoesTo, Patience, OnBoard, Moves, Beyond)>()
        .insert(Leaves);
}

/// Whether this one is still on the way to their seat, or off it.
pub(crate) fn is_climbing(climbers: &Query<&Climbs>, seat: Entity) -> bool {
    climbers.iter().any(|climbs| climbs.seat == seat)
}

/// Lets people get on and off.
pub struct ClimbingPlugin;

impl Plugin for ClimbingPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            FixedUpdate,
            (come, climb, clear_the_seat)
                .chain()
                .after(on_foot::walk)
                .after(way_home::set_down)
                .before(way_home::go_home),
        );
    }
}

/// Someone who gets on, and has no body that pushes them.
type Comes = (With<Waving>, Without<Bike>);

/// Who walks to the bike to get on. The driver has a body, so `on_foot` walks him.
fn come(
    (time, floor): (Res<Time>, Floor),
    bike: Single<&Transform, With<Bike>>,
    mut people: Query<(&Climbs, &mut Transform, &Passenger), Comes>,
) {
    for (climbs, mut place, &who) in &mut people {
        let Some(way) = climbs.way(*bike, place.translation) else { continue };
        let walks = way_home::walking_speed(Some(who));
        let step = way.clamp_length_max(walks * HURRIES * time.delta_secs());
        let Vec2 { x, y: z } = place.translation.xz() + step;
        place.translation = floor.body((x, z)).translation;
    }
}

type Climber = (
    Entity,
    &'static mut Climbs,
    &'static Transform,
    &'static mut Visibility,
    Has<OnFoot>,
    Has<WalksHome>,
);
type TheBike = (Entity, &'static Transform, Has<OnStand>, Has<Knocked>);

pub(crate) fn climb(
    mut commands: Commands,
    time: Res<Time>,
    bike: Single<TheBike, With<Bike>>,
    seats: Query<()>,
    mut climbers: Query<Climber, Without<Bike>>,
) {
    let (bike, stands, is_parked, is_hit) = *bike;
    for (walker, mut climbs, place, mut look, is_the_driver, walks_home) in &mut climbers {
        let gets_off = climbs.climb.gets_off();
        let has_a_seat = seats.contains(climbs.seat) && (!is_the_driver || is_parked);
        let is_over = climbs.climb.go(seen_from(stands, place.translation), time.delta_secs());
        // The one on the seat shows them now, and nobody is there twice.
        let on_their_feet = climbs.share().is_none();
        if !is_over && !is_hit && has_a_seat {
            look.set_if_neq(if on_their_feet { Visibility::Inherited } else { Visibility::Hidden });
            continue;
        }
        let mut person = commands.entity(walker);
        person.remove::<Climbs>();
        if is_the_driver {
            person.remove::<Busy>();
            if !gets_off && has_a_seat {
                person.despawn();
                commands.entity(bike).remove::<OnStand>().insert(RigidBody::Dynamic);
                continue;
            }
        } else if walks_home {
            commands.entity(climbs.seat).try_despawn();
        }
        let is_there = is_the_driver || walks_home;
        look.set_if_neq(if is_there { Visibility::Inherited } else { Visibility::Hidden });
    }
}

/// Nobody shows the way of this one off the bike: they jumped, or were thrown.
fn clear_the_seat(
    mut commands: Commands,
    left: Query<Entity, With<Leaves>>,
    climbers: Query<&Climbs>,
) {
    for seat in &left {
        if !is_climbing(&climbers, seat) {
            commands.entity(seat).try_despawn();
        }
    }
}

/// Keeps the hands of a driver full who gets on or off.
pub(crate) fn hands_full() -> Busy {
    Busy::until_done(busy::Work::Climbs)
}
