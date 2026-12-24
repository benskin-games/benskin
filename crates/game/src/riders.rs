//! Other moto-taxis on the street. Their rule is in `benskin_sim::traffic`.
//!
//! They are not in `SimulationPlugin`: without this plugin, the road is empty.

use std::f32::consts::PI;

use avian3d::prelude::*;
use benskin_sim::{
    contact::{Wobble, touch_shock},
    traffic::{
        Choice, Hazard, HazardKind, Manner, OtherBike, Plea, Rider, SEES, SEES_CLIENT, Sight,
        Signals, chooses, steer_towards, waiting_place,
    },
    waiting::WaitingPlaces,
};
use benskin_streaming::domain::near::Band;
use bevy::prelude::*;

use crate::{
    bike::{self, Asked, Bike, Driven, Motorbike, Wobbling},
    cars::Car,
    client::{self, Passenger},
    crossing::{self, Crossing},
    ground::{Shape, Town},
    hazard::{self, GOAT_SIZE, Goat, POTHOLE_SIZE, PUDDLE_SIZE, Pothole, Puddle},
    headlamp::HeadlampSwitch,
    horn::Horn,
    on_foot::{self, OnFoot, Player},
    street,
};

/// Distance to the player under which a rider has physics and makes choices, and distance over
/// which they only slide along the street, in metres.
const NEAR: Band = Band { enter: 70.0, leave: 85.0 };
/// How far from the player the riders stay, along the street, in metres.
const END: f32 = street::HALF_LENGTH - 10.0;
/// A client who waits further than this from the player gives up, in metres.
const TOO_FAR_TO_WAIT: f32 = END + 60.0;
/// The same for one who waits beside a lane, or while the player rides through the lanes.
const TOO_FAR_IN_THE_LANES: f32 = 180.0;
/// A rider starts at least this far from the player, in metres.
const OUT_OF_SIGHT: f32 = 150.0;

/// Height and length of what touches another bike in a load wider than the bike, in metres. It is
/// low on purpose: a bike only touches another one at the height of its own collider.
const LOAD: Vec3 = Vec3::new(0.0, 0.3, 0.5);
/// How far a rider can stop from the client they take, along the street, in metres.
const NEXT_TO: f32 = 8.0;
/// How long a place stays empty after a client left, in seconds.
const NOBODY_WAITS: f32 = 20.0;
/// Nobody appears closer to the player than this, in metres.
const NOBODY_APPEARS: f32 = 60.0;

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
}

