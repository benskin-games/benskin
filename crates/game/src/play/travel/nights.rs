//! The town changes in the night: [the rule](benskin_sim::map::Days) says which roads and buildings
//! get better or worse. The picture is dark while the town of the next morning takes its place.

use benskin_sim::{
    map::{Days, Map},
    region::Region,
};
use bevy::{ecs::system::SystemParam, prelude::*};

use super::{
    Arrives, FADES, Journey, Kinds, Making, Prepared, Ready, go_to, land_after, start_after,
};
use crate::{
    bike::{self, Bike},
    ground::{Shape, Town},
    on_foot::{self, OnFoot},
    purse::{self, Evening},
    runaway::Prices,
    seeds::{Behaviour, Seeds},
    theft::night::Night,
    weather::{Day, DaysBefore},
    work::Work,
};

/// The town of the next morning is made this long before the evening, in seconds.
const PREPARED: u32 = 120;
/// A bike that slept stands this far from each wall, in metres.
const FREE: f32 = 1.0;
/// From the bike to a driver who stands beside it, in metres.
const BESIDE: f32 = 0.9;

/// The town of the next morning, while another thread makes it.
#[derive(Resource, Default, Deref, DerefMut)]
struct Tomorrow(Making);

/// The nights that this game has seen, and its luck.
fn days(nights: Option<&DaysBefore>, seeds: Option<&Seeds>) -> Days {
    let nights = nights.map_or(0, |nights| nights.0);
    // Before the first night, every game has the same town.
    let seed = if nights == 0 { 0 } else { seeds.copied().unwrap_or_default().of(Behaviour::Town) };
    Days { nights, seed }
}

/// The day of the game that the player plays.
#[derive(SystemParam)]
pub(super) struct Today<'w> {
    nights: Option<Res<'w, DaysBefore>>,
    seeds: Option<Res<'w, Seeds>>,
}

impl Today<'_> {
    pub(super) fn days(&self) -> Days {
        days(self.nights.as_deref(), self.seeds.as_deref())
    }
}

/// The same, for who has the whole world.
pub(super) fn today(world: &World) -> Days {
    days(world.get_resource(), world.get_resource())
}

/// The days that a game had when it was saved.
pub(crate) fn saved(nights: u32, seeds: Option<&Seeds>) -> Days {
    days(Some(&DaysBefore(nights)), seeds)
}

/// Starts the game on this map, after the nights of a saved game.
pub(crate) fn go_on(app: &mut App, region: Region, nights: u32) {
    let days = saved(nights, app.world().get_resource());
    if (region, days.nights) != (Region::default(), 0) {
        start_after(app, region, days);
    }
}

impl Making {
    /// Starts to make this map with these parts, if nobody did, aside from the work of the ride.
    pub(super) fn make(&mut self, region: Region, days: Days, kinds: &Kinds) {
        let kinds = kinds.clone();
        self.start(region, days, || {
            Work::aside(move || {
                let (map, relief) = land_after(region, days);
                let (town, shape) = (Town(map), Shape(relief));
                let ready = kinds.make(&town, &shape);
                ((town.0, shape.0), ready)
            })
        });
    }

    /// The same without parts: the picture is dark in the night, so there is time to make them then.
    fn make_for_the_morning(&mut self, region: Region, days: Days) {
        self.start(region, days, || {
            Work::start(move || (land_after(region, days), Ready::default()))
        });
    }

    fn start(&mut self, region: Region, days: Days, work: impl FnOnce() -> Work<Prepared>) {
        if self.0.as_ref().is_none_or(|it| (it.0, it.1) != (region, days)) {
            self.0 = Some((region, days, work()));
        }
    }

    /// Whether this map is ready.
    pub(super) fn has(&self, region: Region, days: Days) -> bool {
        self.0.as_ref().is_some_and(|it| (it.0, it.1) == (region, days) && it.2.is_ready())
    }

    /// This map. It takes a while when it is not ready.
    pub(super) fn finish(&mut self, region: Region, days: Days) -> Prepared {
        let ready = self.0.take().filter(|it| (it.0, it.1) == (region, days));
        ready.map_or_else(|| (land_after(region, days), Ready::default()), |it| it.2.finish())
    }
}

