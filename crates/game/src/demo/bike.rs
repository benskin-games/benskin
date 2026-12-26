use benskin_sim::{
    crossing::Kind,
    dirt::Dirt,
    parts::{Broken, Part},
    shop::{Item, Kit},
    theft::loan::Loan,
    weather::Weather,
};
use bevy::prelude::*;

use super::{AfterTheScene, Scene, Stage, Unit, place::beside_a_washer, ready::is_ready, unit};
use crate::{
    bike::Bike,
    camera::CameraMode,
    crossing::add_party,
    ground::{Shape, Town},
    on_foot::ChangeSeat,
    riders::Traffic,
    soiled::{DriverShoes, Soiled},
    theft::Lent,
    washing::Wash,
};

/// How often the driver changes his mind, in seconds.
const CHANGES: f32 = 3.0;
/// Where the herd crosses behind the bike, along `z`, in metres.
const BEHIND: f32 = 14.0;
/// How dirty a long ride in the rain makes the bike, from 0 to 1.
const MUDDY: f32 = 0.85;

pub(super) const UNITS: &[Unit] = &[
    unit("whole", "Nothing is broken", |_, _| {}),
    unit("gets-off", "The driver gets off and on again, over and over", |app, scene| {
        scene.client = None;
        app.add_systems(FixedUpdate, change_seats.run_if(is_ready));
    }),
    unit("all", "Every part is broken", |_, scene| scene.broken = Broken::ALL),
    unit("headlamp", "A broken headlamp, at night", |_, scene| {
        scene.hour = 21.0;
        breaks(scene, Part::Headlamp);
    }),
    unit("tail-lamp", "A broken tail lamp, at night", |_, scene| {
        scene.hour = 21.0;
        breaks(scene, Part::TailLamp);
    }),
    unit("wheel", "A bent wheel pulls to the right", |_, scene| breaks(scene, Part::Wheel)),
    unit("mudguard", "A broken mudguard", |_, scene| breaks(scene, Part::Mudguard)),
    unit("seat", "A torn seat", |_, scene| breaks(scene, Part::Seat)),
    unit("mirror", "A broken mirror", |_, scene| breaks(scene, Part::Mirror)),
    unit("mirrors", "From the eyes of the driver: a herd and riders behind him", |app, _| {
        let look = |mut commands: Commands, shape: Res<Shape>, mode: Option<ResMut<CameraMode>>| {
            add_party(&mut commands, &shape, Kind::Herd, 3, BEHIND);
            if let Some(mut mode) = mode {
                *mode = CameraMode::Driver;
            }
        };
        app.insert_resource(Traffic::default()).add_systems(Stage, look.in_set(AfterTheScene));
    }),
    unit("engine", "A broken engine", |_, scene| breaks(scene, Part::Engine)),
    unit("chain", "A chain that slips", |_, scene| breaks(scene, Part::Chain)),
    unit("brakes", "Bad brakes", |_, scene| breaks(scene, Part::Brakes)),
    unit("shocks", "Broken springs", |_, scene| breaks(scene, Part::Shocks)),
    unit("muddy", "Mud of the street on the bike and on the shoes", |app, _| {
        app.add_systems(Stage, muddy.in_set(AfterTheScene));
    }),
    unit("washed", "Someone beside the road washes the mud off the bike", |app, scene| {
        scene.start = beside_a_washer(scene.region);
        let pay = |mut asks: MessageWriter<Wash>| _ = asks.write(Wash);
        app.add_systems(Stage, muddy.in_set(AfterTheScene))
            .add_systems(FixedUpdate, pay.run_if(is_ready));
    }),
    unit("umbrella", "The umbrella, in the rain", |_, scene| {
        scene.weather = Some(Weather::Rain);
        scene.kit = Kit::default().with(Item::Umbrella);
    }),
    unit("finish", "The luxurious finish", |_, scene| {
        scene.kit = Kit::default().with(Item::Finish);
    }),
    unit("old", "The old bike that the owner lends", |app, _| {
        let lend = |mut lent: Single<&mut Lent, With<Bike>>| {
            lent.0 = Loan::OldBike { waits: Kit::default() };
        };
        app.add_systems(Stage, lend.in_set(AfterTheScene));
    }),
];

fn breaks(scene: &mut Scene, part: Part) {
    scene.broken = scene.broken.with(part);
}

/// A long ride in the rain is over, on the earth that lies here.
pub(super) fn muddy(
    town: Res<Town>,
    bike: Single<&Transform, With<Bike>>,
    mut soiled: Query<&mut Soiled>,
    mut driver: ResMut<DriverShoes>,
) {
    let at = bike.translation;
    let soils = town.0.soils();
    let mut dirt = Dirt::default();
    dirt.add(MUDDY, |soil| soils.mix(at.x, at.z, |it| if it == soil { 1.0 } else { 0.0 }));
    soiled.iter_mut().for_each(|mut soiled| soiled.0 = dirt);
    driver.0 = dirt;
}

fn change_seats(time: Res<Time>, mut since: Local<f32>, mut seat: MessageWriter<ChangeSeat>) {
    *since += time.delta_secs();
    if *since > CHANGES {
        *since = 0.0;
        seat.write(ChangeSeat);
    }
}
