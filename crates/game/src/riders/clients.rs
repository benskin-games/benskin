//! The clients whom the other riders take.

use benskin_sim::{destination::is_urgent, traffic::waiting_place, waiting::WaitingPlaces};
use bevy::prelude::*;

use super::{
    END, Far, OtherRider, Place, RidersRoad, Traffic,
    pillion::{RidesWith, StoodAt},
};
use crate::{
    bystanders::Astray,
    client::{self, Passenger},
    floored::Floored,
    ground::{Shape, Town},
    in_view::InView,
    on_foot::Player,
    rides::Places,
    rivals::Taken,
    seeds::{Behaviour, Seeds, dice_at},
    travel::{OfAMap, ThisMap},
};

/// A client who waits further than this from the player gives up, in metres.
const TOO_FAR_TO_WAIT: f32 = END + 60.0;
/// The same for one who waits beside a lane, or while the player rides through the lanes.
const TOO_FAR_IN_THE_LANES: f32 = 180.0;
/// How far a rider can stop from the client they take, along the street, in metres.
pub(super) const NEXT_TO: f32 = 8.0;
/// Whoever rides away with someone is gone once they are this far from the player, in metres.
const RODE_AWAY: f32 = 150.0;
/// How long a place stays empty after a client left, in seconds.
const NOBODY_WAITS: f32 = 20.0;
/// Nobody appears closer to the player than this, in metres.
const NOBODY_APPEARS: f32 = 60.0;

/// Someone who waits beside the street and waves at every moto-taxi.
#[derive(Component)]
pub struct Waving {
    pub(super) number: u32,
    /// How many people waited here before.
    pub(super) turn: u32,
    /// How long ago the last one left, in seconds. `None` when someone waits.
    pub(super) away: Option<f32>,
}

impl Waving {
    /// Whether someone is there.
    #[must_use]
    pub fn waits(&self) -> bool {
        self.away.is_none()
    }

    /// Tells this person apart from everyone else who waits, waited or will wait.
    pub(crate) fn number_of_turn(&self) -> u64 {
        u64::from(self.number) << 32 | u64::from(self.turn)
    }

    /// Comes to a bike that stopped. `climbing` hides them once they sit.
    pub(crate) fn comes(&mut self) {
        self.away = Some(0.0);
    }

    /// The turn of this person among all those who wait on the street.
    fn turn_of_all(&self, traffic: &Traffic) -> u32 {
        self.turn * u32::from(traffic.clients) + self.number
    }

    pub(super) fn who(&self, traffic: &Traffic, seed: u64) -> Passenger {
        Passenger::at_turn(seed, self.turn_of_all(traffic))
    }

    pub(super) fn place(
        &self,
        traffic: &Traffic,
        seed: u64,
        shape: &Shape,
        (far, near): (f32, f32),
    ) -> Transform {
        let (x, along) = waiting_place(seed, self.turn_of_all(traffic), near - far);
        Self::stands(shape, (x, along + far))
    }

    fn stands(shape: &Shape, (x, z): (f32, f32)) -> Transform {
        Transform::from_xyz(x, shape.0.height(x, z) + client::SIZE.y / 2.0, z)
    }
}

impl OtherRider {
    /// Whether this rider has stopped and bargains with a client.
    #[must_use]
    pub fn bargains(&self) -> bool {
        self.rider.bargains()
    }
}

type NearRider = (Without<Far>, Without<Waving>);

type WhoWaits = (Entity, &'static mut Waving, &'static Transform);

