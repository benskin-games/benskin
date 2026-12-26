//! The fish that speaks: a former minister who swims in the deep rivers and robs whoever listens to him.
//! The rules are in `benskin_sim::riverside`.
//!
//! No button asks for a choice. Who follows a river often and far sees him. Who stops beside him listens,
//! and who rides on refuses.

use avian3d::prelude::LinearVelocity;
use benskin_sim::{
    riverside::{
        Bond, End, FOLLOWS, Trip, comes_up,
        minister::{Act, Look, Meeting, takes},
    },
    story::Moment,
    wallet::Pays,
};
use bevy::{ecs::system::SystemParam, prelude::*};

use crate::{
    bike::Bike,
    client::{Client, Passenger},
    games::OpenGame,
    ground::Town,
    on_foot::{OnFoot, Player},
    purse::Purse,
    riders::Waving,
    river_level::RiverLevel,
    runaway::Prices,
    seeds::{Behaviour, Seeds, dice_at},
    stir::Stirs,
    travel::{MapStage, OnEachMap},
    weather::DaysBefore,
};

mod anglers;
mod keep;
mod talk;

pub use anglers::Angler;
pub use keep::KeepRiversPlugin;
pub use talk::RiverTalkPlugin;

/// How often the game looks where the player is, in seconds.
const LOOKS_EVERY: f32 = 0.5;
/// His middle is this far above the water, in metres.
pub(crate) const ABOVE: f32 = 0.45;
/// He is out of sight this long after he dived, in seconds.
const GOES_UNDER: f32 = 1.2;
/// How long he flies from the water to the one who caught him, in seconds, and how high, in metres.
const FLIES: f32 = 0.9;
const FLIES_UP: f32 = 2.2;
/// Where he hangs, from the middle of the one who holds him, in metres.
const AT_THE_SIDE: Vec3 = Vec3::new(0.4, -0.05, 0.1);
/// He looks back at his river, in radians.
const LOOKS_BACK: f32 = 2.7;
/// How hard he stirs the water when he comes, goes and is caught, as in [`Stirs`].
const SPLASH: f32 = 0.9;

/// What the rivers remember of the player, and the trip along one of them.
#[derive(Resource, Debug, Default)]
pub struct Rivers {
    bond: Bond,
    trip: Trip,
}

impl Rivers {
    /// The rivers remember this.
    #[must_use]
    pub fn with(bond: Bond) -> Self {
        Self { bond, trip: Trip::default() }
    }

    /// What they remember.
    #[must_use]
    pub fn bond(&self) -> &Bond {
        &self.bond
    }
}

/// The former minister, in the water. He looks at the player.
#[derive(Component, Debug)]
pub struct Minister {
    meeting: Meeting,
    /// Decides how much he takes, from 0 to 1.
    greed: f32,
    state: State,
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum State {
    Swims,
    /// For so many seconds.
    Dives(f32),
    /// From this place to the one who caught him, for so many seconds.
    Flies(Vec3, Entity, f32),
    Hangs,
}

impl Minister {
    /// A new one, who takes a small or a large share for this `greed` from 0 to 1.
    #[must_use]
    pub fn new(greed: f32) -> Self {
        Self { meeting: Meeting::default(), greed, state: State::Swims }
    }

    /// Puts a new one into the water at this place, as `x` and `z`, whose surface has this height.
    pub fn comes(commands: &mut Commands, at: Vec2, surface: f32, greed: f32) -> Entity {
        commands
            .spawn((
                Name::new("Former minister"),
                Self::new(greed),
                Transform::from_xyz(at.x, surface + ABOVE, at.y),
                Visibility::default(),
            ))
            .id()
    }

    /// Whether he is on his way down.
    #[must_use]
    pub fn dives(&self) -> bool {
        matches!(self.state, State::Dives(_))
    }

