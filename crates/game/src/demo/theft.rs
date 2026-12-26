use avian3d::prelude::Position;
use benskin_sim::{
    parts::{Broken, Part},
    shop::{Item, Kit},
};
use bevy::prelude::*;

use super::{Scene, Unit, ready::is_ready, unit};
use crate::{
    bike::{self, Bike},
    climbing::Climbs,
    ground::Shape,
    on_foot::{self, ChangeSeat, OnFoot},
    theft::Waits,
};

/// Where the driver stands: he sees the bike, and is too far to frighten a thief.
const DRIVER: (f32, f32) = (4.0, 25.0);

pub(super) const UNITS: &[Unit] = &[
    unit("lost", "Nobody helps: the owner lends an old bike", |app, scene| parks(app, scene, 1.0)),
    unit("chase", "A colleague takes the driver along", |app, scene| parks(app, scene, 0.0)),
    unit("padlock", "The thief needs longer", |app, scene| {
        scene.kit = Kit::default().with(Item::Padlock);
        parks(app, scene, 1.0);
    }),
    unit("night", "The bike is broken: press B to end the day here", |_, scene| {
        scene.client = None;
        scene.hour = 21.0;
        scene.money = 3_000;
        scene.broken = Broken::default().with(Part::Wheel).with(Part::Engine);
    }),
];

/// The driver leaves the bike, and a thief comes at once. A low `colleague` brings help.
fn parks(app: &mut App, scene: &mut Scene, colleague: f32) {
    scene.client = None;
    let has_padlock = scene.kit.has(Item::Padlock);
    let walk_away = move |mut commands: Commands,
                          shape: Res<Shape>,
                          bike: Single<Entity, (With<Bike>, With<Waits>)>,
                          mut driver: Single<(&mut Transform, &mut Position), With<OnFoot>>,
                          mut parked: ResMut<Parked>| {
        let (x, z) = DRIVER;
        let at = Vec3::new(x, shape.0.height(x, z) + on_foot::HEIGHT / 2.0, z);
        (driver.0.translation, driver.1.0) = (at, at);
        commands.entity(*bike).insert(Waits::new(has_padlock, 0.0, colleague));
        *parked = Parked::Left;
    };
    app.init_resource::<Parked>().add_systems(
        FixedUpdate,
        (
            get_off.run_if(resource_equals(Parked::Rides).and_then(is_ready)),
            walk_away.run_if(resource_equals(Parked::GetsOff).and_then(is_off)),
        )
            .chain()
            .before(bike::drive),
    );
}

/// Whether he stands beside the bike.
fn is_off(climbers: Query<(), With<Climbs>>) -> bool {
    climbers.is_empty()
}

/// How far the driver is.
#[derive(Resource, Debug, Clone, Copy, Default, PartialEq, Eq)]
enum Parked {
    #[default]
    Rides,
    GetsOff,
    Left,
}

fn get_off(mut seat: MessageWriter<ChangeSeat>, mut parked: ResMut<Parked>) {
    seat.write(ChangeSeat);
    *parked = Parked::GetsOff;
}
