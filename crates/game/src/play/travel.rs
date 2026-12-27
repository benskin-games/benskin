//! The way from one map to the next: through a gate at the end of a road.
//!
//! The game goes on in one world. What belongs to a map leaves it, and the systems that build a map
//! run again for the next one. So whoever builds something from [`Town`] adds the system with
//! [`OnEachMap::on_each_map`], and not only at the start of the game.
//!
//! Every thing with a place in the world belongs to its map, unless it has [`Stays`].

use avian3d::prelude::*;
use benskin_sim::{
    map::{Days, Map},
    region::{Gate, Region},
};
use bevy::{
    ecs::{
        schedule::{InternedScheduleLabel, ScheduleLabel},
        system::ScheduleSystem,
    },
    prelude::*,
};

use crate::{
    bike::{self, Bike},
    bike_motion::OnStand,
    client::Client,
    games::OpenGame,
    ground::{Shape, Town},
    knock::Knocked,
    moving::Beyond,
    on_foot::OnFoot,
    police::Check,
    runaway::Runner,
    seeds::ReadSeeds,
    theft::StolenBike,
    work::Work,
};

/// How long the picture takes to go dark before a gate, and to come back after it, in seconds.
const FADES: f32 = 0.7;
/// The work on the next map starts this far from the gate, in metres: 13 seconds of
/// the fastest ride. A computer needs 3 of them for a town, and a slow phone about 12.
const PREPARED: f32 = 600.0;

/// When a system builds its part of a map. The parts of one follow each other, in the order of the
/// schedules that start the game.
#[derive(ScheduleLabel, Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum MapStage {
    /// With `PreStartup`.
    Before,
    /// With `Startup`.
    Now,
    /// With `PostStartup`.
    After,
}

impl MapStage {
    const ALL: [Self; 3] = [Self::Before, Self::Now, Self::After];

    fn at_the_start(self) -> InternedScheduleLabel {
        match self {
            Self::Before => PreStartup.intern(),
            Self::Now => Startup.intern(),
            Self::After => PostStartup.intern(),
        }
    }
}

/// Adds the systems that build a map.
pub trait OnEachMap {
    /// Runs these systems at the start of the game, and again on each map that the player comes to.
    /// It asks for them twice, because a system belongs to one schedule.
    fn on_each_map<C, M>(&mut self, when: MapStage, systems: impl Fn() -> C) -> &mut Self
    where
        C: IntoScheduleConfigs<ScheduleSystem, M>;
}

impl OnEachMap for App {
    fn on_each_map<C, M>(&mut self, when: MapStage, systems: impl Fn() -> C) -> &mut Self
    where
        C: IntoScheduleConfigs<ScheduleSystem, M>,
    {
        self.add_systems(when.at_the_start(), systems()).add_systems(when, systems())
    }
}

/// Comes along to the next map, with all its children.
#[derive(Component, Debug, Clone, Copy, Default)]
pub struct Stays;

/// Where the player is on the way to another map.
#[derive(Resource, Debug, Clone, Copy, Default, PartialEq)]
pub enum Journey {
    /// On a map.
    #[default]
    Rides,
    /// Over a gate whose other side is ready: the next frame is on the next map.
    RidesOver(Region),
    /// Through a gate into a map that nobody saw before, for this many seconds.
    Leaves(Gate, f32),
    /// The bike sleeps, for this many seconds, until [the town of the next morning](nights) is there.
    Sleeps(f32),
    /// On the next map, for this many seconds.
    ComesIn(f32),
}

impl Journey {
    /// How dark the picture is, from 0 to 1.
    #[must_use]
    pub fn darkness(&self) -> f32 {
        match self {
            Self::Rides | Self::RidesOver(_) => 0.0,
            Self::Leaves(_, since) | Self::Sleeps(since) => (since / FADES).min(1.0),
            Self::ComesIn(since) => (1.0 - since / FADES).max(0.0),
        }
    }
}

/// The player rode through a gate, and is on this map now. A game that opens on a map sends none.
#[derive(Message, Debug, Clone, Copy, PartialEq, Eq)]
pub struct CameTo(pub Region);

/// A map with all the parts that another thread makes.
type Prepared = (Land, Ready);

/// A map on one day of the game, while another thread makes it.
#[derive(Default)]
struct Making(Option<(Region, Days, Work<Prepared>)>);

/// The map behind the gate that the player comes near to. The town of the next morning has
/// [a place of its own](nights), so that a night near a gate ends too.
#[derive(Resource, Default, Deref, DerefMut)]
struct Next(Making);

/// Lets the player ride to other maps.
pub struct TravelPlugin;

impl Plugin for TravelPlugin {
    fn build(&self, app: &mut App) {
        for schedule in MapStage::ALL {
            app.init_schedule(schedule);
        }
        app.init_resource::<Journey>()
            .init_resource::<Next>()
            .init_resource::<Kinds>()
            // Who is on the street of a game depends on its seed and on its map.
            .configure_sets(OpenGame, (ReadSeeds, GoThere).chain())
            .init_schedule(RidesOver)
            .add_message::<CameTo>()
            .init_resource::<SkyTurn>()
            .add_systems(Update, over::turn_the_sky)
            .add_systems(PreUpdate, (change_the_map.run_if(is_dark), ride_over).chain())
            .add_systems(FixedUpdate, (prepare, leave, pass_time).chain().before(bike::drive))
            .add_plugins((nights::plugin, villages::plugin));
    }
}

