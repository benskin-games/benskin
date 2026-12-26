use std::f32::consts::FRAC_1_SQRT_2;

use benskin_sim::{
    cars::{Lane, lanes},
    crossing::Kind,
    drench::Drench,
    weather::{Sky, Weather},
};
use bevy::prelude::*;

use super::{
    AfterTheScene, Scene, Stage, Unit, bike, clients, place::Start, ready::is_ready,
    street::crosses_at, unit,
};
use crate::{
    bike::Bike,
    cars::{Car, Cars, put},
    client::{Client, Passenger},
    drenched::{Drenched, MindsAsMuch},
    ground::Town,
    weather::{Day, Wetness},
};

/// Where the car starts, along `z`, in metres.
const CAR: f32 = -15.0;
/// 45 seconds before the first rain of the first day.
const BEFORE_THE_RAIN: f32 = 9.21;

/// In the lane of a long road of bare earth, and how far ahead of it a car starts, in metres.
const EARTH_ROAD: Start =
    Start { at: Vec2::new(230.1, -272.4), towards: Vec2::new(-FRAC_1_SQRT_2, FRAC_1_SQRT_2) };
const AHEAD: f32 = 14.0;

/// In front of the brook, where no tree stands in the way.
const BROOK: Start = Start { at: Vec2::new(-219.0, -887.7), towards: Vec2::new(-0.992_6, 0.121_3) };

pub(super) const UNITS: &[Unit] = &[
    unit("dry", "A mild day", |_, scene| scene.weather = Some(Weather::Dry)),
    unit("sun", "A strong sun", |_, scene| scene.weather = Some(Weather::StrongSun)),
    unit("rain", "A torrential rain on soaked ground", |_, scene| {
        scene.weather = Some(Weather::Rain)
    }),
    unit("light-rain", "A rain that is not torrential", |app, scene| {
        scene.weather = Some(Weather::Rain);
        let less = |mut day: ResMut<Day>, scene: Res<Scene>| {
            *day = Day::under(Sky::always_raining(0.35)).at_hour(scene.hour);
        };
        app.add_systems(Stage, less.in_set(AfterTheScene));
    }),
    unit("flood", "Right after a torrential rain, in front of the brook", |app, scene| {
        scene.start = BROOK;
        let full = |mut day: ResMut<Day>, scene: Res<Scene>| {
            *day = Day::under(Sky::just_after_rain(1.0)).at_hour(scene.hour);
        };
        app.add_systems(Stage, full.in_set(AfterTheScene));
    }),
    unit("soaked", "The driver and the client are soaked to the skin", |app, scene| {
        scene.weather = Some(Weather::Rain);
        app.add_systems(Stage, soak.in_set(AfterTheScene));
    }),
    unit(
        "after-a-ride",
        "Both are soaked, with mud on their shoes and on the bike",
        |app, scene| {
            scene.weather = Some(Weather::Rain);
            app.add_systems(Stage, (soak, bike::muddy).in_set(AfterTheScene));
        },
    ),
    unit("refuses", "Someone waits, and refuses to ride without an umbrella", |app, scene| {
        minds(app, scene, 0.1);
    }),
    unit(
        "hesitates",
        "Someone waits, and thinks before they ride without an umbrella",
        |app, scene| {
            minds(app, scene, 0.5);
        },
    ),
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
    unit("car", "A car drives through a puddle", |app, scene| {
        // Beside the lane of the car, which comes from behind.
        scene.start = Start { at: Vec2::new(-1.5, Start::PUDDLE.at.y), ..Start::PUDDLE };
        a_car_drives(app, |lane| (lane.towards < 0.0).then_some(CAR));
    }),
    unit("dust", "A car ahead raises the dust of an earth road", |app, scene| {
        scene.weather = Some(Weather::StrongSun);
        scene.start = EARTH_ROAD;
        a_car_drives(app, |lane| {
            let ahead = EARTH_ROAD.at + AHEAD * EARTH_ROAD.towards;
            let (along, aside) = lane.locate(ahead.into());
            let is_this_way = Vec2::from(lane.ahead(along)).dot(EARTH_ROAD.towards) > 0.9;
            (is_this_way && aside.abs() < 1.0).then_some(along)
        });
    }),
    unit("mud", "Wheels throw the mud of an earth road in the rain", |_, scene| {
        scene.weather = Some(Weather::Rain);
        scene.start = EARTH_ROAD;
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

/// Someone who minds the rain waits, and the seat is free. The lower the roll, the more they mind.
fn minds(app: &mut App, scene: &mut Scene, roll: f32) {
    scene.weather = Some(Weather::Rain);
    scene.client = None;
    app.insert_resource(MindsAsMuch(Some(roll)));
    clients::waits(app, Passenger::Businesswoman);
}

/// The only car waits where `starts` says, on the first lane that has such a place, until the
/// player sees it.
fn a_car_drives(app: &mut App, starts: fn(&Lane) -> Option<f32>) {
    let comes = move |mut commands: Commands, town: Res<Town>, car: Query<Entity, With<Car>>| {
        let mut lanes = lanes(&town.0).into_iter();
        let place = lanes.find_map(|lane| starts(&lane).map(|along| (lane, along)));
        if let Some((car, (lane, along))) = car.iter().next().zip(place) {
            commands.entity(car).queue(move |mut car: EntityWorldMut| put(&mut car, lane, along));
        }
    };
    app.insert_resource(Cars { count: 1, ..default() })
        .add_systems(Update, comes.run_if(not(is_ready)));
}

type OnTheBike = Or<(With<Bike>, With<Client>)>;

fn soak(mut commands: Commands, people: Query<Entity, OnTheBike>) {
    let soaked = Drench::default().after(Weather::Rain, 1.0, false, 60.0);
    for person in &people {
        commands.entity(person).insert(Drenched(soaked));
    }
}
