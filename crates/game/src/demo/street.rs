//! Others on the main street: animals, those who cross, riders and cars.

use benskin_sim::{
    cars::{DRIVES, lanes},
    chase::{self, Beast, Home, Nature},
    crossing::Kind,
    map::VehicleKind,
};
use bevy::prelude::*;

use super::{
    AfterTheScene, Stage, Unit,
    place::{Start, at_the_lycee, on_the_street},
    ready::is_ready,
    scene::Scene,
    unit,
};
use crate::{
    bike::{self, Bike},
    cars::{self, Car, Cars},
    chase::{Beasts, chaser},
    crossing::add_party,
    ground::{Shape, Town},
    on_foot::ChangeSeat,
    riders::Traffic,
    street,
    townsfolk::Townsfolk,
};

/// Where they are on the main street, along `z`, in metres.
const AHEAD: f32 = -30.0;
/// Beside the road, in metres.
const BESIDE: f32 = 5.6;
/// How much nearer to a stall the bike starts, in metres.
const NEARER: f32 = 3.0;
/// From the bike to the first tricycle, and from there to the next one, in metres.
const FIRST_TRICYCLE: f32 = 9.0;
const BETWEEN_TRICYCLES: f32 = 7.0;
/// The same seed always gives the same party.
const SEED: u64 = 3;

pub(super) const ANIMALS: &[Unit] = &[
    unit("dog", "A dog runs after the bike", |app, _| animal(app, Beast::Dog, Nature::Cross)),
    unit("goat", "A goat runs after the bike", |app, _| animal(app, Beast::Goat, Nature::Cross)),
    unit("hen", "A hen goes for children", |app, _| {
        crosses(app, Kind::ChildrenAtPlay);
        animal(app, Beast::Hen, Nature::Cross);
    }),
    unit("shy", "Animals who run away: walk to them", |app, scene| {
        scene.client = None;
        all(app, Nature::Shy);
    }),
    unit("friend", "Animals who make friends: wait, then walk or ride", |app, scene| {
        scene.client = None;
        all(app, Nature::Friendly);
    }),
    unit("owned", "Animals beside their owner at a stall", |app, scene| {
        scene.client = None;
        if let Some(start) = beside_an_owner() {
            scene.start = start;
        }
        app.insert_resource(Beasts::default());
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
    unit("tricycles", "Tricycles in front of the bike, and some that come", |app, _| {
        app.insert_resource(Cars { count: DRIVES.len() as u8, ..default() })
            .add_systems(FixedUpdate, bring_the_tricycles.run_if(is_ready.and_then(run_once)));
    }),
    unit("all", "Both", |app, _| {
        app.insert_resource(Traffic::default()).insert_resource(Cars::default());
    }),
];

pub(super) const PEOPLE: &[Unit] = &[
    unit("morning", "They walk, shop and talk", |app, scene| live(app, scene, 10.0)),
    unit("noon", "Pupils come out of the lycée", |app, scene| {
        live(app, scene, 12.5);
        scene.start = at_the_lycee(scene.region);
    }),
    unit("evening", "On the way home", |app, scene| live(app, scene, 17.5)),
    unit("night", "Only the bars are open", |app, scene| live(app, scene, 21.5)),
];

fn live(app: &mut App, scene: &mut Scene, hour: f32) {
    scene.hour = hour;
    app.insert_resource(Townsfolk::default()).insert_resource(Cars::default());
}

fn animal(app: &mut App, beast: Beast, nature: Nature) {
    lives(app, Home { beast, at: (BESIDE, AHEAD), towards: (-1.0, 0.0), nature });
}

/// Puts each tricycle that drives on the main street, in turn on the side of the bike and on the other.
fn bring_the_tricycles(world: &mut World) {
    let bike = world.query_filtered::<&Transform, With<Bike>>().single(world);
    let Ok(bike) = bike.map(|it| it.translation.xz()) else { return };
    let lanes = lanes(&world.resource::<Town>().0);
    let is_open = |car: &Car| {
        use VehicleKind::{GoodsTricycle, Keke, SandTricycle, Tricycle};
        matches!(car.kind(), Tricycle | SandTricycle | GoodsTricycle | Keke)
    };
    let mut cars = world.query::<(Entity, &Car)>();
    let cars = cars.iter(world);
    let cars: Vec<Entity> = cars.filter(|(_, car)| is_open(car)).map(|(it, _)| it).collect();
    let mut ahead = FIRST_TRICYCLE;
    for (car, lane) in cars.into_iter().zip(lanes.iter().take(2).cycle()) {
        // The bike looks towards `-z`.
        let along = lane.locate((bike.x, bike.y - ahead)).0;
        cars::put(&mut world.entity_mut(car), lane.clone(), along);
        ahead += BETWEEN_TRICYCLES;
    }
}

/// One of each around the driver, who gets off the bike.
fn all(app: &mut App, nature: Nature) {
    for (beast, at) in Beast::ALL.into_iter().zip([(-3.5, -2.5), (0.5, -4.0), (-3.0, 1.5)]) {
        lives(app, Home { beast, at, towards: (0.0, 1.0), nature });
    }
    let get_off = |mut seat: MessageWriter<ChangeSeat>, mut is_off: Local<bool>| {
        if !*is_off {
            seat.write(ChangeSeat);
            *is_off = true;
        }
    };
    app.add_systems(FixedUpdate, get_off.run_if(is_ready).before(bike::drive));
}

fn lives(app: &mut App, home: Home) {
    let lives = move |mut commands: Commands, shape: Res<Shape>| {
        commands.spawn(chaser(&shape, home, SEED, &[]));
    };
    app.add_systems(Stage, lives.in_set(AfterTheScene));
}

/// On the road, before the first stall with an animal.
fn beside_an_owner() -> Option<Start> {
    let map = street::map();
    let homes = Beasts::default().seed.map(|seed| chase::homes(&map, seed, &[]))?;
    let home = homes.into_iter().find(|home| home.nature == Nature::Owned)?;
    let start = on_the_street(&map, home.at.into());
    Some(Start { at: start.at + start.towards * NEARER, ..start })
}

fn crosses(app: &mut App, kind: Kind) {
    crosses_at(app, kind, AHEAD);
}

pub(super) fn crosses_at(app: &mut App, kind: Kind, z: f32) {
    let waits = move |mut commands: Commands, shape: Res<Shape>| {
        add_party(&mut commands, &shape, kind, SEED, z);
    };
    app.add_systems(Stage, waits.in_set(AfterTheScene));
}