pub(super) fn plugin(app: &mut App) {
    // Without nights, as in the measurements, a town stays as it is.
    app.init_resource::<Tomorrow>().add_systems(PreUpdate, wake_up.run_if(is_ready)).add_systems(
        FixedUpdate,
        (prepare, sleep).chain().after(purse::end_the_day).run_if(resource_exists::<Night>),
    );
}

/// Makes the town of the next morning in the evening, so that the night is short.
fn prepare(
    (town, today): (Res<Town>, Today),
    (day, prices): (Res<Day>, Res<Prices>),
    mut tomorrow: ResMut<Tomorrow>,
) {
    let days = today.days();
    if day.second() + PREPARED > prices.0.time.day {
        let mut after = Days { nights: days.nights.saturating_add(1), ..days };
        if let Some(seeds) = &today.seeds {
            after.seed = seeds.of(Behaviour::Town);
        }
        tomorrow.make_for_the_morning(town.0.region, after);
    }
}

/// The picture gets dark when the driver sleeps. Who rides through the whole night is still in the old
/// town, and finds the new one after the next sleep or behind the next gate.
fn sleep(
    (town, today): (Res<Town>, Today),
    mut evenings: MessageReader<Evening>,
    mut slept: Local<bool>,
    mut tomorrow: ResMut<Tomorrow>,
    mut journey: ResMut<Journey>,
) {
    *slept |= evenings.read().any(|evening| evening.slept);
    let days = today.days();
    if town.0.days == days {
        *slept = false;
        return;
    }
    if *slept && *journey == Journey::Rides {
        *slept = false;
        *journey = Journey::Sleeps(0.0);
    }
    if matches!(*journey, Journey::Sleeps(_)) {
        tomorrow.make_for_the_morning(town.0.region, days);
    }
}

fn is_ready(journey: Res<Journey>, tomorrow: Res<Tomorrow>, town: Res<Town>, today: Today) -> bool {
    matches!(*journey, Journey::Sleeps(since) if since >= FADES)
        && tomorrow.has(town.0.region, today.days())
}

fn wake_up(world: &mut World) {
    let (region, days) = (world.resource::<Town>().0.region, today(world));
    let land = world.resource_mut::<Tomorrow>().finish(region, days);
    go_to(world, land, Arrives::There);
    world.insert_resource(Journey::ComesIn(0.0));
}

/// Where a bike stands in the morning: where it was, or on the nearest street if something new stands
/// there.
pub(crate) fn woken(map: &Map, shape: &Shape, bike: &Transform) -> Transform {
    let (x, z) = (bike.translation.x, bike.translation.z);
    let is_free = |(x, z)| map.buildings().iter().all(|it| it.area.distance(x, z) >= FREE);
    if map.days.nights == 0 || is_free((x, z)) {
        return *bike;
    }
    let beside = map.streets.iter().map(|street| {
        let place = street.locate(x, z);
        let along = place.along.clamp(0.0, street.length()) / street.length().max(0.1);
        let at = |from: f32, to: f32| from + (to - from) * along;
        (at(street.from.0, street.to.0), at(street.from.1, street.to.1))
    });
    let far = |at: &(f32, f32)| (at.0 - x).hypot(at.1 - z);
    let nearest = beside.min_by(|one, other| far(one).total_cmp(&far(other)));
    let (x, z) = nearest.unwrap_or((x, z));
    bike::standing(shape, x, z).with_rotation(bike.rotation)
}

/// The ground and the walls under a driver on foot are new, and those beside the bike are free.
pub(super) fn put_the_driver_beside_the_bike(world: &mut World) {
    let mut bikes = world.query_filtered::<&Transform, With<Bike>>();
    let Ok(bike) = bikes.single(world).copied() else { return };
    let shape = world.resource::<Shape>().clone();
    let mut walkers = world.query_filtered::<&mut Transform, With<OnFoot>>();
    for mut walker in walkers.iter_mut(world) {
        let at = bike.translation + *bike.right() * BESIDE;
        walker.translation = on_foot::standing(&shape, at.x, at.z);
    }
}
