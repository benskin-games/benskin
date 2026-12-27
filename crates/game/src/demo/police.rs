use benskin_sim::{
    checkpoint::Officer,
    map::Map,
    region::Region,
    spots::{Places, Spot},
    weather::Weather,
};
use bevy::prelude::*;

use super::{AfterTheScene, Stage, Unit, place::Start, unit};
use crate::{ground::Shape, police::Check, street};

/// Where the check stands on the main street, along `z`, in metres.
const AHEAD: f32 = -60.0;
/// The same when a colleague warns the player, who starts a few metres before them.
const BEHIND_THE_COLLEAGUE: f32 = -102.0;
/// On a boardwalk the player starts this far before the thieves, in metres.
const ON_THE_WALK: f32 = 24.0;

pub(super) const UNITS: &[Unit] = &[
    unit("honest", "He checks the papers", |app, _| check(app, AHEAD, Officer::Honest)),
    unit("corrupt", "He finds a fault until he is paid", |app, _| {
        check(app, AHEAD, Officer::Corrupt)
    }),
    unit("impostor", "A thief in uniform", |app, _| check(app, AHEAD, Officer::Impostor)),
    unit("colleague", "He flashes his headlamp, long before the check", |app, _| {
        check(app, BEHIND_THE_COLLEAGUE, Officer::Impostor);
    }),
    unit("planks", "Two thieves on a boardwalk of the town on the lake", |app, scene| {
        scene.region = Region::LakeTown;
        let map = Map::of(scene.region, street::SEED);
        let Some(spot) = straight_ahead(&map) else { return };
        let (at, from) = (Vec2::from(spot.at), Vec2::from(spot.from));
        scene.start = Start { at: at + from * ON_THE_WALK, towards: -from };
        on_planks(app, spot);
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

/// A place on a boardwalk that the player sees from the start, over nothing but planks.
fn straight_ahead(map: &Map) -> Option<Spot> {
    let is_straight = |spot: &Spot| {
        (0..=6_u8).map(|part| f32::from(part) * ON_THE_WALK / 6.0).all(|away| {
            let (x, z) = (Vec2::from(spot.at) + Vec2::from(spot.from) * away).into();
            map.waters.has_planks_around(x, z, 1.2)
        })
    };
    Places::of(map).spots.into_iter().find(|it| it.on_planks && is_straight(it))
}

fn on_planks(app: &mut App, spot: Spot) {
    let stands = move |mut commands: Commands, shape: Res<Shape>| {
        let ((x, z), (right, back)) = (spot.at, spot.from);
        commands.spawn((
            Name::new("Police check"),
            Check::on_planks(spot.side),
            Transform::from_xyz(x, shape.0.height(x, z), z)
                .with_rotation(Quat::from_rotation_y(right.atan2(back))),
            Visibility::default(),
        ));
    };
    app.add_systems(Stage, stands.in_set(AfterTheScene));
}
