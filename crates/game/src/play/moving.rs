//! Someone who moves house, or who brings a large pig home from the market. Their rule is in
//! `benskin_sim::moving`.
//!
//! No button asks for a choice. Each stop ties the ropes, a stop next to a thing that fell picks it
//! up, and a slow bike calms an animal.

use avian3d::prelude::LinearVelocity;
use benskin_sim::{
    bike_kind::BikeKind,
    comfort::Mood,
    fare::Fare,
    moving::{self, Luggage, Piece, Ropes, Struggle},
    tariffs::Tariffs,
};
use bevy::prelude::*;

use crate::{
    bike::{self, Bike, Fitted},
    client::{self, Client, Passenger},
    climbing,
    ground::{Shape, Town},
    riders::Waving,
    rides,
    runaway::Prices,
    second_client,
    seeds::{Behaviour, Seeds, dice_at},
    springs::Swallowed,
    travel::{MapStage, OnEachMap},
    weather::Day,
};

mod load;
mod trip;

#[cfg(test)]
pub(crate) use load::falling;
pub use load::{Fallen, Pile};
pub use trip::Beyond;

/// Someone's things stand this far from them, along their street, in metres.
const NEXT_TO: f32 = 1.15;
/// A bike slower than this has stopped, in metres per second.
const STOPPED: f32 = 0.5;

/// When it holds something, everyone who waits brings that: for tests and pictures.
#[derive(Resource, Debug, Clone, Copy, Default)]
pub struct Everyone(pub Option<Luggage>);

/// What someone who waits wants to take along.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub struct Brings {
    /// The number of their turn.
    turn: u64,
    /// Whether they chose it for a tricycle with a box.
    for_a_box: bool,
    luggage: Option<Luggage>,
}

impl Brings {
    /// Their things. Most people have none.
    #[must_use]
    pub fn luggage(&self) -> Option<Luggage> {
        self.luggage
    }

    /// Whether they have any.
    #[must_use]
    pub fn something(&self) -> bool {
        self.luggage.is_some()
    }
}

/// A client on the bike with their things on the rack.
#[derive(Component, Debug)]
pub struct Moves {
    /// The length of the normal way, in metres.
    metres: f32,
    /// From the bottom to the top.
    on_the_rack: Vec<Piece>,
    /// What fell and is still on the road.
    missing: Vec<Piece>,
    ropes: Ropes,
    struggle: Struggle,
}

impl Moves {
    pub(crate) fn new(luggage: Luggage, metres: f32) -> Self {
        Self {
            metres,
            on_the_rack: luggage.pieces().to_vec(),
            missing: Vec::new(),
            ropes: Ropes::default(),
            struggle: Struggle::default(),
        }
    }

    /// The things that are still on the rack, from the bottom to the top.
    #[must_use]
    pub fn on_the_rack(&self) -> &[Piece] {
        &self.on_the_rack
    }

    /// What fell on the way.
    #[must_use]
    pub fn missing(&self) -> &[Piece] {
        &self.missing
    }

    /// How loose the ropes are, from 0 to 1.
    #[must_use]
    pub fn loose(&self) -> f32 {
        self.ropes.loose()
    }

    /// How far an animal throws itself to one side now, between -1 and 1. Left is positive.
    #[must_use]
    pub fn swing(&self) -> f32 {
        if self.has_an_animal() { self.struggle.swing() } else { 0.0 }
    }

    /// How far it turns the handlebar of this kind of bike. In a box, it only throws itself against the walls.
    pub(crate) fn pull(&self, kind: BikeKind) -> f32 {
        if self.has_an_animal() && !kind.has_a_box() { self.struggle.pull() } else { 0.0 }
    }

    fn has_an_animal(&self) -> bool {
        self.on_the_rack.iter().any(|piece| piece.is_alive())
    }

    /// What the client pays at the end, and what the fuel costs, in FCFA.
    pub(crate) fn payment(&self, mood: Mood, agreed: Fare, tariffs: &Tariffs) -> (i64, i64) {
        let paid = moving::paid(mood.payment(agreed), &self.missing, &tariffs.moving);
        (paid, moving::fuel(self.metres, &tariffs.costs))
    }

