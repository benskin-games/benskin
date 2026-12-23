//! Other moto-taxis on the street. Their rule is in `benskin_sim::traffic`.
//!
//! They are not in `SimulationPlugin`: without this plugin, the road is empty.

use std::f32::consts::PI;

use avian3d::prelude::*;
use benskin_sim::{
    contact::{Wobble, touch_shock},
    traffic::{
        Choice, Hazard, HazardKind, Manner, OtherBike, Plea, Rider, SEES, Sight, Signals, chooses,
        steer_towards,
    },
};
use benskin_streaming::domain::near::Band;
use bevy::prelude::*;

use crate::{
    bike::{self, Asked, Bike, Driven, Motorbike, Wobbling},
    ground::Shape,
    hazard::{self, GOAT_SIZE, Goat, POTHOLE_SIZE, PUDDLE_SIZE, Pothole, Puddle},
    street,
};

/// Distance to the player under which a rider has physics and makes choices, and distance over
/// which they only slide along the street, in metres.
const NEAR: Band = Band { enter: 70.0, leave: 85.0 };
/// How close to the end of the ground the riders turn around, in metres.
const END: f32 = street::HALF_LENGTH - 10.0;
/// A rider starts at least this far from the player, in metres.
const OUT_OF_SIGHT: f32 = 150.0;

/// The riders on the street.
#[derive(Resource, Debug, Clone, Copy, PartialEq, Eq)]
pub struct Traffic {
    /// The same seed always gives the same riders.
    pub seed: u64,
    /// How many come towards the player.
    pub from_the_front: u8,
}

