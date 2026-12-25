use benskin_sim::weather::Weather;
use bevy::prelude::*;

use super::{AfterTheScene, Stage, Unit, unit};
use crate::weather::Day;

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
];