type WhoIsNext = (
    (Entity, &'static mut Waving, &'static mut Transform, &'static mut Visibility),
    &'static mut Passenger,
    Has<RidesWith>,
);

/// The other riders only see the clients of the main street, and not the ones of the lanes.
pub(super) fn is_on_the_main_street(client: &Transform) -> bool {
    client.translation.x.abs() < NEXT_TO
}

/// The nearest client gets on the bike that stopped, and rides away with it.
pub(super) fn board(
    mut commands: Commands,
    mut riders: Query<(Entity, &mut OtherRider, Place), NearRider>,
    mut clients: Query<WhoWaits>,
    mut taken: MessageWriter<Taken>,
) {
    for (by, mut rider, bike) in &mut riders {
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
            .filter(|(_, client, place)| client.waits() && is_on_the_main_street(place))
            .filter(|(.., place)| distance(place) < NEXT_TO)
            .min_by(|one, other| distance(one.2).total_cmp(&distance(other.2)));
        if let Some((entity, mut client, place)) = nearest {
            taken.write(Taken { at: place.translation, by });
            client.comes();
            let rides = RidesWith { bike: by, from: place.translation };
            commands.entity(entity).insert(rides).remove::<StoodAt>();
        }
    }
}

/// Where people wait beside the lanes.
#[derive(Resource)]
pub(super) struct Lanes(WaitingPlaces);

impl OfAMap for Lanes {
    fn of(town: &Town, _: &Shape) -> Self {
        Self(WaitingPlaces::of(&town.0))
    }
}

pub(super) fn find_the_lanes(mut commands: Commands, map: ThisMap) {
    commands.insert_resource(map.part::<Lanes>());
}

/// Some time after a client left, someone else waits somewhere else: near the player when they
/// ride through the lanes. The player never sees them appear.
pub(super) fn wait_somewhere_else(
    mut commands: Commands,
    (time, view): (Res<Time>, Option<Res<InView>>),
    (traffic, seeds): (Res<Traffic>, Res<Seeds>),
    (shape, road): (Res<Shape>, Res<RidersRoad>),
    (lanes, places): (Res<Lanes>, Option<Res<Places>>),
    player: Player<Without<Waving>>,
    mut clients: Query<WhoIsNext>,
) {
    let seed = seeds.with(Behaviour::Clients, traffic.seed);
    let player = player.place();
    let follow = *road != RidersRoad::STREET;
    let road = road.now(player.translation.z);
    let driver = (player.translation.x, player.translation.z);
    for ((entity, mut client, mut place, mut visibility), mut who, rides) in &mut clients {
        // The player left them behind, on a long road or in the lanes.
        let away = (place.translation - player.translation).xz();
        let alone = if lanes.0.is_beside_a_lane(driver) || !is_on_the_main_street(&place) {
            away.length() > TOO_FAR_IN_THE_LANES
        } else {
            away.y.abs() > TOO_FAR_TO_WAIT && follow
        };
        if client.waits() && alone {
            client.away = Some(NOBODY_WAITS);
            visibility.set_if_neq(Visibility::Hidden);
        }
        let Some(away) = client.away else { continue };
        let away = away + time.delta_secs();
        client.away = Some(away);
        if rides {
            let at = place.translation;
            let is_seen = view.as_ref().is_some_and(|it| it.sees(at.xz()));
            if is_seen && at.distance(player.translation) < RODE_AWAY {
                continue;
            }
            commands.entity(entity).remove::<RidesWith>();
            visibility.set_if_neq(Visibility::Hidden);
        }
        let next = Waving { number: client.number, turn: client.turn + 1, away: None };
        let beside_a_lane = lanes.0.near(driver, seed, next.turn_of_all(&traffic));
        let there = beside_a_lane.map_or_else(
            || next.place(&traffic, seed, &shape, road),
            |at| Waving::stands(&shape, at),
        );
        let seen = there.translation.distance(player.translation) < NOBODY_APPEARS;
        if away > NOBODY_WAITS && !seen {
            *who = next.who(&traffic, seed);
            let roll = dice_at(seeds.of(Behaviour::Urgent), next.number_of_turn()).f32();
            let at = (there.translation.x, there.translation.z);
            if is_urgent(roll) && places.as_ref().is_some_and(|it| it.0.emergency(at).is_some()) {
                *who = Passenger::ExpectantMother;
            }
            *client = next;
            *place = there;
            // Whoever lay on the ground is someone else now.
            commands.entity(entity).remove::<(Astray, Floored)>();
            visibility.set_if_neq(Visibility::Inherited);
        }
    }
}
