//! What stands along the streets: buildings, street lamps, the goods of traders, vehicles, trees,
//! power poles and the holes of the roads. Only what is around the driver exists. `town_view.rs` shows it.

use avian3d::prelude::*;
use benskin_sim::{
    crash::Obstacle,
    map::{Building, BuildingKind, Lot, Object, ObjectKind, Pit, StreetLamp, Vehicle, VehicleKind},
};
use benskin_streaming::domain::near::Band;
use bevy::prelude::*;

use crate::{
    ground::{self, Shape, Streamed, Town},
    hazard::{pothole, puddle},
    lamps,
    on_foot::Player,
    parts::Obstructs,
    street,
    weather::{self, Water, Wetness},
};

/// How far from the bike something exists, in metres. A house is then 7 pixels high on a phone.
const HERE: Band = Band { enter: 400.0, leave: 440.0 };
/// How far holes exist: nobody meets them sooner.
const HOLES_HERE: Band = Band { enter: 150.0, leave: 180.0 };
/// How far trees, poles and goods exist: they are smaller than a house.
const SMALL_HERE: Band = Band { enter: 220.0, leave: 250.0 };
/// How deep the solid part of a building goes into the ground, which goes up and down by less than
/// that.
const FOOT: f32 = 0.5;
/// The most things that appear in one step, so that no frame is late.
const AT_ONCE: usize = 8;

/// A building. Its origin is on the ground in its middle, and its front looks towards `+z`.
#[derive(Component)]
pub struct Built(pub BuildingKind);

/// Tells a building apart from the others of its kind, so that they need not all look the same.
#[derive(Component)]
pub struct Edition(pub u8);

/// A tree, a pole or a sign. Its origin is its foot, and its front looks towards `+z`.
#[derive(Component)]
pub struct Placed(pub ObjectKind);

/// A vehicle that stands beside the road. Its origin is on the ground in its middle, and its front
/// looks towards `+z`.
#[derive(Component)]
pub struct Parked(pub VehicleKind);

/// Something that may stand on the map.
enum Thing {
    Building(Building),
    Object(Object),
    Vehicle(Vehicle),
    Lamp(StreetLamp),
    Hole(Pit),
}

impl Thing {
    /// How far from the bike it exists.
    fn band(&self) -> Band {
        match self {
            Self::Hole(_) => HOLES_HERE,
            Self::Object(_) | Self::Vehicle(_) => SMALL_HERE,
            Self::Building(it) if it.height < 2.0 => SMALL_HERE,
            Self::Building(_) | Self::Lamp(_) => HERE,
        }
    }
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
            .add_systems(
                PostStartup,
                appear.after(ground::load_around_the_bike).before(weather::fill_puddles),
            )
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
    let objects =
        town.0.objects().into_iter().map(|it| (Vec2::from(it.at), Thing::Object(it), None));
    let vehicles = town
        .0
        .vehicles()
        .into_iter()
        .map(|it| (Vec2::from(it.area.middle()), Thing::Vehicle(it), None));
    let holes = street::pits(&town.0).into_iter().map(|pit| {
        let (x, z) = pit.at;
        (Vec2::new(x, z), Thing::Hole(pit), None)
    });
    things.0 = buildings.chain(lamps).chain(objects).chain(vehicles).chain(holes).collect();
}

fn appear(
    mut commands: Commands,
    mut things: ResMut<Things>,
    (shape, town): (Res<Shape>, Res<Town>),
    wetness: Res<Wetness>,
    player: Player,
    mut started: Local<bool>,
) {
    let player = player.place().translation.xz();
    let mut left = if *started { AT_ONCE } else { usize::MAX };
    *started = true;
    for (at, thing, entity) in &mut things.0 {
        let near = thing.band().is_near(entity.is_some(), at.distance(player));
        match *entity {
            Some(old) if !near => {
                commands.entity(old).despawn();
                *entity = None;
            }
            None if near && left > 0 => {
                left -= 1;
                *entity = Some(spawn(&mut commands, *at, thing, (&shape, &town), wetness.0));
            }
            _ => {}
        }
    }
}

