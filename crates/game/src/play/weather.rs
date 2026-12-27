//! The weather of the day on the street: it wets the ground, fills the puddles and tires clients.

use avian3d::prelude::ColliderDisabled;
use benskin_sim::{
    destination::SMOOTHLY,
    hazard::{Source, water_below_rim, wetness_in_a_hole},
    moving,
    relief::Hole,
    tariffs::Tariffs,
    weather::{Sky, Weather, with_the_night},
};
use bevy::prelude::*;

use crate::{
    bike::{self, Bike, Fitted},
    client::{Client, Passenger},
    daylight::{MORNING, NIGHT, NIGHT_ENDS},
    moving::Moves,
    parts::Damage,
    seeds::{Behaviour, Seeds},
    travel::{MapStage, OnEachMap},
};

/// The seed of the first day of the standard game. The same seed always gives the same weather: a
/// shower at 9:35, a strong sun, a second shower at 13:25, the sun again, and a dry sunset and night.
pub const SEED: u64 = Behaviour::Weather as u64;

/// Below this size, as a share of the usual size, a puddle is only damp earth.
const SMALLEST_PUDDLE: f32 = 0.25;

/// The sky of the day and the time that has passed under it.
#[derive(Resource, Debug, Clone)]
pub struct Day {
    sky: Sky,
    /// In seconds.
    elapsed: f32,
    /// The hour of a day that never passes.
    still_at: f32,
}

/// How many days ended before this one.
#[derive(Resource, Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct DaysBefore(pub u32);

/// The hour that the first day starts at, when it is not the morning.
#[derive(Resource, Debug, Clone, Copy, PartialEq)]
pub struct FirstHour(pub f32);

impl Day {
    /// The morning of a day under this sky.
    #[must_use]
    pub fn under(sky: Sky) -> Self {
        Self { sky, elapsed: 0.0, still_at: MORNING }
    }

    /// The same day at this hour, between the morning and the next one. 26 is 2:00.
    #[must_use]
    pub fn at_hour(mut self, hour: f32) -> Self {
        let hour = hour.clamp(MORNING, NIGHT_ENDS);
        match self.sky.length() {
            Some(length) => self.elapsed = (hour - MORNING) / (NIGHT - MORNING) * length as f32,
            None => self.still_at = hour,
        }
        self
    }

    /// The hour now. The day goes from the morning to 22:00 in its whole length, and the night goes on
    /// at the same pace to the next morning. After midnight the hours go on: 26 is 2:00. Under a sky that never changes, the hour never changes either.
    #[must_use]
    pub fn hour(&self) -> f32 {
        self.sky.length().map_or(self.still_at, |length| {
            let share = self.elapsed / length.max(1) as f32;
            (MORNING + (NIGHT - MORNING) * share).min(NIGHT_ENDS)
        })
    }

    /// Jumps one hour ahead, and from the night to the morning.
    pub fn skip_an_hour(&mut self) {
        let next = self.hour() + 1.0;
        let next = if next < NIGHT_ENDS { next } else { MORNING };
        *self = self.clone().at_hour(next);
    }

    /// Whether the night is over too, for a driver who did not sleep.
    #[must_use]
    pub(crate) fn is_the_next_morning(&self) -> bool {
        self.sky.length().is_some_and(|length| self.second() >= with_the_night(length))
    }

    /// How long the day has lasted, in seconds.
    #[must_use]
    pub fn second(&self) -> u32 {
        self.elapsed as u32
    }

    /// The weather now.
    #[must_use]
    pub fn weather(&self) -> Weather {
        self.sky.at(self.second())
    }

    /// The next weather, once the player can see it coming.
    #[must_use]
    pub fn coming(&self) -> Option<Weather> {
        self.sky.coming(self.second())
    }

    /// How hard it rains, from 0 when it does not to 1 for a torrential rain.
    #[must_use]
    pub fn rainfall(&self) -> f32 {
        self.sky.rainfall(self.second())
    }