    /// Whether someone caught him.
    #[must_use]
    pub fn is_caught(&self) -> bool {
        matches!(self.state, State::Flies(..) | State::Hangs)
    }
}

/// Someone says something about the minister, or he does.
#[derive(Message, Debug, Clone, Copy, PartialEq)]
pub struct Speaks {
    /// Who.
    pub who: Entity,
    /// On which occasion.
    pub moment: Moment,
}

/// A meeting with the minister is decided.
#[derive(Message, Debug, Clone, Copy, PartialEq, Eq)]
pub struct Met {
    /// How.
    pub end: End,
    /// What he took, in FCFA.
    pub taken: i64,
}

/// Lets the rivers remember who follows them, and the minister swim in them.
pub struct MinisterPlugin;

impl Plugin for MinisterPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Rivers>()
            .init_resource::<Seeds>()
            .init_resource::<DaysBefore>()
            .add_message::<Speaks>()
            .add_message::<Met>()
            .add_message::<Stirs>()
            .on_each_map(MapStage::Before, || end_the_trip)
            .on_each_map(MapStage::After, || anglers::come)
            .add_systems(OpenGame, send_him_away)
            .add_systems(
                FixedUpdate,
                (follow, meet, moves, send_a_fisherman).chain().after(crate::bike::drive),
            );
    }
}

/// The rivers of the next map have other places.
fn end_the_trip(mut rivers: ResMut<Rivers>) {
    rivers.trip = Trip::default();
}

fn send_him_away(mut commands: Commands, ministers: Query<Entity, With<Minister>>) {
    ministers.iter().for_each(|minister| commands.entity(minister).despawn());
}

/// Someone who fishes, and rides with the player.
#[derive(SystemParam)]
struct Fishermen<'w, 's> {
    seated: Query<'w, 's, (Entity, &'static Passenger), With<Client>>,
}

impl Fishermen<'_, '_> {
    fn on_board(&self) -> Option<Entity> {
        self.seated.iter().find(|(_, who)| **who == Passenger::Fisherman).map(|it| it.0)
    }
}

/// Counts the way along a river. After each new stretch, the minister may show himself.
fn follow(
    mut commands: Commands,
    (time, seeds, days): (Res<Time>, Res<Seeds>, Res<DaysBefore>),
    (town, level): (Option<Res<Town>>, RiverLevel),
    (player, fishermen): (Player, Fishermen),
    ministers: Query<(), With<Minister>>,
    mut rivers: ResMut<Rivers>,
    (mut speaks, mut stirs, mut since): (MessageWriter<Speaks>, MessageWriter<Stirs>, Local<f32>),
) {
    *since += time.delta_secs();
    if *since < LOOKS_EVERY {
        return;
    }
    let seconds = std::mem::take(&mut *since);
    let Some(town) = town else { return };
    let waters = &town.0.waters;
    let at = player.place().translation.xz();
    let beside = waters.beside(at.x, at.y, FOLLOWS);
    let Rivers { mut bond, mut trip } = *rivers;
    let new = trip.follow(beside, seconds, &mut bond);
    // Only a new stretch is worth saving.
    rivers.bypass_change_detection().trip = trip;
    if new == 0 {
        return;
    }
    rivers.bond = bond;
    let mut dice = dice_at(seeds.of(Behaviour::TalkingFish), bond.stretches().into());
    let (roll, greed) = (dice.f32(), dice.f32());
    let has_company = fishermen.on_board().is_some();
    if !ministers.is_empty() || !bond.shows_itself(days.0, has_company, roll) {
        return;
    }
    let Some(place) = beside.and_then(|it| comes_up(waters, it, trip.goes_down())) else { return };
    let place = Vec2::from(place);
    let who = Minister::comes(&mut commands, place, level.surface(place), greed);
    let moment = if bond.wants_revenge() { Moment::FishExcuses } else { Moment::FishCalls };
    speaks.write(Speaks { who, moment });
    stirs.write(Stirs { at: place, strength: SPLASH });
    info!("the former minister shows himself at {place}");
}

/// What happens to the money and to the memory of the rivers.
#[derive(SystemParam)]
struct Books<'w> {
    prices: Res<'w, Prices>,
    purse: ResMut<'w, Purse>,
    rivers: ResMut<'w, Rivers>,
    days: Res<'w, DaysBefore>,
    met: MessageWriter<'w, Met>,
}

impl Books<'_> {
    fn close(&mut self, end: End, greed: f32) {
        let mut taken = 0;
        if end == End::Stole {
            taken = takes(self.purse.wallet().cash, greed, &self.prices.0);
            self.purse.update(|wallet| _ = wallet.spend(taken, Pays::Cash));
        }
        if end != End::Ignored {
            self.rivers.bond = self.rivers.bond.after(end, self.days.0);
        }
        self.met.write(Met { end, taken });
        info!("the former minister: {end:?}, {taken} FCFA");
    }
}

type WhoWalks = (With<OnFoot>, Without<Minister>);
type Walker = (&'static Transform, &'static LinearVelocity);

