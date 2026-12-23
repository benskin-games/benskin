//! The weather of the day on the street: it wets the ground, fills the puddles and tires clients.

use avian3d::prelude::ColliderDisabled;
use benskin_sim::{
    hazard::{Source, water_below_rim},
    relief::Hole,
    tariffs::Tariffs,
    weather::{Sky, Weather},
};
use bevy::prelude::*;

use crate::{
    bike::{self, Bike},
    client::Client,
    parts::Damage,
};

/// The seed of the day. The same seed always gives the same weather.
pub const SEED: u64 = 1383;

/// Below this size, as a share of the usual size, a puddle is only damp earth.
const SMALLEST_PUDDLE: f32 = 0.25;

/// The sky of the day and the time that has passed under it.
#[derive(Resource, Debug, Clone)]
pub struct Day {
    sky: Sky,
    /// In seconds.
    elapsed: f32,
}

impl Day {
    /// The morning of a day under this sky.
    #[must_use]
    pub fn under(sky: Sky) -> Self {
        Self { sky, elapsed: 0.0 }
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
}

impl Water {
    /// Size of the puddle, as a share of the size that lasting water has on a dry street.
    fn size(&self, wetness: f32) -> f32 {
        let reach =
            |source, wetness| self.hole.reach(water_below_rim(source, self.hole.depth, wetness));
        reach(self.source, wetness) / reach(Source::Lasting, 0.0)
    }

    /// Where the puddle lies on a street this wet, and how large it is.
    #[must_use]
    pub fn place(&self, wetness: f32) -> Transform {
        let level = self.rim - water_below_rim(self.source, self.hole.depth, wetness);
        let size = self.size(wetness).max(SMALLEST_PUDDLE);
        Transform::from_xyz(self.hole.x, level, self.hole.z).with_scale(Vec3::new(size, 1.0, size))
    }
}

/// Lets the day pass, and the weather act on the street and the clients.
pub struct WeatherPlugin;

impl Plugin for WeatherPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Wetness>()
            .add_systems(PreStartup, start_the_day.run_if(not(resource_exists::<Day>)))
            .add_systems(PostStartup, fill_puddles)
            .add_systems(
                FixedUpdate,
                (pass_time, soak, fill_puddles, tire_clients).chain().before(bike::drive),
            );
    }
}

fn start_the_day(mut commands: Commands) -> Result {
    commands.insert_resource(morning(SEED, &Tariffs::shipped()?));
    Ok(())
}

/// The morning of the day with this seed.
pub(crate) fn morning(seed: u64, tariffs: &Tariffs) -> Day {
    Day::under(Sky::of_day(seed, tariffs.time.day))
}

fn pass_time(time: Res<Time>, mut day: ResMut<Day>) {
    day.elapsed += time.delta_secs();
}

fn soak(time: Res<Time>, day: Res<Day>, mut wetness: ResMut<Wetness>) {
    let next = Wetness(day.weather().soak(wetness.0, time.delta_secs()));
    wetness.set_if_neq(next);
}

fn fill_puddles(
    mut commands: Commands,
    wetness: Res<Wetness>,
    mut puddles: Query<(Entity, &Water, &mut Transform, &mut Visibility)>,
) {
    if !wetness.is_changed() {
        return;
    }
    for (puddle, water, mut place, mut visibility) in &mut puddles {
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

/// Nobody has an umbrella yet, so the weather reaches every client. So does a torn seat.
fn tire_clients(day: Res<Day>, bike: Single<&Damage, With<Bike>>, mut clients: Query<&mut Client>) {
    let share = day.weather().patience(false) * bike.0.patience();
    for mut client in &mut clients {
        client.set_patience(share);
    }
}
