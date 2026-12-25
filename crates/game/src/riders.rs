//! Other moto-taxis on the street. Their rule is in `benskin_sim::traffic`.
//!
//! They are not in `SimulationPlugin`: without this plugin, the road is empty.

use std::f32::consts::PI;

use avian3d::prelude::*;
use benskin_sim::{
    contact::{Wobble, touch_shock},
    traffic::{Choice, Manner, Rider, Signals},
};
use benskin_streaming::domain::near::Band;
use bevy::prelude::*;

use crate::{
    bike::{self, Asked, Bike, Driven, Motorbike, Wobbling},
    crossing,
    ground::{Shape, Town},
    hazard,
    headlamp::HeadlampSwitch,
    on_foot::Player,
    rivals::{Respected, Taken},
    street,
};

mod choosing;
mod clients;

use choosing::{BikesNearby, choose, look_around, steer};
pub use clients::Waving;
use clients::{board, find_the_lanes, wait_somewhere_else};

/// Distance to the player under which a rider has physics and makes choices, and distance over
/// which they only slide along the street, in metres.
const NEAR: Band = Band { enter: 70.0, leave: 85.0 };
/// How far from the player the riders stay, along the street, in metres.
const END: f32 = street::HALF_LENGTH - 10.0;
/// A rider starts at least this far from the player, in metres.
const OUT_OF_SIGHT: f32 = 150.0;
/// Height and length of what touches another bike in a load wider than the bike, in metres. It is
/// low on purpose: a bike only touches another one at the height of its own collider.
const LOAD: Vec3 = Vec3::new(0.0, 0.3, 0.5);

/// The riders on the street.
#[derive(Resource, Debug, Clone, Copy, PartialEq, Eq)]
pub struct Traffic {
    /// The same seed always gives the same riders.
    pub seed: u64,
    /// How many come towards the player.
    pub from_the_front: u8,
    /// How many go the same way as the player at the start: half of them carry a load and are
    /// slower, and half are in a hurry.
    pub same_way: u8,
    /// How many people wave at the riders.
    pub clients: u8,
}

impl Traffic {
    /// Nobody but the player.
    pub const EMPTY: Self = Self { seed: 0, from_the_front: 0, same_way: 0, clients: 0 };
}

/// The part of the main street and of the road out where the riders ride.
#[derive(Resource, Debug, Clone, Copy, PartialEq)]
pub struct RidersRoad {
    /// Its far end, along `z`.
    pub far: f32,
    /// Its near end, along `z`.
    pub near: f32,
    /// Whether the riders stay around the player. If not, they use the whole road.
    pub around_the_player: bool,
}

impl RidersRoad {
    /// The street inside the neighbourhood, from one end to the other.
    pub const STREET: Self = Self { far: -END, near: END, around_the_player: false };

    /// The part that the riders use while the player is at `player`: its far and its near end.
    fn now(&self, player: f32) -> (f32, f32) {
        if self.around_the_player {
            let part = |z: f32| z.clamp(self.far, self.near);
            (part(player - END), part(player + END))
        } else {
            (self.far, self.near)
        }
    }
}

impl Default for RidersRoad {
    fn default() -> Self {
        Self { far: street::FAR_END + 10.0, near: END, around_the_player: true }
    }
}

impl Default for Traffic {
    fn default() -> Self {
        Self { seed: 88, from_the_front: 4, same_way: 4, clients: 2 }
    }
}

/// Two bikes touched.
#[derive(Message, Debug, Clone, Copy, PartialEq)]
pub struct Touched {
    /// Speed between the two bikes, in metres per second.
    pub closing: f32,
    /// Whether one of them is the player's.
    pub player: bool,
    /// Where they touched.
    pub at: Vec3,
}

/// Someone else on a moto-taxi.
#[derive(Component)]
pub struct OtherRider {
    rider: Rider,
    choice: Choice,
    since_choice: f32,
    /// 1 for a rider who goes towards +z, and -1 for one who goes the same way as the player.
    towards: f32,
    /// Decides at which steps this rider chooses.
    number: u32,
    /// How many times this rider crossed the street.
    crossings: u32,
    /// Whether the client that this rider stopped for already left the side of the street.
    boarded: bool,
}

/// Which bike someone rides, who sits on it, and what it carries. It never changes.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
#[require(HeadlampSwitch)]
pub struct TaxiLook {
    /// Decides the rider and the colour of the bike.
    pub number: u32,
    /// What it carries.
    pub manner: Manner,
}

impl OtherRider {
    fn new(manner: Manner, seed: u64, number: u32, crossings: u32, towards: f32) -> Self {
        // Each crossing of each rider has its own seed.
        let own = u64::from(number) << 32 | u64::from(crossings);
        let rider = Rider::new(manner, seed ^ own.wrapping_mul(0x9E37_79B9_7F4A_7C15));
        let choice = Choice {
            line: rider.home(),
            speed: manner.pace(),
            brakes: false,
            signals: Signals::default(),
        };
        Self { rider, choice, since_choice: 0.0, towards, number, crossings, boarded: false }
    }

