//! People come out of the houses to see a crash or to help against a thief, and go home again. Who
//! comes and how long they stay is in `benskin_sim::onlookers`.

use benskin_sim::{
    crash::Obstacle,
    noise::{Hearer, Reaction, Source},
    onlookers::{Crowd, Does, Onlooker, come_for, comes_for_help},
    slip,
};
use bevy::prelude::*;

use crate::{
    bike::Bike,
    bystanders::{Astray, Bystander},
    floor::Floor,
    footing::Footing,
    headlamp::is_dark,
    noise::{self, Clash, Hears, Noise},
    seeds::{Behaviour, Seeds},
    stir::Wades,
    travel::{MapStage, OnEachMap},
    way_home::{self, WaysHome},
    weather::Day,
    witnesses::{Gather, Witnesses},
};

/// How fast they walk, in metres per second.
const WALKS: f32 = 1.4;
/// Nobody comes for what happens further from the player, in metres.
const MATTERS: f32 = 60.0;
/// There is nothing more to see once the player is this far away, in metres.
const RODE_OFF: f32 = 9.0;
/// What happened this near to the bike happened to the player, in metres.
const NEAR_THE_BIKE: f32 = 3.5;

/// How many times more people come to a player who knocked someone over, also at night.
const CROWD: usize = 2;

/// How many of them come through one door.
const FAMILY: usize = 3;

/// How many people may come out at once to look.
#[derive(Resource, Debug, Clone, Copy, PartialEq, Eq)]
pub struct MostOnlookers(pub usize);

impl Default for MostOnlookers {
    fn default() -> Self {
        Self(3)
    }
}

/// Who comes out next, and the number of the last one.
#[derive(Resource, Debug, Default)]
struct ComingOut {
    now: Option<Coming>,
    number: u8,
}

/// Someone who came out to see what happened.
#[derive(Component, Debug, Clone)]
#[require(Wades = Wades::PERSON)]
pub struct Watches {
    rule: Onlooker,
    /// What they look at.
    at: Vec2,
    /// It happened to the player.
    is_the_players: bool,
    /// Another one is someone else.
    number: u8,
}

impl Watches {
    /// What they do now.
    #[must_use]
    pub fn does(&self) -> Does {
        self.rule.does()
    }

    /// Whether they come right up to help.
    #[must_use]
    pub fn helps(&self) -> bool {
        self.rule.helps()
    }

    /// What they look at, as `x` and `z`.
    #[must_use]
    pub fn at(&self) -> Vec2 {
        self.at
    }

    pub(crate) fn number(&self) -> u8 {
        self.number
    }
}

/// Lets people come out to see.
pub struct OnlookersPlugin;

impl Plugin for OnlookersPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<MostOnlookers>()
            .init_resource::<ComingOut>()
            .init_resource::<Seeds>()
            .add_message::<Noise>()
            .add_message::<Clash>()
            .add_message::<Gather>()
            .init_resource::<Witnesses>()
            .on_each_map(MapStage::Before, || stay_at_home)
            .add_systems(
                FixedUpdate,
                (hear, come_out, watch).chain().after(noise::listen).after(way_home::go_home),
            );
    }
}

/// People who are about to come out.
#[derive(Debug)]
struct Coming {
    crowd: Crowd,
    at: Vec2,
    is_the_players: bool,
}

/// The houses of the last map are gone, and so is the way out of them.
fn stay_at_home(mut coming: ResMut<ComingOut>) {
    coming.now = None;
}

