use benskin_sim::{
    parts::{Broken, Part},
    shop::{Item, Kit},
    theft::loan::Loan,
    weather::Weather,
};
use bevy::prelude::*;

use super::{AfterTheScene, Scene, Stage, Unit, unit};
use crate::{bike::Bike, theft::Lent};

pub(super) const UNITS: &[Unit] = &[
    unit("whole", "Nothing is broken", |_, _| {}),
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
    unit("engine", "A broken engine", |_, scene| breaks(scene, Part::Engine)),
    unit("chain", "A chain that slips", |_, scene| breaks(scene, Part::Chain)),
    unit("brakes", "Bad brakes", |_, scene| breaks(scene, Part::Brakes)),
    unit("shocks", "Broken springs", |_, scene| breaks(scene, Part::Shocks)),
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