    /// What this rider shows to the others.
    #[must_use]
    pub fn signals(&self) -> Signals {
        self.choice.signals
    }

    /// The number of this rider, from 0.
    #[must_use]
    pub fn number(&self) -> u32 {
        self.number
    }

    /// What this rider carries.
    #[must_use]
    pub fn manner(&self) -> Manner {
        self.rider.manner()
    }

    /// Where the rider starts: on their favourite line, at `z`.
    fn start(&self, shape: &Shape, z: f32) -> Transform {
        self.straight_on(shape, self.across(self.rider.home()), z)
    }

    /// The bike at `x`, `z`, pointing to the end of the street where the rider goes.
    fn straight_on(&self, shape: &Shape, x: f32, z: f32) -> Transform {
        let turned = if self.towards > 0.0 { PI } else { 0.0 };
        bike::standing(shape, x, z).with_rotation(Quat::from_rotation_y(turned))
    }

    fn is_at_the_end(&self, place: &Transform, (far, near): (f32, f32)) -> bool {
        let z = place.translation.z;
        if self.towards > 0.0 { z >= near } else { z <= far }
    }

    /// Turns a place across the street into one across this rider's road, with their right
    /// positive. It also turns it back.
    fn across(&self, x: f32) -> f32 {
        -x * self.towards
    }
}

/// Puts other riders on the street, and lets them ride.
pub struct RidersPlugin;

impl Plugin for RidersPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Traffic>()
            .init_resource::<RidersRoad>()
            .init_resource::<BikesNearby>()
            .init_resource::<Town>()
            .init_resource::<Respected>()
            .add_message::<Touched>()
            .add_message::<Taken>()
            .add_observer(touch)
            .add_systems(PostStartup, (spawn, find_the_lanes))
            .add_systems(
                FixedUpdate,
                (
                    start_again,
                    come_near,
                    slide,
                    board,
                    wait_somewhere_else,
                    look_around,
                    choose,
                    steer,
                )
                    .chain()
                    .after(crossing::cross)
                    .before(hazard::turn_back)
                    .before(bike::drive),
            );
    }
}

/// A rider who comes towards the player from `z`. `number` spreads the choices of the riders.
pub fn from_the_front(shape: &Shape, seed: u64, number: u32, z: f32) -> impl Bundle {
    moto_taxi(shape, OtherRider::new(Manner::Ordinary, seed, number, 0, 1.0), z)
}

/// A rider at `z` who goes the same way as the player at the start, towards -z.
pub fn the_same_way(shape: &Shape, manner: Manner, seed: u64, number: u32, z: f32) -> impl Bundle {
    moto_taxi(shape, OtherRider::new(manner, seed, number, 0, -1.0), z)
}

/// How far a load is behind the middle of the bike, in metres. The goat is on the lap.
pub(crate) fn load_behind(manner: Manner) -> f32 {
    if manner == Manner::WithGoat { -0.4 } else { 0.45 }
}

/// The bike, as wide as its load.
fn collider(manner: Manner) -> Collider {
    let width = 2.0 * manner.half_width();
    if width <= bike::SIZE.x {
        return bike::collider();
    }
    let load = Collider::cuboid(width, LOAD.y, LOAD.z);
    let bike = (Vec3::ZERO, Quat::IDENTITY, bike::collider());
    Collider::compound(vec![bike, (Vec3::Z * load_behind(manner), Quat::IDENTITY, load)])
}

fn moto_taxi(shape: &Shape, rider: OtherRider, z: f32) -> impl Bundle {
    let place = rider.start(shape, z);
    let velocity = LinearVelocity(bike::heading(&place) * rider.choice.speed);
    let collider = collider(rider.manner());
    let look = TaxiLook { number: rider.number, manner: rider.manner() };
    (
        Name::new("Other rider"),
        (rider, look),
        Asked::default(),
        bike::motorbike(place, collider),
        velocity,
        CollisionEventsEnabled,
    )
}

fn spawn(mut commands: Commands, traffic: Res<Traffic>, shape: Res<Shape>) {
    let count = u32::from(traffic.from_the_front);
    for number in 0..count {
        let z = -END * (number + 1) as f32 / count as f32;
        commands.spawn((from_the_front(&shape, traffic.seed, number, z), Far));
    }
    for number in 0..traffic.same_way {
        let pair = f32::from(number / 2);
        let (manner, z) = if number.is_multiple_of(2) {
            (load(traffic.seed, number), -45.0 - 70.0 * pair)
        } else {
            (Manner::Hurried, 60.0 + 70.0 * pair)
        };
        let number = count + u32::from(number);
        commands.spawn((the_same_way(&shape, manner, traffic.seed, number, z.min(END)), Far));
    }
    for number in 0..u32::from(traffic.clients) {
        let client = Waving { number, turn: 0, away: None };
        let place = client.place(&traffic, &shape, (-END, END));
        let who = client.who(&traffic);
        commands.spawn((Name::new("Waving client"), client, who, place, Visibility::default()));
    }
}

