use benskin_sim::{checkpoint::Officer, weather::Weather};
use bevy::prelude::*;

use super::{AfterTheScene, Stage, Unit, unit};
use crate::{ground::Shape, police::Check};

/// Where the check stands on the main street, along `z`, in metres.
const AHEAD: f32 = -60.0;
/// The same when a colleague warns the player, who starts a few metres before them.
const BEHIND_THE_COLLEAGUE: f32 = -102.0;

pub(super) const UNITS: &[Unit] = &[
    unit("honest", "He checks the papers", |app, _| check(app, AHEAD, Officer::Honest)),
    unit("corrupt", "He finds a fault until he is paid", |app, _| {
        check(app, AHEAD, Officer::Corrupt)
    }),
    unit("impostor", "A thief in uniform", |app, _| check(app, AHEAD, Officer::Impostor)),
    unit("colleague", "He flashes his headlamp, long before the check", |app, _| {
        check(app, BEHIND_THE_COLLEAGUE, Officer::Impostor);
    }),
    unit("no-light", "Rain, and the headlamp is off", |app, scene| {
        scene.weather = Some(Weather::Rain);
        check(app, AHEAD, Officer::Honest);
    }),
];

fn check(app: &mut App, ahead: f32, officer: Officer) {
    let stands = move |mut commands: Commands, shape: Res<Shape>| {
        // The player comes from `+z`, as the check expects.
        commands.spawn((
            Name::new("Police check"),
            Check::new(officer, 1.0),
            Transform::from_xyz(0.0, shape.0.height(0.0, ahead), ahead),
            Visibility::default(),
        ));
    };
    app.add_systems(Stage, stands.in_set(AfterTheScene));
}