fn spawn(
    commands: &mut Commands,
    at: Vec2,
    thing: &Thing,
    (shape, town): (&Shape, &Town),
    wet: f32,
) -> Entity {
    let (x, z) = (at.x, at.y);
    match thing {
        Thing::Building(Building { kind, area, height, towards, variant }) => {
            let (width, depth, _) = kind.size();
            let solid = Collider::cuboid(width, height + FOOT, depth);
            let middle = Vec3::Y * (height - FOOT) / 2.0;
            // The stalls, tables and goods of the traders give way. A shop does not.
            let obstacle = match kind {
                BuildingKind::Stall
                | BuildingKind::Goods
                | BuildingKind::Terrace
                | BuildingKind::Display => Obstacle::Wood,
                _ => Obstacle::Wall,
            };
            commands
                .spawn((
                    Name::new("Building"),
                    Built(*kind),
                    Obstructs(obstacle),
                    Edition(*variant),
                    Streamed,
                    RigidBody::Static,
                    Collider::compound(vec![(middle, Quat::IDENTITY, solid)]),
                    place_of(area, *towards, shape),
                ))
                .id()
        }
        Thing::Object(Object { kind, towards, .. }) => {
            let place = foot_of(at, *towards, shape);
            let mut object =
                commands.spawn((Name::new("Street object"), Placed(*kind), Streamed, place));
            if let Some((half, deep, height)) = kind.trunk() {
                let trunk = Collider::cuboid(2.0 * half, height + FOOT, 2.0 * deep);
                let middle = Vec3::Y * (height - FOOT) / 2.0;
                object.insert((
                    RigidBody::Static,
                    Collider::compound(vec![(middle, Quat::IDENTITY, trunk)]),
                ));
            }
            object.id()
        }
        Thing::Vehicle(Vehicle { kind, area, towards, variant }) => {
            let (length, width, height) = kind.size();
            let solid = Collider::cuboid(width, height + FOOT, length);
            let middle = Vec3::Y * (height - FOOT) / 2.0;
            commands
                .spawn((
                    Name::new("Vehicle"),
                    Parked(*kind),
                    Edition(*variant),
                    Obstructs(Obstacle::Vehicle),
                    Streamed,
                    RigidBody::Static,
                    Collider::compound(vec![(middle, Quat::IDENTITY, solid)]),
                    place_of(area, *towards, shape),
                ))
                .id()
        }
        Thing::Lamp(lamp) => commands.spawn((lamps::street_lamp(lamp, shape), Streamed)).id(),
        Thing::Hole(Pit { water: None, .. }) => {
            let place = Transform::from_xyz(x, shape.0.rim(x, z), z);
            commands.spawn(pothole(x, z)).insert((place, Streamed)).id()
        }
        Thing::Hole(Pit { water: Some(source), .. }) => {
            let hole = street::dip(x, z);
            let drinks = town.0.soils().drinks(x, z);
            let water = Water { hole, rim: shape.0.rim(x, z), source: *source, drinks };
            let place = water.place(wet);
            commands
                .spawn(puddle(x, z))
                .insert((place, Visibility::default(), water, Streamed))
                .id()
        }
    }
}

/// Where a building stands: no corner of it hangs in the air.
pub(crate) fn place_of(area: &Lot, towards: (f32, f32), shape: &Shape) -> Transform {
    let (x, z) = area.middle();
    let corners = area.corners().into_iter().map(|(x, z)| shape.0.height(x, z));
    let height = corners.fold(shape.0.height(x, z), f32::min);
    Transform::from_xyz(x, height, z).with_rotation(facing(towards))
}

/// Where something with one foot stands.
pub(crate) fn foot_of(at: Vec2, towards: (f32, f32), shape: &Shape) -> Transform {
    Transform::from_xyz(at.x, shape.0.height(at.x, at.y), at.y).with_rotation(facing(towards))
}

/// The turn after which the front, at `+z`, looks this way.
fn facing((x, z): (f32, f32)) -> Quat {
    Quat::from_rotation_y(f32::atan2(x, z))
}
