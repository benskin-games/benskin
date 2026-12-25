//! Others on the main street: animals, those who cross, riders and cars.

use benskin_sim::{
    chase::{Beast, Home},
    crossing::Kind,
};
use bevy::prelude::*;

use super::{AfterTheScene, Stage, Unit, scene::Scene, unit};
use crate::{
    cars::Cars, chase::chaser, crossing::add_party, ground::Shape, riders::Traffic,
    townsfolk::Townsfolk,
};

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

pub(super) const PEOPLE: &[Unit] = &[
    unit("morning", "They walk, shop and talk", |app, scene| live(app, scene, 10.0)),
    unit("evening", "On the way home", |app, scene| live(app, scene, 17.5)),
    unit("night", "Only the bars are open", |app, scene| live(app, scene, 21.5)),
];

fn live(app: &mut App, scene: &mut Scene, hour: f32) {
    scene.hour = hour;
    app.insert_resource(Townsfolk::default());
}

fn animal(app: &mut App, beast: Beast) {
    let lives = move |mut commands: Commands, shape: Res<Shape>| {
        let home = Home { beast, at: (BESIDE, AHEAD), towards: (-1.0, 0.0) };
        commands.spawn(chaser(&shape, home, SEED, &[]));
    };
    app.add_systems(Stage, lives.in_set(AfterTheScene));
}

fn crosses(app: &mut App, kind: Kind) {
    let waits = move |mut commands: Commands, shape: Res<Shape>| {
        add_party(&mut commands, &shape, kind, SEED, AHEAD);
    };
    app.add_systems(Stage, waits.in_set(AfterTheScene));
}
