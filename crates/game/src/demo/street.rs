//! Others on the main street: animals, those who cross, riders and cars.

use benskin_sim::{
    chase::{Beast, Home},
    crossing::Kind,
};
use bevy::prelude::*;

use super::{AfterTheScene, Stage, Unit, place::Start, unit};
use crate::{cars::Cars, chase::chaser, crossing::add_party, ground::Shape, riders::Traffic};

/// Where they are on the main street, along `z`, in metres.
const AHEAD: f32 = -30.0;
/// Beside the road, in metres.
const BESIDE: f32 = 5.6;
/// The same seed always gives the same party.
const SEED: u64 = 3;

pub(super) const ANIMALS: &[Unit] = &[
    unit("dog", "A dog runs after the bike", |app, _| animal(app, Beast::Dog)),
    unit("goat", "A goat runs after the bike", |app, _| animal(app, Beast::Goat)),
    unit("hen", "A hen goes for children", |app, _| {
        crosses(app, Kind::ChildrenAtPlay);
        animal(app, Beast::Hen);
    }),
];

pub(super) const CROSSINGS: &[Unit] = &[
    unit("walker", "One adult", |app, _| crosses(app, Kind::Walker)),
    unit("pupils", "Three pupils", |app, _| crosses(app, Kind::Pupils)),
    unit("children", "Children after a ball", |app, _| crosses(app, Kind::ChildrenAtPlay)),
    unit("herd", "Zebus and their herder", |app, _| crosses(app, Kind::Herd)),
    unit("hens", "A hen and her chicks", |app, _| crosses(app, Kind::Hens)),
    unit("handcart", "A loaded handcart", |app, _| crosses(app, Kind::Handcart)),
    unit("puddle", "Pupils walk through a puddle", |app, scene| {
        scene.start = Start::PUDDLE;
        crosses_at(app, Kind::Pupils, -48.0);
    }),
];

pub(super) const TRAFFIC: &[Unit] = &[
    unit("riders", "Other moto-taxis", |app, _| {
        app.insert_resource(Traffic { clients: 0, ..default() });
    }),
    unit("rivals", "Other moto-taxis, and clients to take", |app, _| {
        app.insert_resource(Traffic::default());
    }),
    unit("cars", "Cars on the main roads", |app, _| {
        app.insert_resource(Cars::default());
    }),
    unit("all", "Both", |app, _| {
        app.insert_resource(Traffic::default()).insert_resource(Cars::default());
    }),
];

fn animal(app: &mut App, beast: Beast) {
    let lives = move |mut commands: Commands, shape: Res<Shape>| {
        let home = Home { beast, at: (BESIDE, AHEAD), towards: (-1.0, 0.0) };
        commands.spawn(chaser(&shape, home, SEED, &[]));
    };
    app.add_systems(Stage, lives.in_set(AfterTheScene));
}

fn crosses(app: &mut App, kind: Kind) {
    crosses_at(app, kind, AHEAD);
}

fn crosses_at(app: &mut App, kind: Kind, z: f32) {
    let waits = move |mut commands: Commands, shape: Res<Shape>| {
        add_party(&mut commands, &shape, kind, SEED, z);
    };
    app.add_systems(Stage, waits.in_set(AfterTheScene));
}