/// Someone else on a moto-taxi.
#[derive(Component)]
#[require(HeadlampSwitch)]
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
            .add_message::<Touched>()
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
    (
        Name::new("Other rider"),
        rider,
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

/// Someone who waits beside the street and waves at every moto-taxi.
#[derive(Component)]
pub struct Waving {
    number: u32,
    /// How many people waited here before.
    turn: u32,
    /// How long ago the last one left, in seconds. `None` when someone waits.
    away: Option<f32>,
}

impl Waving {
    /// Whether someone is there.
    #[must_use]
    pub fn waits(&self) -> bool {
        self.away.is_none()
    }

    /// Gets on a bike, and leaves the side of the street.
    pub(crate) fn leaves(&mut self, visibility: &mut Mut<Visibility>) {
        self.away = Some(0.0);
        visibility.set_if_neq(Visibility::Hidden);
    }

    /// The turn of this person among all those who wait on the street.
    fn turn_of_all(&self, traffic: &Traffic) -> u32 {
        self.turn * u32::from(traffic.clients) + self.number
    }

    fn who(&self, traffic: &Traffic) -> Passenger {
        Passenger::at_turn(traffic.seed, self.turn_of_all(traffic))
    }

    fn place(&self, traffic: &Traffic, shape: &Shape, (far, near): (f32, f32)) -> Transform {
        let (x, along) = waiting_place(traffic.seed, self.turn_of_all(traffic), near - far);
        Self::stands(shape, (x, along + far))
    }

    fn stands(shape: &Shape, (x, z): (f32, f32)) -> Transform {
        Transform::from_xyz(x, shape.0.height(x, z) + client::SIZE.y / 2.0, z)
    }
}

type NearRider = (Without<Far>, Without<Waving>);
type WhoWaits = (&'static mut Waving, &'static mut Transform, &'static mut Visibility);
type WhoIsNext = (WhoWaits, &'static mut Passenger);

/// The other riders only see the clients of the main street, and not the ones of the lanes.
fn is_on_the_main_street(client: &Transform) -> bool {
    client.translation.x.abs() < NEXT_TO
}

/// The nearest client gets on the bike that stopped. They cross the road for it.
fn board(mut riders: Query<(&mut OtherRider, Place), NearRider>, mut clients: Query<WhoWaits>) {
    for (mut rider, bike) in &mut riders {
        let ready = rider.rider.took_the_client();
        if rider.boarded == ready {
            continue;
        }
        rider.boarded = ready;
        if !ready {
            continue;
        }
        let distance = |client: &Transform| (client.translation.z - bike.translation.z).abs();
        let nearest = clients
            .iter_mut()
            .filter(|(client, place, _)| client.waits() && is_on_the_main_street(place))
            .filter(|(_, place, _)| distance(place) < NEXT_TO)
            .min_by(|one, other| distance(&one.1).total_cmp(&distance(&other.1)));
        if let Some((mut client, _, mut visibility)) = nearest {
            client.leaves(&mut visibility);
        }
    }
}

/// Where people wait beside the lanes.
#[derive(Resource)]
struct Lanes(WaitingPlaces);

fn find_the_lanes(mut commands: Commands, town: Res<Town>) {
    commands.insert_resource(Lanes(WaitingPlaces::of(&town.0)));
}

/// Some time after a client left, someone else waits somewhere else: near the player when they
/// ride through the lanes. The player never sees them appear.
fn wait_somewhere_else(
    time: Res<Time>,
    traffic: Res<Traffic>,
    shape: Res<Shape>,
    road: Res<RidersRoad>,
    lanes: Res<Lanes>,
    player: Player<Without<Waving>>,
    mut clients: Query<WhoIsNext>,
) {
    let player = player.place();
    let road = road.now(player.translation.z);
    let driver = (player.translation.x, player.translation.z);
    for ((mut client, mut place, mut visibility), mut who) in &mut clients {
        // The player left them behind, on a long road or in the lanes.
        let away = (place.translation - player.translation).xz();
        let alone = if lanes.0.is_beside_a_lane(driver) || !is_on_the_main_street(&place) {
            away.length() > TOO_FAR_IN_THE_LANES
        } else {
            away.y.abs() > TOO_FAR_TO_WAIT && road != (-END, END)
        };
        if client.waits() && alone {
            client.away = Some(NOBODY_WAITS);
            visibility.set_if_neq(Visibility::Hidden);
        }
        let Some(away) = client.away else { continue };
        let away = away + time.delta_secs();
        client.away = Some(away);
        let next = Waving { number: client.number, turn: client.turn + 1, away: None };
        let beside_a_lane = lanes.0.near(driver, traffic.seed, next.turn_of_all(&traffic));
        let there = beside_a_lane
            .map_or_else(|| next.place(&traffic, &shape, road), |at| Waving::stands(&shape, at));
        let seen = there.translation.distance(player.translation) < NOBODY_APPEARS;
        if away > NOBODY_WAITS && !seen {
            *who = next.who(&traffic);
            *client = next;
            *place = there;
            visibility.set_if_neq(Visibility::Inherited);
        }
    }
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

/// Another bike or a car, as the street sees it.
struct Seen {
    entity: Entity,
    place: Vec3,
    velocity: Vec3,
    /// The direction it points to.
    ahead: Vec3,
    half_width: f32,
    /// How much further than a bike it reaches along the street.
    longer: f32,
    signals: Signals,
    honks: bool,
}

type AnyBike = (Entity, Place, &'static LinearVelocity, Option<&'static OtherRider>);
type Choosing = (Entity, &'static mut OtherRider, Place, &'static LinearVelocity);
/// A puddle that dried out has no collider, and nobody avoids it.
type OnTheRoad = (Or<(With<Pothole>, With<Puddle>, With<Goat>)>, Without<ColliderDisabled>);
type Hazards<'w, 's> = Query<'w, 's, (Place, Has<Pothole>, Has<Puddle>), OnTheRoad>;

/// The bikes near the player at the start of a step, the player's included.
#[derive(Resource, Default)]
struct BikesNearby(Vec<Seen>);

/// Riders all see the street of the same moment, whatever their order.
fn look_around(
    mut nearby: ResMut<BikesNearby>,
    horn: Option<Res<Horn>>,
    bikes: Query<AnyBike, (With<Motorbike>, Without<Far>)>,
    cars: Query<(Entity, &Car, Place)>,
) {
    let honks = horn.is_some_and(|horn| horn.is_heard());
    nearby.0.clear();
    nearby.0.extend(bikes.iter().map(|(entity, place, velocity, rider)| {
        let ahead = bike::heading(place);
        let load = rider.map_or(Manner::Ordinary, |rider| rider.manner()).half_width();
        // A bike across the road is as wide as it is long.
        let sideways = ahead.x.abs();
        Seen {
            entity,
            place: place.translation,
            velocity: velocity.0,
            ahead,
            half_width: load.max(sideways * bike::SIZE.z / 2.0),
            longer: 0.0,
            signals: rider.map(OtherRider::signals).unwrap_or_default(),
            // Only the player has a horn.
            honks: honks && rider.is_none(),
        }
    }));
    nearby.0.extend(cars.iter().filter(|(_, car, _)| car.is_here()).map(|(entity, car, place)| {
        let ahead = place.rotation * Vec3::Z;
        let half = car.half();
        // A car of the heavy axis crosses the street sideways.
        let (half_width, half_length) =
            if ahead.x.abs() > ahead.z.abs() { (half.y, half.x) } else { (half.x, half.y) };
        Seen {
            entity,
            place: place.translation,
            velocity: ahead * car.speed(),
            ahead,
            half_width,
            longer: (half_length - bike::SIZE.z / 2.0).max(0.0),
            signals: Signals::default(),
            honks: false,
        }
    }));
}

/// Lets the riders whose turn it is choose their line, their speed and their signals.
fn choose(
    (time, bikes): (Res<Time>, Res<BikesNearby>),
    mut step: Local<u32>,
    mut riders: Query<Choosing, Without<Far>>,
    hazards: Hazards,
    crossings: Query<&Crossing>,
    walker: Query<Place, With<OnFoot>>,
    clients: Query<(&Waving, Place)>,
) {
    *step = step.wrapping_add(1);
    for (entity, mut rider, place, velocity) in &mut riders {
        rider.since_choice += time.delta_secs();
        if !chooses(*step, rider.number) {
            continue;
        }
        let ahead = |z: f32| (z - place.translation.z) * rider.towards;
        let hazards: Vec<_> = hazards
            .iter()
            .map(|(hazard, pothole, puddle)| {
                let (kind, width) = match (pothole, puddle) {
                    (true, _) => (HazardKind::Pothole, POTHOLE_SIZE.x),
                    (_, true) => (HazardKind::Puddle, PUDDLE_SIZE.x),
                    _ => (HazardKind::Goat, GOAT_SIZE.x),
                };
                Hazard {
                    kind,
                    across: rider.across(hazard.translation.x),
                    ahead: ahead(hazard.translation.z),
                    // A puddle grows in the rain.
                    half_width: width * hazard.scale.x / 2.0,
                }
            })
            .chain(crossings.iter().flat_map(Crossing::on_the_road).map(|(member, z)| Hazard {
                kind: if member.who.is_solid() { HazardKind::Block } else { HazardKind::Person },
                across: rider.across(member.across),
                ahead: ahead(z),
                half_width: member.who.size()[0] / 2.0,
            }))
            .chain(walker.iter().map(|walker| Hazard {
                kind: HazardKind::Person,
                across: rider.across(walker.translation.x),
                ahead: ahead(walker.translation.z),
                half_width: on_foot::RADIUS,
            }))
            .filter(|hazard| hazard.ahead.abs() < SEES)
            .collect();
        let others: Vec<_> = bikes
            .0
            .iter()
            .filter(|other| other.entity != entity)
            .map(|other| OtherBike {
                across: rider.across(other.place.x),
                ahead: nearest_part(ahead(other.place.z), other.longer),
                half_width: other.half_width,
                speed: other.velocity.z * rider.towards,
                faces_me: other.ahead.z * rider.towards < 0.0,
                // The headlamp has no button yet.
                plea: Plea { horn: other.honks, headlamp: other.signals.light },
                signals: other.signals,
            })
            .filter(|other| other.ahead.abs() < SEES)
            .collect();
        let client = clients
            .iter()
            .filter(|(client, place)| client.waits() && is_on_the_main_street(place))
            .map(|(_, client)| ahead(client.translation.z))
            .filter(|ahead| (SEES_CLIENT.0..SEES_CLIENT.1).contains(ahead))
            .min_by(|one, other| one.abs().total_cmp(&other.abs()));
        let sight = Sight {
            across: rider.across(place.translation.x),
            speed: velocity.dot(bike::heading(place)),
            hazards: &hazards,
            bikes: &others,
            client,
        };
        let seconds = std::mem::take(&mut rider.since_choice);
        rider.choice = rider.rider.choose(&sight, seconds);
    }
}

/// Where a bike would be whose end is where that of a longer vehicle is.
fn nearest_part(ahead: f32, longer: f32) -> f32 {
    (ahead.abs() - longer).max(0.0).copysign(ahead)
}

/// Holds the handlebars between two choices.
fn steer(mut riders: Query<(&OtherRider, Place, &LinearVelocity, &mut Asked), Without<Far>>) {
    for (rider, place, velocity, mut asked) in &mut riders {
        let ahead = bike::heading(place);
        let Choice { line, speed, brakes, .. } = rider.choice;
        let across = rider.across(place.translation.x);
        let lean = rider.across(ahead.x);
        let steer = steer_towards(line, across, lean, velocity.dot(ahead));
        *asked = Asked { speed, brakes, steer };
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
        touched.write(Touched { closing, player });
    }
}

#[cfg(test)]
mod tests {
    use bevy::time::TimeUpdateStrategy;
    use std::time::Duration;

    use super::*;

    #[test]
    fn eight_riders_near_the_player_never_all_choose_at_the_same_step() {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, TransformPlugin, crate::SimulationPlugin, RidersPlugin))
            .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_micros(15_625)))
            .insert_resource(Traffic::EMPTY);
        app.finish();
        app.cleanup();
        app.update();
        let shape = app.world().resource::<Shape>().clone();
        for number in 0..8u8 {
            let z = -10.0 - 7.0 * f32::from(number);
            app.world_mut().spawn(from_the_front(&shape, 1, number.into(), z));
        }
        let mut choices = 0;
        for _ in 0..64 {
            app.update();
            let world = app.world_mut();
            let mut riders = world.query_filtered::<&OtherRider, Without<Far>>();
            let now = riders.iter(world).filter(|rider| rider.since_choice == 0.0).count();
            assert!(now <= 2, "{now} riders choose at once");
            choices += now;
        }
        assert!((78..=90).contains(&choices), "{choices} choices in a second");
    }

    #[test]
    fn riders_hear_the_horn_from_the_bike_of_the_player_only() {
        let mut app = App::new();
        app.init_resource::<BikesNearby>()
            .insert_resource(Horn::sounding())
            .add_systems(Update, look_around);
        let player = (Motorbike, Transform::default(), LinearVelocity::ZERO);
        let player = app.world_mut().spawn(player).id();
        app.world_mut().spawn(from_the_front(&Shape::default(), 1, 1, -10.0));
        app.update();
        let seen = &app.world().resource::<BikesNearby>().0;
        assert_eq!(seen.len(), 2);
        for bike in seen {
            assert_eq!(bike.honks, bike.entity == player);
        }
    }
}
