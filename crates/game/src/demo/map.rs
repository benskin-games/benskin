//! The large map of the country, for drivers who have seen more or less of it.

use benskin_sim::{
    known::RIDDEN_EVERY,
    map::{Map, Street},
    region::{Region, Texts},
};
use bevy::{
    input::{
        ButtonState,
        keyboard::{Key, KeyboardInput},
    },
    prelude::*,
    window::PrimaryWindow,
};

use super::{AfterTheScene, Stage, Unit, ready::is_ready, scene::Scene, unit};
use crate::{mini_map::trial, street};

/// The map opens in this frame, and moves in the other one, because it always opens at the driver.
const FRAMES: [u32; 2] = [1, 4];

pub(super) const UNITS: &[Unit] = &[
    unit("start", "The large map after the first rides", |app, scene| {
        opens(app, scene, 0.4, Vec2::ZERO, &[Region::LargeTown], 0.03);
    }),
    unit(
        "travelled",
        "The country, for a driver who went to two towns and a village",
        |app, scene| {
            use Region::{FirstRoad, ForestVillage, LargeTown, MountainTown};
            let been = &[LargeTown, FirstRoad, MountainTown, ForestVillage];
            opens(app, scene, 0.17, Vec2::new(2_000.0, -1_200.0), been, 0.6);
        },
    ),
    unit("gate", "Where the first road leaves Big Wata, on the large map", |app, scene| {
        let been = &[Region::LargeTown, Region::FirstRoad];
        opens(app, scene, 0.8, Vec2::new(1_185.0, -1_010.0), been, 1.0);
    }),
    unit("everything", "The country, for a driver who went everywhere", |app, scene| {
        opens(app, scene, 0.13, Vec2::new(2_900.0, -1_300.0), &Region::ALL, 1.0);
    }),
];

/// What the demo shows, and the frame that it is in.
#[derive(Resource)]
struct Opens {
    scale: f32,
    at: Vec2,
    been: &'static [Region],
    share: f32,
    frame: u32,
}

fn opens(
    app: &mut App,
    scene: &mut Scene,
    scale: f32,
    at: Vec2,
    been: &'static [Region],
    share: f32,
) {
    scene.client = None;
    app.insert_resource(Opens { scale, at, been, share, frame: 0 })
        .add_systems(Stage, ride_there.in_set(AfterTheScene))
        .add_systems(PreUpdate, open.run_if(is_ready));
}

/// The driver rode along the first streets of each of these maps, this share of them.
fn ride_there(world: &mut World) {
    let opens = world.resource::<Opens>();
    let texts = opens.been.iter().fold(Texts::default(), |texts, region| {
        let map = Map::of(*region, street::SEED);
        let count = (map.streets.len() as f32 * opens.share) as usize;
        texts.with(*region, &map.streets[..count].iter().map(rode).collect::<String>())
    });
    trial::learn(world, &texts.to_text());
}

/// What the game keeps about a street that he rode from end to end.
fn rode(road: &Street) -> String {
    let ((x, z), (to_x, to_z)) = (road.from, road.to);
    let points = (0..=(road.length() / RIDDEN_EVERY) as u16).map(|step| {
        let (x, z) = road.point(f32::from(step) * RIDDEN_EVERY, 0.0);
        format!(
            "ridden {} {}
",
            x.round(),
            z.round()
        )
    });
    std::iter::once(format!(
        "shortcut {x} {z} {to_x} {to_z}
"
    ))
    .chain(points)
    .collect()
}

fn open(world: &mut World) {
    let mut opens = world.resource_mut::<Opens>();
    opens.frame += 1;
    let (frame, scale, at) = (opens.frame, opens.scale, opens.at);
    if frame == FRAMES[0] {
        let windows = world.query_filtered::<Entity, With<PrimaryWindow>>().single(world);
        let Ok(window) = windows else { return };
        world.write_message(KeyboardInput {
            key_code: KeyCode::KeyM,
            logical_key: Key::Character("m".into()),
            state: ButtonState::Pressed,
            text: None,
            repeat: false,
            window,
        });
    } else if frame == FRAMES[1] {
        trial::look(world, scale, at);
    }
}