    /// How full the rivers are, from 0 for their usual level to 1 for a flood.
    #[must_use]
    pub fn flood(&self) -> f32 {
        self.sky.flood(self.second())
    }

    /// How strongly the wind blows, from 0 to 1.
    #[must_use]
    pub fn wind(&self) -> f32 {
        self.sky.wind(self.second())
    }

    /// Loses time at once: an encounter that lasts minutes takes no longer to play.
    pub(crate) fn lose(&mut self, seconds: u32) {
        self.elapsed += seconds as f32;
    }

    /// Jumps to the moment when the next weather can be seen coming.
    pub fn skip_to_the_next_warning(&mut self) {
        let warned = |second: &u32| self.sky.coming(*second).is_some();
        let Some((change, _)) = self.sky.next_change(self.second()) else { return };
        if let Some(second) = (self.second()..change).find(warned) {
            self.elapsed = self.elapsed.max(second as f32);
        }
    }
}

/// How wet the street is, from 0 when dry to 1 when soaked.
#[derive(Resource, Debug, Clone, Copy, Default, PartialEq)]
pub struct Wetness(pub f32);

/// A puddle whose size follows the water in the hole under it.
#[derive(Component, Debug, Clone)]
pub struct Water {
    /// The hole that holds the water.
    pub hole: Hole,
    /// Height of its rim, in metres.
    pub rim: f32,
    /// What fills it.
    pub source: Source,
    /// How fast the earth under it drinks, from 0 for clay to 1 for loose sand.
    pub drinks: f32,
}

impl Water {
    /// Size of the puddle, as a share of the size that lasting water has on a dry street.
    fn size(&self, wetness: f32) -> f32 {
        let wetness = wetness_in_a_hole(wetness, self.drinks);
        let reach =
            |source, wetness| self.hole.reach(water_below_rim(source, self.hole.depth, wetness));
        reach(self.source, wetness) / reach(Source::Lasting, 0.0)
    }

    /// Where the puddle lies on a street this wet, and how large it is.
    #[must_use]
    pub fn place(&self, wetness: f32) -> Transform {
        let in_hole = wetness_in_a_hole(wetness, self.drinks);
        let level = self.rim - water_below_rim(self.source, self.hole.depth, in_hole);
        let size = self.size(wetness).max(SMALLEST_PUDDLE);
        Transform::from_xyz(self.hole.x, level, self.hole.z).with_scale(Vec3::new(size, 1.0, size))
    }
}

/// Lets the day pass, and the weather act on the street and the clients.
pub struct WeatherPlugin;

impl Plugin for WeatherPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Wetness>()
            .init_resource::<DaysBefore>()
            .init_resource::<Seeds>()
            .add_systems(PreStartup, start_the_day.run_if(not(resource_exists::<Day>)))
            .on_each_map(MapStage::After, || fill_puddles)
            .add_systems(
                FixedUpdate,
                (pass_time, soak, fill_puddles, tire_clients).chain().before(bike::drive),
            );
    }
}

fn start_the_day(
    mut commands: Commands,
    first: Option<Res<FirstHour>>,
    seeds: Res<Seeds>,
) -> Result {
    let day = morning_after(0, &seeds, &Tariffs::shipped()?);
    let hour = first.map_or(MORNING, |first| first.0);
    commands.insert_resource(day.at_hour(hour));
    Ok(())
}

/// The next morning, once this many days have ended. Each day has its own weather.
pub(crate) fn morning_after(days: u32, seeds: &Seeds, tariffs: &Tariffs) -> Day {
    Day::under(Sky::of_day(seed_of(days, seeds), tariffs.time.day))
}

/// The seed of the weather and the clouds of this game, once this many days have ended.
pub(crate) fn seed_of(days: u32, seeds: &Seeds) -> u64 {
    seeds.of(Behaviour::Weather).wrapping_add(days.into())
}

fn pass_time(time: Res<Time>, mut day: ResMut<Day>) {
    day.elapsed += time.delta_secs();
}

