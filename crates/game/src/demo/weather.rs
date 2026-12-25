use benskin_sim::{crossing::Kind, weather::Weather};
use bevy::prelude::*;

use super::{AfterTheScene, Stage, Unit, place::Start, ready::is_ready, street::crosses_at, unit};
use crate::weather::{Day, Wetness};

/// 45 seconds before the first rain of the first day.
const BEFORE_THE_RAIN: f32 = 9.21;

pub(super) const UNITS: &[Unit] = &[
    unit("dry", "A mild day", |_, scene| scene.weather = Some(Weather::Dry)),
    unit("sun", "A strong sun", |_, scene| scene.weather = Some(Weather::StrongSun)),
    unit("rain", "Rain on soaked ground", |_, scene| scene.weather = Some(Weather::Rain)),
    unit("day", "The weather changes as in a normal game", |_, scene| scene.weather = None),
    unit("change", "The next weather is about to come", |app, scene| {
        scene.weather = None;
        let soon = |mut day: ResMut<Day>| day.skip_to_the_next_warning();
        app.add_systems(Stage, soon.in_set(AfterTheScene));
    }),
    unit("feet", "Pupils walk through a puddle", |app, scene| {
        scene.start = Start::PUDDLE;
        crosses_at(app, Kind::Pupils, -48.0);
    }),
    unit("wind", "Wind on the puddles before the rain", |app, scene| {
        scene.weather = None;
        scene.start = Start::PUDDLE;
        scene.hour = BEFORE_THE_RAIN;
        // It rained a while ago too, so water stands in the ruts. The day waits for the player.
        let waits = |mut day: ResMut<Day>, mut wetness: ResMut<Wetness>| {
            *day = day.clone().at_hour(BEFORE_THE_RAIN);
            wetness.0 = 0.8;
        };
        app.add_systems(Update, waits.run_if(not(is_ready)));
    }),
];
