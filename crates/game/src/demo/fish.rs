use benskin_sim::{
    grove::Groves,
    map::{Area, Map},
    region::Region,
    riverside::{Bond, End, FOLLOWS, anglers::anglers},
    story::Moment,
};
use bevy::prelude::*;

use super::{Scene, Unit, place::Start, ready::is_ready, unit};
use crate::{
    bike::Bike,
    client::Passenger,
    ground::Town,
    minister::{Minister, Rivers, Speaks},
    river_level::RiverLevel,
    stir::Stirs,
    street,
};

/// How far down the river from the bike he comes up, and how far from the middle of the water, as a
/// share of the way to the bank.
const DOWN: f32 = 1.5;
const OFF_THE_BANK: f32 = 0.0;
/// How far the bike stands from the one who fishes there, in metres.
const BESIDE: f32 = 4.5;
/// How far the end of the map is at least, in metres.
const FROM_THE_EDGE: f32 = 150.0;

pub(super) const UNITS: &[Unit] = &[
    unit("calls", "He calls, and robs whoever listens to him", |app, scene| {
        comes(app, scene, Bond::default());
    }),
    unit("broke", "The driver has no cash: he has a secret for later", |app, scene| {
        scene.money = 0;
        comes(app, scene, Bond::default());
    }),
    unit("excuses", "He stole from the driver before, and has an excuse", |app, scene| {
        comes(app, scene, robbed());
    }),
    unit("caught", "He meets a client who fishes, after a theft", |app, scene| {
        scene.client = Some(Passenger::Fisherman);
        comes(app, scene, robbed());
    }),
    unit("angler", "Someone fishes on the bank, and knows him", |_, scene| {
        scene.start = on_a_bank(scene.region, true);
    }),
    unit("cooked", "Someone fishes, long after the soup", |app, scene| {
        app.insert_resource(Rivers::with(robbed().after(End::Caught, 0)));
        scene.start = on_a_bank(scene.region, true);
    }),
];

fn robbed() -> Bond {
    Bond::default().after(End::Stole, 0)
}

/// Beside someone who fishes on this map, at the place with the most room. The bike looks at the water, or
/// at them.
fn on_a_bank(region: Region, looks_at_them: bool) -> Start {
    let map = Map::of(region, street::SEED);
    let (objects, groves) = (map.objects(), Groves::of(&map));
    let room = |start: &Start| {
        // The bike, the camera behind it, and what both look at.
        let places = [-6.0, -3.0, 0.0, 3.0].map(|ahead| start.at + start.towards * ahead);
        let (low, high) = (start.at - Vec2::splat(12.0), start.at + Vec2::splat(12.0));
        let near = Area { low: low.into(), high: high.into() };
        let plants = groves.trees(&near).into_iter().chain(groves.low_plants(&near));
        let plants = plants.map(|it| Vec2::from(it.at)).collect::<Vec<_>>();
        let away = objects.iter().map(|it| Vec2::from(it.at)).chain(plants);
        away.flat_map(|it| places.map(|place| place.distance(it))).fold(f32::MAX, f32::min)
    };
    let starts = anglers(&map).into_iter().flat_map(|it| {
        let (at, water) = (Vec2::from(it.at), Vec2::from(it.towards));
        [BESIDE, -BESIDE].map(|side| {
            let from = at + water.perp() * side - water * 0.5;
            let towards = if looks_at_them { at + water * 2.5 - from } else { water };
            Start { at: from, towards: towards.normalize_or(Vec2::NEG_Y) }
        })
    });
    // Not where one sees the end of the map.
    let is_inside = |start: &Start| {
        [Vec2::X, Vec2::NEG_X, Vec2::Y, Vec2::NEG_Y].into_iter().all(|way| {
            let far = start.at + way * FROM_THE_EDGE;
            map.has_ground(far.x, far.y)
        })
    };
    let inside = starts.filter(is_inside);
    inside.max_by(|one, other| room(one).total_cmp(&room(other))).unwrap_or_default()
}

/// The bike stands on the bank, and he comes up in front of it.
fn comes(app: &mut App, scene: &mut Scene, bond: Bond) {
    scene.start = on_a_bank(scene.region, false);
    app.insert_resource(Rivers::with(bond))
        .add_systems(Update, show_him.run_if(is_ready.and_then(run_once)));
}

fn show_him(
    mut commands: Commands,
    (town, level): (Res<Town>, RiverLevel),
    rivers: Res<Rivers>,
    bike: Single<&Transform, With<Bike>>,
    (mut speaks, mut stirs): (MessageWriter<Speaks>, MessageWriter<Stirs>),
) {
    let at = bike.translation.xz();
    let waters = &town.0.waters;
    let Some(beside) = waters.beside(at.x, at.y, FOLLOWS) else { return };
    let side = if beside.is_on_the_right { OFF_THE_BANK } else { -OFF_THE_BANK };
    let place = waters.rivers[beside.river].place(beside.along + DOWN, side);
    let Some(place) = place.map(Vec2::from) else { return };
    let who = Minister::comes(&mut commands, place, level.surface(place), 0.5);
    let robbed = rivers.bond().wants_revenge();
    let moment = if robbed { Moment::FishExcuses } else { Moment::FishCalls };
    speaks.write(Speaks { who, moment });
    stirs.write(Stirs { at: place, strength: 1.0 });
}