fn load(seed: u64, number: u8) -> Manner {
    const LOADS: [Manner; 3] = [Manner::ThreeClients, Manner::WithMattress, Manner::WithGoat];
    LOADS[((seed + u64::from(number / 2)) % 3) as usize]
}

/// A rider too far from the player to need physics.
#[derive(Component, Default)]
#[require(RigidBodyDisabled, ColliderDisabled)]
pub struct Far;

type Place = &'static Transform;

/// Gives physics to the riders near the player, and takes it from the others.
fn come_near(
    mut commands: Commands,
    road: Res<RidersRoad>,
    player: Player,
    mut riders: Query<(Entity, &OtherRider, &Transform, &mut LinearVelocity, Has<Far>)>,
) {
    let road = road.now(player.place().translation.z);
    for (entity, rider, place, mut velocity, far) in &mut riders {
        let near = NEAR.is_near(!far, place.translation.distance(player.place().translation))
            && !rider.is_at_the_end(place, road);
        if near && far {
            velocity.0 = bike::heading(place) * rider.manner().pace();
            commands.entity(entity).remove::<(Far, RigidBodyDisabled, ColliderDisabled)>();
        } else if !near && !far {
            commands.entity(entity).insert((Far, Wobbling::default()));
        }
    }
}

/// At the end of their part of the road, a rider goes back to the other end as someone else, unless
/// the player is there to see it. Until then, nobody sees them. The ground stops at the end of the
/// road, so this also holds for a rider next to the player.
fn start_again(
    mut commands: Commands,
    traffic: Res<Traffic>,
    shape: Res<Shape>,
    road: Res<RidersRoad>,
    player: Player<Without<OtherRider>>,
    mut riders: Query<(Entity, &mut OtherRider, &mut Transform, &mut Visibility)>,
) {
    let road = road.now(player.place().translation.z);
    for (entity, mut rider, mut place, mut visibility) in &mut riders {
        if !rider.is_at_the_end(&place, road) {
            continue;
        }
        commands.entity(entity).insert((Far, Wobbling::default()));
        let start = if rider.towards > 0.0 { road.0 } else { road.1 };
        let seen = (player.place().translation.z - start).abs() < OUT_OF_SIGHT;
        visibility.set_if_neq(if seen { Visibility::Hidden } else { Visibility::Inherited });
        if !seen {
            let OtherRider { towards, number, crossings, .. } = *rider;
            let manner = rider.manner();
            *rider = OtherRider::new(manner, traffic.seed, number, crossings + 1, towards);
            *place = rider.start(&shape, start);
        }
    }
}

/// Far from the player, a rider follows the street without physics.
fn slide(
    time: Res<Time>,
    shape: Res<Shape>,
    road: Res<RidersRoad>,
    mut riders: Query<(&OtherRider, &mut Transform), With<Far>>,
) {
    for (rider, mut place) in &mut riders {
        let z = place.translation.z + rider.manner().pace() * rider.towards * time.delta_secs();
        *place = rider.straight_on(&shape, place.translation.x, z.clamp(road.far, road.near));
    }
}

type Touching =
    (Place, &'static mut LinearVelocity, &'static Driven, &'static mut Wobbling, Has<Bike>);

/// Both bikes wobble and lose some speed, which shakes a client. A bike that still wobbles does
/// not feel the same touch twice. The physics already stopped two bikes that hit head-on: then
/// little speed is left to lose, and the stop itself shakes the client.
fn touch(
    hit: On<CollisionStart>,
    mut bikes: Query<Touching, With<Motorbike>>,
    mut touched: MessageWriter<Touched>,
) {
    let Ok(mut pair) = bikes.get_many_mut([hit.collider1, hit.collider2]) else { return };
    let closing = pair[0].2.0.distance(pair[1].2.0);
    let apart = pair[0].0.translation - pair[1].0.translation;
    let player = pair.iter().any(|bike| bike.4);
    let at = pair[1].0.translation + apart / 2.0;
    let mut felt = false;
    for ((place, velocity, _, wobbling, _), away) in pair.iter_mut().zip([apart, -apart]) {
        if !wobbling.0.is_over() {
            continue;
        }
        felt = true;
        let ahead = bike::heading(place);
        let shock = touch_shock(velocity.dot(ahead), closing);
        velocity.0 -= ahead * shock;
        wobbling.0 = Wobble::after_a_touch(closing, place.right().dot(away) < 0.0);
    }
    if felt {
        touched.write(Touched { closing, player, at });
    }
}

#[cfg(test)]
mod tests;