    /// The thing on top falls.
    fn drop_one(&mut self) -> Option<Piece> {
        let piece = self.on_the_rack.pop()?;
        self.missing.push(piece);
        Some(piece)
    }

    /// The driver puts it back on the rack: on top, for he does not unpack the rest at the roadside.
    fn put_back(&mut self, piece: Piece) {
        if let Some(at) = self.missing.iter().position(|&it| it == piece) {
            self.missing.remove(at);
            self.on_the_rack.push(piece);
        }
    }
}

/// What happens to the things of a client.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Event {
    /// The load leans: the last warning.
    Leans,
    /// An animal starts to struggle.
    Struggles,
    /// Something fell.
    Falls(Piece),
    /// It is on the rack again.
    PickedUp(Piece),
    /// The ropes are tight again.
    Tied,
}

/// Something happened to the things of this client.
#[derive(Message, Debug, Clone, Copy, PartialEq, Eq)]
pub struct Happened {
    /// Who sits on the bike.
    pub client: Entity,
    /// What.
    pub event: Event,
}

/// Lets people move house.
pub struct MovingPlugin;

impl Plugin for MovingPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Everyone>()
            .init_resource::<Seeds>()
            .add_message::<Happened>()
            .on_each_map(MapStage::After, || trip::ride_on)
            .add_observer(load::leave_beside)
            .add_observer(load::set_down)
            .add_systems(
                FixedUpdate,
                (
                    bring.after(bike::drive).before(rides::get_on).before(second_client::ask),
                    (ride_along, look_after)
                        .chain()
                        .after(client::feel_the_road)
                        .before(client::get_off),
                    (load::tumble, load::forget).chain().after(look_after),
                    load::widen.after(rides::get_on),
                    load::tie_on.after(climbing::climb),
                ),
            );
    }
}

