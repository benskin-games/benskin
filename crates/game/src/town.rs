//! What stands along the streets, as grey boxes: buildings, street lamps, the goods of traders and
//! the holes of the roads. Only what is around the driver exists.

use avian3d::prelude::*;
use benskin_sim::map::{Building, BuildingKind, Pit, StreetLamp};
use benskin_streaming::domain::near::Band;
use bevy::prelude::*;

use crate::{
    bike::Bike,
    ground::{Shape, Streamed, Town},
    hazard::{pothole, puddle},
    lamps, street,
    weather::{self, Water, Wetness},
};

/// How far from the bike something exists, in metres. A house is then 7 pixels high on a phone.
const HERE: Band = Band { enter: 400.0, leave: 440.0 };
/// How far holes exist: nobody meets them sooner.
const HOLES_HERE: Band = Band { enter: 150.0, leave: 180.0 };
/// The most things that appear in one step, so that no frame is late.
const AT_ONCE: usize = 8;

/// A building, as large as its scale.
#[derive(Component)]
pub struct Built(pub BuildingKind);

/// Something that may stand on the map.
enum Thing {
    Building(Building),
    Lamp(StreetLamp),
    Hole(Pit),
}

/// Everything that may stand on the map, and what exists now.
#[derive(Resource, Default)]
struct Things(Vec<(Vec2, Thing, Option<Entity>)>);

/// Lets the town appear around the bike.
pub struct TownPlugin;

impl Plugin for TownPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Things>()
            .add_systems(Startup, list)
            .add_systems(PostStartup, appear.before(weather::fill_puddles))
            .add_systems(FixedPreUpdate, appear);
    }
}

fn list(town: Res<Town>, mut things: ResMut<Things>) {
    let buildings = town.0.buildings().into_iter().map(|building| {
        let (x, z) = building.area.middle();
        (Vec2::new(x, z), Thing::Building(building), None)
    });
    let lamps = town.0.lamps().into_iter().map(|lamp| {
        let (x, z) = lamp.at;
        (Vec2::new(x, z), Thing::Lamp(lamp), None)
    });
    let holes = street::pits(&town.0).into_iter().map(|pit| {
        let (x, z) = pit.at;
        (Vec2::new(x, z), Thing::Hole(pit), None)
    });
    things.0 = buildings.chain(lamps).chain(holes).collect();
}

fn appear(
    mut commands: Commands,
    mut things: ResMut<Things>,
    shape: Res<Shape>,
    wetness: Res<Wetness>,
    bike: Single<&Transform, With<Bike>>,
    mut started: Local<bool>,
) {
    let bike = bike.translation.xz();
    let mut left = if *started { AT_ONCE } else { usize::MAX };
    *started = true;
    for (at, thing, entity) in &mut things.0 {
        let band = if matches!(thing, Thing::Hole(_)) { HOLES_HERE } else { HERE };
        let near = band.is_near(entity.is_some(), at.distance(bike));
        match *entity {
            Some(old) if !near => {
                commands.entity(old).despawn();
                *entity = None;
            }
            None if near && left > 0 => {
                left -= 1;
                *entity = Some(spawn(&mut commands, *at, thing, &shape, wetness.0));
            }
            _ => {}
        }
    }
}

fn spawn(commands: &mut Commands, at: Vec2, thing: &Thing, shape: &Shape, wet: f32) -> Entity {
    let (x, z) = (at.x, at.y);
    match thing {
        Thing::Building(Building { kind, area, height }) => {
            let (width, depth) = area.size();
            let size = Vec3::new(width, *height, depth);
            // The ground goes up and down by less than half a metre.
            let foot = 0.5;
            let place =
                Transform::from_xyz(x, (height - foot) / 2.0, z).with_scale(size + Vec3::Y * foot);
            let body = (RigidBody::Static, Collider::cuboid(1.0, 1.0, 1.0));
            commands.spawn((Name::new("Building"), Built(*kind), Streamed, body, place)).id()
        }
        Thing::Lamp(lamp) => commands.spawn((lamps::street_lamp(lamp, shape), Streamed)).id(),
        Thing::Hole(Pit { water: None, .. }) => {
            let place = Transform::from_xyz(x, shape.0.rim(x, z), z);
            commands.spawn(pothole(x, z)).insert((place, Streamed)).id()
        }
        Thing::Hole(Pit { water: Some(source), .. }) => {
            let hole = street::dip(x, z);
            let water = Water { hole, rim: shape.0.rim(x, z), source: *source };
            let place = water.place(wet);
            commands
                .spawn(puddle(x, z))
                .insert((place, Visibility::default(), water, Streamed))
                .id()
        }
    }
}
