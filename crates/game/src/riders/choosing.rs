//! What each rider sees, chooses and steers.

use avian3d::prelude::*;
use benskin_sim::traffic::{
    Choice, Hazard, HazardKind, Manner, OtherBike, Plea, ROAD_HALF_WIDTH, SEES, SEES_CLIENT, Sight,
    Signals, chooses, steer_towards,
};
use bevy::prelude::*;

use super::{Far, OtherRider, Place, Waving, clients::is_on_the_main_street};
use crate::{
    bike::{self, Asked, Motorbike},
    cars::Car,
    crossing::Crossing,
    fallen_poles::FallenPoles,
    footing::Footing,
    hazard::{GOAT_SIZE, Goat, POTHOLE_SIZE, PUDDLE_SIZE, Pothole, Puddle},
    horn::Horn,
    noise::{Hears, careful_for},
    on_foot::{self, OnFoot},
    rivals::Respected,
};

/// Another bike or a car, as the street sees it.
pub(super) struct Seen {
    pub(super) entity: Entity,
    place: Vec3,
    velocity: Vec3,
    /// The direction it points to.
    ahead: Vec3,
    half_width: f32,
    /// How much further than a bike it reaches along the street.
    longer: f32,
    signals: Signals,
    pub(super) honks: bool,
}

type AnyBike = (Entity, Place, &'static LinearVelocity, Option<&'static OtherRider>);

type Choosing =
    (Entity, &'static mut OtherRider, Place, &'static LinearVelocity, Option<&'static Hears>);

/// A puddle that dried out has no collider, and nobody avoids it.
type OnTheRoad = (Or<(With<Pothole>, With<Puddle>, With<Goat>)>, Without<ColliderDisabled>);

type Hazards<'w, 's> = Query<'w, 's, (Place, Has<Pothole>, Has<Puddle>), OnTheRoad>;

/// The bikes near the player at the start of a step, the player's included.
#[derive(Resource, Default)]
pub(super) struct BikesNearby(pub(super) Vec<Seen>);

/// Riders all see the street of the same moment, whatever their order.
pub(super) fn look_around(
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
pub(super) fn choose(
    (time, bikes, footing, respected): (Res<Time>, Res<BikesNearby>, Footing, Res<Respected>),
    mut step: Local<u32>,
    mut riders: Query<Choosing, Without<Far>>,
    (hazards, poles): (Hazards, Option<Res<FallenPoles>>),
    crossings: Query<&Crossing>,
    walker: Query<Place, With<OnFoot>>,
    clients: Query<(&Waving, Place)>,
) {
    *step = step.wrapping_add(1);
    let ground = footing.now();
    for (entity, mut rider, place, velocity, hears) in &mut riders {
        rider.since_choice += time.delta_secs();
        if let Some(seconds) = careful_for(hears, time.delta_secs()) {
            rider.rider.hears(seconds);
        }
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
            .chain(poles.iter().flat_map(|it| it.on_the_main_street()).map(|z| Hazard {
                kind: HazardKind::Block,
                across: 0.0,
                ahead: ahead(z),
                half_width: ROAD_HALF_WIDTH,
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
            // Nobody finds a seat behind three clients or a mattress.
            client: client.filter(|_| rider.manner().has_a_seat()),
        };
        rider.rider.rides_on(ground.grip(place.translation));
        let cuts_in = respected.cuts_in(rider.rider.temper());
        rider.rider.cut_in(cuts_in);
        let seconds = std::mem::take(&mut rider.since_choice);
        rider.choice = rider.rider.choose(&sight, seconds);
    }
}

/// Where a bike would be whose end is where that of a longer vehicle is.
fn nearest_part(ahead: f32, longer: f32) -> f32 {
    (ahead.abs() - longer).max(0.0).copysign(ahead)
}

/// Holds the handlebars between two choices.
pub(super) fn steer(
    mut riders: Query<(&OtherRider, Place, &LinearVelocity, &mut Asked), Without<Far>>,
) {
    for (rider, place, velocity, mut asked) in &mut riders {
        let ahead = bike::heading(place);
        let Choice { line, speed, brakes, .. } = rider.choice;
        let across = rider.across(place.translation.x);
        let lean = rider.across(ahead.x);
        let steer = steer_towards(line, across, lean, velocity.dot(ahead));
        *asked = Asked { speed, brakes, steer };
    }
}