type WhoWaits = (Entity, &'static Waving, &'static Passenger, &'static Transform);

/// Everyone who starts to wait may have their things beside them. A stranger never does: their one
/// clue is in what they say.
fn bring(
    mut commands: Commands,
    (town, seeds, everyone): (Res<Town>, Res<Seeds>, Res<Everyone>),
    waiting: Query<(WhoWaits, Option<&Brings>)>,
    piles: Query<(Entity, &ChildOf), With<Pile>>,
    bikes: Query<&Fitted, With<Bike>>,
) {
    let for_a_box = bike::kind_of(bikes.single().ok()).has_a_box();
    for ((entity, waving, who, place), brings) in &waiting {
        let turn = waving.number_of_turn();
        let is_theirs = |it: &Brings| it.turn == turn && it.for_a_box == for_a_box;
        if !waving.waits() || brings.is_some_and(is_theirs) {
            continue;
        }
        let at = (place.translation.x, place.translation.z);
        let roll = dice_at(seeds.of(Behaviour::Luggage), turn).f32();
        let choose = if for_a_box { Luggage::for_a_box } else { Luggage::of };
        let usual = choose(roll, moving::is_beside_a_market(&town.0, at));
        let luggage = everyone.0.or(usual).filter(|_| !who.is_stranger() && !who.is_urgent());
        for (pile, _) in piles.iter().filter(|(_, of)| of.parent() == entity) {
            commands.entity(pile).despawn();
        }
        let mut person = commands.entity(entity);
        person.insert(Brings { turn, for_a_box, luggage });
        if let Some(luggage) = luggage {
            let ahead = along_the_street(&town, at);
            let beside =
                Vec3::new(ahead.x, 0.0, ahead.y) * NEXT_TO - Vec3::Y * client::SIZE.y / 2.0;
            let turned = bike::looking(ahead);
            person.with_child((
                Pile(luggage.pieces().to_vec()),
                Transform::from_translation(beside).with_rotation(turned),
                Visibility::default(),
            ));
        }
    }
}

/// The direction of the street nearest to this place.
fn along_the_street(town: &Town, (x, z): (f32, f32)) -> Vec2 {
    let away = |street: &&benskin_sim::map::Street| {
        let place = street.locate(x, z);
        place.across.abs() + place.beyond
    };
    let nearest = town.0.streets.iter().min_by(|one, other| away(one).total_cmp(&away(other)));
    nearest.map_or(Vec2::Y, |street| street.ahead().into())
}

type OfABike =
    (&'static Transform, &'static LinearVelocity, &'static Swallowed, Option<&'static Fitted>);

/// The road shakes the load, and an animal pulls at the ropes.
fn ride_along(
    mut commands: Commands,
    (time, town, shape): (Res<Time>, Res<Town>, Res<Shape>),
    bike: Single<OfABike, With<Bike>>,
    mut movers: Query<(Entity, &mut Moves), With<Client>>,
    mut last: Local<Vec3>,
    mut happened: MessageWriter<Happened>,
) {
    let (place, &LinearVelocity(velocity), swallowed, fitted) = *bike;
    let wheels = swallowed.of_the_wheels(&LinearVelocity(velocity));
    let before = std::mem::replace(&mut *last, wheels);
    // The next map turns the bike, and nobody feels that.
    let jolt = if town.is_changed() { 0.0 } else { wheels.distance(before) };
    let kind = bike::kind_of(fitted);
    for (client, mut moves) in &mut movers {
        let moves = &mut *moves;
        if moves.on_the_rack.is_empty() {
            continue;
        }
        let (leaned, struggled) = (moves.ropes.lean(), moves.struggle.is_on());
        let mut tell = |event| _ = happened.write(Happened { client, event });
        let mut falls = moves.ropes.jolt(jolt * kind.shakes_loads());
        if moves.has_an_animal() {
            let speed = velocity.length();
            // No rope holds it in a box, and it does not climb out.
            let mut free = Ropes::default();
            let ropes = if kind.has_a_box() { &mut free } else { &mut moves.ropes };
            falls |= moves.struggle.pass(time.delta_secs(), speed, ropes);
            if moves.struggle.is_on() && !struggled {
                tell(Event::Struggles);
            }
        }
        if falls && let Some(piece) = moves.drop_one() {
            let place = *place * Transform::from_xyz(0.0, 0.0, load::further_back(kind));
            commands.spawn(load::falling(piece, client, &place, velocity, &shape));
            tell(Event::Falls(piece));
        } else if moves.ropes.lean() && !leaned {
            tell(Event::Leans);
        }
    }
}

/// A driver who stops picks up what lies there, and then ties the ropes.
fn look_after(
    mut commands: Commands,
    (time, prices): (Res<Time>, Res<Prices>),
    bike: Single<OfABike, With<Bike>>,
    mut movers: Query<(Entity, &mut Moves), With<Client>>,
    fallen: Query<(Entity, &Fallen, &Transform), Without<Bike>>,
    (mut day, mut stood): (ResMut<Day>, Local<f32>),
    mut happened: MessageWriter<Happened>,
) {
    let before = std::mem::take(&mut *stood);
    let (place, velocity, _, fitted) = *bike;
    let reach = moving::REACH + bike::kind_of(fitted).longer();
    if velocity.length() > STOPPED {
        return;
    }
    for (client, mut moves) in &mut movers {
        let near = |at: &Transform| at.translation.xz().distance(place.translation.xz()) < reach;
        let lies = fallen.iter().find(|(_, thing, at)| thing.of == client && near(at));
        if let Some((entity, thing, _)) = lies {
            *stood = before + time.delta_secs();
            if *stood >= load::PICKS_UP {
                *stood = 0.0;
                commands.entity(entity).despawn();
                moves.put_back(thing.piece);
                day.lose(prices.0.time.fetch);
                happened.write(Happened { client, event: Event::PickedUp(thing.piece) });
            }
        } else if moves.loose() > 0.0
            && !moves.on_the_rack.is_empty()
            && moves.ropes.tie(time.delta_secs())
        {
            day.lose(prices.0.time.tie);
            happened.write(Happened { client, event: Event::Tied });
        }
    }
}