/// The hardest thing of this step brings people, unless enough of them are there.
fn hear(
    (ways, most, seeds): (Res<WaysHome>, Res<MostOnlookers>, Res<Seeds>),
    day: Option<Res<Day>>,
    bike: Single<&Transform, With<Bike>>,
    there: Query<(), With<Watches>>,
    (mut clashes, mut noises, mut gather): (
        MessageReader<Clash>,
        MessageReader<Noise>,
        MessageReader<Gather>,
    ),
    mut coming: ResMut<ComingOut>,
) {
    let crowd = CROWD * most.0;
    // At night most people sleep.
    let sleeps = day.is_some_and(|day| is_dark(&day));
    let most = if sleeps { most.0.div_ceil(2) } else { most.0 };
    // Whoever saw the player knock someone over comes to where the bike stops.
    let is_a_hit = |it: &&Clash| {
        it.other == Obstacle::Person && it.at.distance(bike.translation) < NEAR_THE_BIKE
    };
    let gather = gather.read().map(|gather| (crowd, gather.0));
    let crashes = clashes
        .read()
        .filter(|it| !is_a_hit(it))
        .map(|clash| (come_for(clash.crash().blow(), most), clash.at));
    let calls = noises.read().filter(|noise| noise.source == Source::Robbery);
    let calls = calls.map(|noise| (comes_for_help(most), noise.at));
    let near = |at: Vec3| at.distance(bike.translation) < MATTERS;
    let loudest = crashes
        .chain(calls)
        .chain(gather)
        .filter(|it| near(it.1))
        .max_by_key(|&(wanted, _)| wanted);
    let Some((wanted, at)) = loudest else { return };
    let new = wanted.saturating_sub(there.iter().count());
    if new == 0 || coming.now.is_some() {
        return;
    }
    coming.number = coming.number.wrapping_add(1);
    let seed = seeds.with(Behaviour::Onlookers, coming.number.into());
    let crowd = Crowd::new(ways.ways(), at.xz().into(), new, there.is_empty(), seed);
    let crowd = if wanted > most { crowd.around(FAMILY) } else { crowd };
    let is_the_players = at.distance(bike.translation) < NEAR_THE_BIKE;
    coming.now = Some(Coming { crowd, at: at.xz(), is_the_players });
}

/// One of them comes in each step, because it takes time to find a way.
fn come_out(
    mut commands: Commands,
    (ways, floor, seeds): (Res<WaysHome>, Floor, Res<Seeds>),
    mut coming: ResMut<ComingOut>,
) {
    let Some(Coming { crowd, at, is_the_players }) = &mut coming.now else { return };
    let (at, is_the_players) = (*at, *is_the_players);
    let Some(rule) = crowd.next(ways.ways()) else {
        coming.now = None;
        return;
    };
    coming.number = coming.number.wrapping_add(1);
    // Each game starts with someone else.
    let first = seeds.with(Behaviour::Onlookers, 0) as u8;
    let number = coming.number.wrapping_add(first);
    let place = floor.body(rule.place());
    commands.spawn((
        Name::new("Onlooker"),
        Watches { rule, at, is_the_players, number },
        Hears::new(Hearer::Person, number.into()),
        Bystander { has_own_way: true },
        place,
        Visibility::Hidden,
    ));
}

type Watcher =
    (Entity, &'static mut Watches, &'static mut Transform, &'static mut Visibility, &'static Hears);

/// Whoever a bike knocked over goes on once they are back.
pub(crate) fn watch(
    mut commands: Commands,
    (time, floor, footing): (Res<Time>, Floor, Footing),
    bike: Single<&Transform, (With<Bike>, Without<Watches>)>,
    witnesses: Res<Witnesses>,
    mut waited: Local<bool>,
    mut people: Query<Watcher, Without<Astray>>,
) {
    let waits = witnesses.0.wait_for_money();
    let is_settled = std::mem::replace(&mut *waited, waits) && !waits;
    let ground = footing.now();
    let seconds = time.delta_secs();
    for (entity, mut watches, mut place, mut look, hears) in &mut people {
        let rode_off = bike.translation.xz().distance(watches.at) > RODE_OFF;
        if watches.is_the_players && (rode_off || is_settled) {
            watches.rule.loses_interest();
        } else if watches.is_the_players && waits {
            watches.rule.stays_on();
        }
        let afraid = hears.0.begins(seconds).is_some_and(|it| it.reaction == Reaction::Flees);
        if afraid {
            watches.rule.flees();
        }
        // They hurry to a crash, whatever they hear there, and only fear makes them run home.
        let runs = if watches.does() == Does::Leaves { hears.0.pace().max(1.0) } else { 1.0 };
        let careful = slip::on_foot(ground.grip(place.translation));
        watches.rule.step(WALKS * runs * careful, seconds);
        *place = floor.body(watches.rule.place());
        if !matches!(watches.does(), Does::Waits(_)) {
            look.set_if_neq(Visibility::Inherited);
        }
        if watches.does() == Does::IsHome {
            commands.entity(entity).despawn();
        }
    }
}