/// Everything that keeps the player on the map.
type Watching<'w, 's> = (
    Query<'w, 's, Option<&'static Beyond>, With<Client>>,
    Query<'w, 's, &'static Runner>,
    Query<'w, 's, &'static StolenBike>,
    Query<'w, 's, &'static Check>,
);

type Ridden = (With<Bike>, Without<OnStand>, Without<Knocked>);

/// Starts to make the map behind the gate that the player comes near to.
fn prepare(
    town: Res<Town>,
    today: Today,
    (kinds, mut next): (Res<Kinds>, ResMut<Next>),
    bike: Single<&Transform, With<Bike>>,
) {
    let at = bike.translation.xz();
    let near = town.0.gates.iter().find(|gate| at.distance(gate.at.into()) < PREPARED);
    let Some(to) = near.map(|gate| gate.to) else { return };
    next.make(to, today.days(), &kinds);
}

/// A gate takes a driver who is alone on the bike, or whose client goes to a town behind it: any other
/// one goes to a place on this map. Nobody gets away from a chase or from the police through it.
fn leave(
    town: Res<Town>,
    mut journey: ResMut<Journey>,
    bike: Option<Single<&Transform, Ridden>>,
    (next, today): (Res<Next>, Today),
    (clients, runners, stolen, checks): Watching,
) {
    let Some(bike) = bike.filter(|_| *journey == Journey::Rides) else { return };
    let (x, z) = (bike.translation.x, bike.translation.z);
    let over = town.0.is_over(x, z);
    let shows_nothing = town.0.shown().joins().next().is_none();
    let gate = match over {
        Some((join, far)) if far > over::BEHIND => join.gate(),
        _ if shows_nothing => match town.0.leaves(x, z) {
            Some(gate) => *gate,
            None => return,
        },
        _ => return,
    };
    let goes_there =
        |beyond: Option<&Beyond>| beyond.is_some_and(|it| gate.to.leads(town.0.region, it.0));
    let is_free = clients.iter().all(goes_there)
        && runners.iter().all(|runner| runner.end().is_some())
        && !stolen.iter().any(StolenBike::is_chased)
        && !checks.iter().any(Check::waits_for_an_answer);
    if !is_free {
        return;
    }
    if !shows_nothing && next.has(gate.to, today.days()) {
        *journey = Journey::RidesOver(gate.to);
    } else if over.is_none_or(|(_, far)| far > over::AT_LAST) {
        *journey = Journey::Leaves(gate, 0.0);
    }
}

fn pass_time(time: Res<Time>, mut journey: ResMut<Journey>) {
    match &mut *journey.bypass_change_detection() {
        Journey::Rides | Journey::RidesOver(_) => return,
        Journey::Leaves(_, since) | Journey::Sleeps(since) => *since += time.delta_secs(),
        Journey::ComesIn(since) if *since < FADES => *since += time.delta_secs(),
        done @ Journey::ComesIn(_) => *done = Journey::Rides,
    }
    journey.set_changed();
}

/// Whether the map behind this gate is ready, for the measurements.
#[cfg(feature = "bench")]
pub(crate) fn is_ready(world: &World, gate: &Gate) -> bool {
    world.resource::<Next>().has(gate.to, nights::today(world))
}

fn is_dark(journey: Res<Journey>) -> bool {
    matches!(*journey, Journey::Leaves(_, since) if since >= FADES)
}

type OfTheMap = (With<Transform>, Without<ChildOf>, Without<Stays>);

fn change_the_map(world: &mut World) {
    let Journey::Leaves(gate, _) = *world.resource::<Journey>() else { return };
    let from = world.resource::<Town>().0.region;
    // Whoever rode on behind the gate stays where they are, and does not go back to it.
    let mut bikes = world.query_filtered::<&Transform, With<Bike>>();
    let town = &world.resource::<Town>().0;
    let is_over =
        bikes.iter(world).any(|it| town.is_over(it.translation.x, it.translation.z).is_some());
    let days = nights::today(world);
    let land = world.resource_mut::<Next>().finish(gate.to, days);
    go_to(world, land, if is_over { Arrives::Over(from) } else { Arrives::From(from) });
    world.insert_resource(Journey::ComesIn(0.0));
}

/// The next map takes over around a rider who sees both.
fn ride_over(world: &mut World) {
    let Journey::RidesOver(to) = *world.resource::<Journey>() else { return };
    let days = nights::today(world);
    let from = world.resource::<Town>().0.region;
    let land = world.resource_mut::<Next>().finish(to, days);
    go_to(world, land, Arrives::Over(from));
    world.insert_resource(Journey::Rides);
}