fn soak(time: Res<Time>, day: Res<Day>, mut wetness: ResMut<Wetness>) {
    let next = Wetness(day.weather().soak(wetness.0, time.delta_secs()));
    wetness.set_if_neq(next);
}

/// Raises or lowers the water of the puddles, and hides the ones that are dry.
pub(crate) fn fill_puddles(
    mut commands: Commands,
    wetness: Res<Wetness>,
    mut puddles: Query<(Entity, Ref<Water>, &mut Transform, &mut Visibility)>,
) {
    for (puddle, water, mut place, mut visibility) in &mut puddles {
        // A puddle may appear on a street that is wet already.
        if !wetness.is_changed() && !water.is_added() {
            continue;
        }
        *place = water.place(wetness.0);
        if water.size(wetness.0) < SMALLEST_PUDDLE {
            visibility.set_if_neq(Visibility::Hidden);
            commands.entity(puddle).insert_if_new(ColliderDisabled);
        } else {
            visibility.set_if_neq(Visibility::Inherited);
            commands.entity(puddle).remove::<ColliderDisabled>();
        }
    }
}

/// The weather reaches every client who is not under an umbrella. A torn seat reaches them all, and
/// so does a seat for two.
fn tire_clients(
    day: Res<Day>,
    bike: Single<(&Damage, &Fitted), With<Bike>>,
    mut clients: Query<(&mut Client, Has<Moves>, Option<&Passenger>)>,
) {
    let (damage, fitted) = *bike;
    let weather = day.weather();
    let share = weather.patience(fitted.0.shelters_from(weather))
        * damage.0.patience()
        * fitted.0.rides().patience(clients.iter().count());
    for (mut client, moves, who) in &mut clients {
        let own = if moves { moving::PATIENCE } else { 1.0 };
        let own = if who.is_some_and(|who| who.is_urgent()) { SMOOTHLY } else { own };
        client.set_patience(share * own);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const LENGTH: u32 = 1_800;

    fn day() -> Day {
        Day::under(Sky::of_day(SEED, LENGTH))
    }

    fn after(seconds: f32) -> Day {
        Day { elapsed: seconds, ..day() }
    }

    #[test]
    fn a_day_goes_from_the_morning_to_the_next_one() {
        assert_eq!(day().hour(), MORNING);
        assert_eq!(after(900.0).hour(), f32::midpoint(MORNING, NIGHT));
        assert_eq!((after(1_800.0).hour(), after(9_000.0).hour()), (NIGHT, NIGHT_ENDS));
        assert_eq!((after(2_400.0).hour(), after(2_400.0).is_the_next_morning()), (27.0, false));
        assert!(after(2_880.0).is_the_next_morning());
    }

    #[test]
    fn the_first_sunset_and_the_first_night_stay_dry() {
        for hour in [17.6, 18.0, 18.5, 20.0, NIGHT] {
            let evening = day().at_hour(hour);
            assert_eq!((evening.weather(), evening.coming()), (Weather::Dry, None), "at {hour}");
        }
    }

    #[test]
    fn a_day_can_start_at_an_hour_and_goes_on_from_there() {
        let mut evening = day().at_hour(18.0);
        assert!((evening.hour() - 18.0).abs() < 1e-3);
        evening.elapsed += 60.0;
        assert!(evening.hour() > 18.4);
    }

    #[test]
    fn under_a_sky_that_never_changes_the_hour_stays() {
        let mut night = Day::under(Sky::always(Weather::Rain)).at_hour(21.0);
        night.elapsed += 600.0;
        assert_eq!(night.hour(), 21.0);
    }

    #[test]
    fn skipping_hours_goes_through_the_night_back_to_the_morning() {
        let mut day = day().at_hour(21.0);
        (0..9).for_each(|_| day.skip_an_hour());
        assert_eq!(day.hour(), 30.0);
        day.skip_an_hour();
        assert_eq!(day.hour(), MORNING);
    }
}