impl Default for Traffic {
    fn default() -> Self {
        Self { seed: 88, from_the_front: 4 }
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
        Self { rider, choice, since_choice: 0.0, towards, number, crossings }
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

    /// Where the rider starts: on their favourite line, at `z`.
    fn start(&self, shape: &Shape, z: f32) -> Transform {
        self.straight_on(shape, self.across(self.rider.home()), z)
    }

    /// The bike at `x`, `z`, pointing to the end of the street where the rider goes.
    fn straight_on(&self, shape: &Shape, x: f32, z: f32) -> Transform {
        let turned = if self.towards > 0.0 { PI } else { 0.0 };
        bike::standing(shape, x, z).with_rotation(Quat::from_rotation_y(turned))
    }

    fn is_at_the_end(&self, place: &Transform) -> bool {
        place.translation.z * self.towards >= END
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
            .init_resource::<BikesNearby>()
            .add_message::<Touched>()
            .add_observer(touch)
            .add_systems(PostStartup, spawn)
            .add_systems(
                FixedUpdate,
                (start_again, come_near, slide, look_around, choose, steer)
                    .chain()
                    .before(hazard::turn_back)
                    .before(bike::drive),
            );
    }
}

/// A rider who comes towards the player from `z`. `number` spreads the choices of the riders.
pub fn from_the_front(shape: &Shape, seed: u64, number: u32, z: f32) -> impl Bundle {
    let rider = OtherRider::new(Manner::Ordinary, seed, number, 0, 1.0);
    let place = rider.start(shape, z);
    let velocity = LinearVelocity(bike::heading(&place) * rider.choice.speed);
    (
        Name::new("Other rider"),
        rider,
        Asked::default(),
        bike::motorbike(place),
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
}

/// A rider too far from the player to need physics.
#[derive(Component, Default)]
#[require(RigidBodyDisabled, ColliderDisabled)]
pub struct Far;

type Place = &'static Transform;

/// Gives physics to the riders near the player, and takes it from the others.
fn come_near(
    mut commands: Commands,
    player: Single<Place, With<Bike>>,
    mut riders: Query<(Entity, &OtherRider, &Transform, &mut LinearVelocity, Has<Far>)>,
) {
    for (entity, rider, place, mut velocity, far) in &mut riders {
        let near = NEAR.is_near(!far, place.translation.distance(player.translation))
            && !rider.is_at_the_end(place);
        if near && far {
            velocity.0 = bike::heading(place) * rider.rider.manner().pace();
            commands.entity(entity).remove::<(Far, RigidBodyDisabled, ColliderDisabled)>();
        } else if !near && !far {
            commands.entity(entity).insert((Far, Wobbling::default()));
        }
    }
}

/// At the end of the street, a rider goes back to the other end as someone else, unless the
/// player is there to see it. Until then, nobody sees them. The ground stops there, so this also
/// holds for a rider next to the player.
fn start_again(
    mut commands: Commands,
    traffic: Res<Traffic>,
    shape: Res<Shape>,
    player: Single<Place, (With<Bike>, Without<OtherRider>)>,
    mut riders: Query<(Entity, &mut OtherRider, &mut Transform, &mut Visibility)>,
) {
    for (entity, mut rider, mut place, mut visibility) in &mut riders {
        if !rider.is_at_the_end(&place) {
            continue;
        }
        commands.entity(entity).insert((Far, Wobbling::default()));
        let start = -END * rider.towards;
        let seen = (player.translation.z - start).abs() < OUT_OF_SIGHT;
        visibility.set_if_neq(if seen { Visibility::Hidden } else { Visibility::Inherited });
        if !seen {
            let OtherRider { towards, number, crossings, .. } = *rider;
            let manner = rider.rider.manner();
            *rider = OtherRider::new(manner, traffic.seed, number, crossings + 1, towards);
            *place = rider.start(&shape, start);
        }
    }
}

/// Far from the player, a rider follows the street without physics.
fn slide(
    time: Res<Time>,
    shape: Res<Shape>,
    mut riders: Query<(&OtherRider, &mut Transform), With<Far>>,
) {
    for (rider, mut place) in &mut riders {
        let z =
            place.translation.z + rider.rider.manner().pace() * rider.towards * time.delta_secs();
        *place = rider.straight_on(&shape, place.translation.x, z.clamp(-END, END));
    }
}

/// Another bike, as the street sees it.
struct Seen {
    entity: Entity,
    place: Vec3,
    velocity: Vec3,
    /// The direction it points to.
    ahead: Vec3,
    half_width: f32,
    signals: Signals,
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
    bikes: Query<AnyBike, (With<Motorbike>, Without<Far>)>,
) {
    nearby.0.clear();
    nearby.0.extend(bikes.iter().map(|(entity, place, velocity, rider)| {
        let ahead = bike::heading(place);
        let load = rider.map_or(Manner::Ordinary, |rider| rider.rider.manner()).half_width();
        // A bike across the road is as wide as it is long.
        let sideways = ahead.x.abs();
        Seen {
            entity,
            place: place.translation,
            velocity: velocity.0,
            ahead,
            half_width: load.max(sideways * bike::SIZE.z / 2.0),
            signals: rider.map(OtherRider::signals).unwrap_or_default(),
        }
    }));
}

/// Lets the riders whose turn it is choose their line, their speed and their signals.
fn choose(
    time: Res<Time>,
    mut step: Local<u32>,
    bikes: Res<BikesNearby>,
    mut riders: Query<Choosing, Without<Far>>,
    hazards: Hazards,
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
            .filter(|hazard| hazard.ahead.abs() < SEES)
            .collect();
        let others: Vec<_> = bikes
            .0
            .iter()
            .filter(|other| other.entity != entity)
            .map(|other| OtherBike {
                across: rider.across(other.place.x),
                ahead: ahead(other.place.z),
                half_width: other.half_width,
                speed: other.velocity.z * rider.towards,
                faces_me: other.ahead.z * rider.towards < 0.0,
                // The horn and the headlamp have no button yet.
                plea: Plea { horn: false, headlamp: other.signals.light },
                signals: other.signals,
            })
            .filter(|other| other.ahead.abs() < SEES)
            .collect();
        let sight = Sight {
            across: rider.across(place.translation.x),
            speed: velocity.dot(bike::heading(place)),
            hazards: &hazards,
            bikes: &others,
            client: None,
        };
        let seconds = std::mem::take(&mut rider.since_choice);
        rider.choice = rider.rider.choose(&sight, seconds);
    }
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
            .insert_resource(Traffic { seed: 0, from_the_front: 0 });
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
}