/// In [`OpenGame`](crate::games::OpenGame), what takes the player to the map of the game that opens.
/// Whatever reads a text about the map comes after it.
#[derive(SystemSet, Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) struct GoThere;

/// Puts the player on this map as it is today, if they are on another one.
pub(crate) fn open_on(world: &mut World, region: Region) {
    let (days, town) = (nights::today(world), &world.resource::<Town>().0);
    if (town.region, town.days) != (region, days) {
        go_to(world, (land_after(region, days), Ready::default()), Arrives::Anywhere);
        world.insert_resource(Journey::Rides);
    }
}

/// Where the player is on a map that comes in place of another one.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Arrives {
    /// At the gate that leads back to this one.
    From(Region),
    /// At the same place of the country, from this map.
    Over(Region),
    /// In the [`first_place`] of the map.
    Anywhere,
    /// Where they were: it is the same place on the next day.
    There,
}

/// Puts the player on this map. A client who wanted to go to a place on the old map stays there.
fn go_to(world: &mut World, ((map, relief), ready): Prepared, arrives: Arrives) {
    type Left = (Entity, Has<OnFoot>, Has<Client>, Has<Beyond>);
    let mut left = world.query_filtered::<Left, Or<(OfTheMap, With<Client>)>>();
    let goes_on = |&(_, walks, sits, beyond): &(Entity, bool, bool, bool)| match arrives {
        Arrives::From(_) | Arrives::Over(_) => sits && beyond,
        Arrives::Anywhere => false,
        // A driver who slept beside the bike is still there in the morning.
        Arrives::There => walks,
    };
    let left: Vec<_> = left.iter(world).filter(|it| !goes_on(it)).collect();
    if let Arrives::Over(from) = arrives {
        world.insert_resource(Over::between(from, map.region));
        over::move_all(world);
    }
    world.insert_resource(Town(map));
    world.insert_resource(Shape(relief));
    world.insert_resource(ready);
    let is_over = matches!(arrives, Arrives::Over(_));
    if is_over {
        world.run_schedule(RidesOver);
    }
    for (entity, ..) in left {
        if is_over && world.resource::<Over>().keeps(entity) {
            continue;
        }
        // Something that left before may have taken it along.
        if let Ok(entity) = world.get_entity_mut(entity) {
            entity.despawn();
        }
    }
    if !is_over {
        put_the_bike(world, arrives);
    }
    for schedule in MapStage::ALL {
        world.run_schedule(schedule);
    }
    world.remove_resource::<Ready>();
    if matches!(arrives, Arrives::From(_) | Arrives::Over(_)) {
        let region = world.resource::<Town>().0.region;
        world.write_message(CameTo(region));
    }
    info!("the player is on the map {} now", world.resource::<Town>().0.region.key());
}

/// Whether the map comes while the player rides over a gate: then nothing may appear before them.
pub(crate) fn rides_over(journey: Option<Res<Journey>>) -> bool {
    journey.is_some_and(|journey| matches!(*journey, Journey::RidesOver(_)))
}

fn put_the_bike(world: &mut World, arrives: Arrives) {
    let first = {
        let (town, shape) = (world.resource::<Town>(), world.resource::<Shape>());
        let from = if let Arrives::From(region) = arrives { Some(region) } else { None };
        first_place(&town.0, shape, from)
    };
    let mut bikes = world.query_filtered::<(&mut Transform, &mut LinearVelocity), With<Bike>>();
    let (map, shape) = (world.resource::<Town>().0.clone(), world.resource::<Shape>().clone());
    for (mut bike, mut velocity) in bikes.iter_mut(world) {
        let place =
            if arrives == Arrives::There { nights::woken(&map, &shape, &bike) } else { first };
        let speed = velocity.dot(bike::heading(&bike)).max(0.0);
        *bike = place;
        velocity.0 = bike::heading(&place) * speed;
    }
    if arrives == Arrives::There {
        nights::put_the_driver_beside_the_bike(world);
    }
}

/// Where a bike stands first on a map: at the gate that leads back to `from`, or else on the main
/// street, or else at any gate.
pub(crate) fn first_place(map: &Map, shape: &Shape, from: Option<Region>) -> Transform {
    let back = from.and_then(|from| map.gate_to(from));
    let gate = back.or_else(|| map.gates.first().filter(|_| map.main_street().is_none()));
    let Some(gate) = gate else { return bike::standing(shape, 0.0, 0.0) };
    let (x, z) = gate.comes_in();
    bike::standing(shape, x, z).with_rotation(bike::looking(gate.inwards.into()))
}

mod lands;
pub(crate) mod nights;
mod over;
mod ready;
mod villages;
pub(crate) use lands::start_after;
use lands::{Land, land_after};
pub use lands::{asked_region, land, start_on};
use nights::Today;
pub(crate) use over::{Over, RidesOver, SkyTurn};
use ready::{Kinds, Ready};
pub(crate) use ready::{MakesAhead, OfAMap, ThisMap};
pub use villages::RodeInto;

#[cfg(test)]
mod tests;