/// Where the player rides and stops is their answer.
fn meet(
    time: Res<Time>,
    bike: Single<Walker, (With<Bike>, Without<Minister>)>,
    walker: Option<Single<Walker, WhoWalks>>,
    fishermen: Fishermen,
    mut books: Books,
    mut ministers: Query<(Entity, &mut Minister, &Transform)>,
    (mut speaks, mut stirs): (MessageWriter<Speaks>, MessageWriter<Stirs>),
) {
    let (place, velocity) = walker.map_or(*bike, |walker| *walker);
    for (who, mut minister, at) in &mut ministers {
        if minister.state != State::Swims {
            continue;
        }
        let away = |other: &Transform| other.translation.xz().distance(at.translation.xz());
        let fisherman = fishermen.on_board();
        let look = Look {
            // Who fishes sits on the bike, also while the driver walks.
            away: if fisherman.is_some() { away(place).max(away(bike.0)) } else { away(place) },
            speed: velocity.length(),
            has_cash: takes(books.purse.wallet().cash, 0.0, &books.prices.0) > 0,
            with_a_fisherman: fisherman.is_some(),
        };
        let bond = books.rivers.bond;
        let Some(act) = minister.meeting.go(look, time.delta_secs(), &bond) else { continue };
        let mut say = |moment| _ = speaks.write(Speaks { who, moment });
        match act {
            Act::Promises => say(Moment::FishPromises),
            Act::Ends(end) => {
                match end {
                    End::Ignored => {}
                    End::Lied => say(Moment::FishLies),
                    End::Stole => say(Moment::FishInsults),
                    End::Caught => say(Moment::FishPleads),
                }
                if let Some(by) = fisherman.filter(|_| end == End::Caught) {
                    minister.state = State::Flies(at.translation, by, 0.0);
                }
                books.close(end, minister.greed);
            }
            Act::Dives => minister.state = State::Dives(0.0),
        }
        if minister.state != State::Swims {
            stirs.write(Stirs { at: at.translation.xz(), strength: SPLASH });
        }
    }
}

/// He looks at the player, dives, or flies to the one who caught him and stays there.
fn moves(
    mut commands: Commands,
    time: Res<Time>,
    player: Player<Without<Minister>>,
    people: Query<&GlobalTransform, Without<Minister>>,
    mut ministers: Query<(Entity, &mut Minister, &mut Transform)>,
) {
    let seconds = time.delta_secs();
    for (entity, mut minister, mut place) in &mut ministers {
        match &mut minister.state {
            State::Swims => {
                let to = player.place().translation.with_y(place.translation.y);
                if to.distance_squared(place.translation) > 0.01 {
                    place.look_at(to, Vec3::Y);
                }
            }
            State::Dives(since) => {
                *since += seconds;
                if *since > GOES_UNDER {
                    commands.entity(entity).despawn();
                }
            }
            State::Flies(from, by, since) => {
                *since += seconds;
                let share = *since / FLIES;
                let Ok(holder) = people.get(*by) else {
                    commands.entity(entity).despawn();
                    continue;
                };
                if share < 1.0 {
                    let to = holder.transform_point(AT_THE_SIDE);
                    let up = Vec3::Y * FLIES_UP * 4.0 * share * (1.0 - share);
                    place.translation = from.lerp(to, share) + up;
                    place.rotate_y(seconds * 9.0);
                } else {
                    *place = Transform::from_translation(AT_THE_SIDE)
                        .with_rotation(Quat::from_rotation_y(LOOKS_BACK));
                    commands.entity(entity).insert(ChildOf(*by));
                    minister.state = State::Hangs;
                }
            }
            State::Hangs => {}
        }
    }
}

/// After a theft, some of those who wait beside the street are people who fish. They have a score to
/// settle too.
fn send_a_fisherman(
    (rivers, seeds): (Res<Rivers>, Res<Seeds>),
    mut waiting: Query<(&Waving, &mut Passenger), Changed<Passenger>>,
) {
    if !rivers.bond.wants_revenge() {
        return;
    }
    for (waving, mut who) in &mut waiting {
        let roll = dice_at(!seeds.of(Behaviour::TalkingFish), waving.number_of_turn()).f32();
        let is_free = *who != Passenger::Fisherman && !who.is_stranger();
        if is_free && rivers.bond.sends_a_fisherman(roll) {
            *who = Passenger::Fisherman;
        }
    }
}
