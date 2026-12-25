//! What stands along the streets: buildings, street lamps, the goods of traders, vehicles, trees,
//! power poles and the holes of the roads. Only what is around the driver exists. `town_view.rs` shows it.

mod arena;
mod hospital;

use avian3d::prelude::*;
use benskin_sim::{
    breakage::{gives_way, is_loose},
    clutter::{Clutter, Kept, clutter},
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
    power::PoleNumber,
    quality::{self, QualityChoice},
    standing, street,
    travel::{MapStage, OnEachMap},
    wares::{self, CONE},
    weather::{self, DaysBefore, Water, Wetness},
};

/// How far from the bike something exists, in metres. A house is then 7 pixels high on a phone.
const HERE: Band = Band { enter: 400.0, leave: 440.0 };
/// How far holes exist, in metres. The water of a puddle comes with it: the best level shows the dip under it
/// from 200 metres.
const HOLES_HERE: Band = Band { enter: 220.0, leave: 250.0 };
/// How far trees, poles and goods exist: they are smaller than a house.
const SMALL_HERE: Band = Band { enter: 220.0, leave: 250.0 };
/// How far what people keep beside their houses exists.
const KEPT_HERE: Band = Band { enter: 90.0, leave: 100.0 };
/// How deep the solid part of a building goes into the ground, which goes up and down by less than
/// that.
const FOOT: f32 = 0.5;
/// What is solid at the gate of the bus station: the middle and the width of its left pillar, and of
/// its right one together with the booth and the mast.
const GATE: [(f32, f32); 2] = [(-7.1, 1.4), (4.2, 5.6)];
/// The two sides of the gate tower of a market: how far their middles are from that of the tower, and
/// the width and the depth of each. Its roof is wider.
const MARKET_GATE: [f32; 2] = [-2.6, 2.6];
const MARKET_TOWER: Vec2 = Vec2::new(1.8, 4.8);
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

/// What people keep beside their house. Its origin is on the ground in its middle, and its front
/// looks towards `+z`. The light levels leave it out, so nobody hits what they cannot see.
#[derive(Component)]
pub struct Beside(pub Clutter);

/// Something that may stand on the map.
enum Thing {
    Building(Building),
    Object(Object),
    /// A power pole, with its number.
    Pole(Object, PoleNumber),
    Vehicle(Vehicle),
    Lamp(StreetLamp),
    Hole(Pit),
    Kept(Kept),
}

impl Thing {
    /// How far from the bike it exists.
    fn band(&self) -> Band {
        match self {
            Self::Hole(_) => HOLES_HERE,
            Self::Kept(_) => KEPT_HERE,
            Self::Object(_) | Self::Pole(..) | Self::Vehicle(_) => SMALL_HERE,
            Self::Building(it) if it.height < 2.0 => SMALL_HERE,
            Self::Building(_) | Self::Lamp(_) => HERE,
        }
    }
}

/// Everything that may stand on the map, and what exists now.
#[derive(Resource, Default)]
pub(crate) struct Things {
    all: Vec<(Vec2, Thing, Option<Entity>)>,
    /// What a bike broke today.
    broken: Vec<(Vec2, Thing)>,
    /// Whether the player already sees the map. Then only a few things appear in each step.
    started: bool,
}

impl Things {
    /// Takes something off the map until the next day. Says whether it was there.
    pub(crate) fn lose(&mut self, entity: Entity) -> bool {
        let Some(number) = self.all.iter().position(|it| it.2 == Some(entity)) else {
            return false;
        };
        let (at, thing, _) = self.all.swap_remove(number);
        self.broken.push((at, thing));
        true
    }

    /// The ground of everything solid that stands this near to a place.
    pub(crate) fn solids_near(&self, near: Vec2, reach: f32) -> impl Iterator<Item = Lot> {
        let here = self.all.iter().filter(move |(at, ..)| at.distance(near) < reach);
        here.filter_map(|(at, thing, _)| match thing {
            Thing::Building(it) => Some(it.area),
            Thing::Object(it) | Thing::Pole(it, _) => it.solid(),
            Thing::Vehicle(it) => Some(it.area),
            Thing::Lamp(it) => Some(Lot::around((*at).into(), (0.2, 0.2), it.towards)),
            Thing::Kept(it) => it.kind.is_solid().then_some(it.area),
            Thing::Hole(_) => None,
        })
    }

    /// Where the things stood that a bike broke today.
    pub(crate) fn broken(&self) -> impl Iterator<Item = &Lot> {
        self.broken.iter().filter_map(|(_, thing)| match thing {
            Thing::Building(it) => Some(&it.area),
            _ => None,
        })
    }
}

/// The traders put everything back overnight.
fn put_back(mut things: ResMut<Things>) {
    let back = std::mem::take(&mut things.broken);
    things.all.extend(back.into_iter().map(|(at, thing)| (at, thing, None)));
}

/// Lets the town appear around the bike.
pub struct TownPlugin;

impl Plugin for TownPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Things>()
            .on_each_map(MapStage::Now, || list)
            .on_each_map(MapStage::After, || {
                appear.after(ground::load_around_the_bike).before(weather::fill_puddles)
            })
            .add_systems(
                FixedPreUpdate,
                (put_back.run_if(resource_exists_and_changed::<DaysBefore>), appear).chain(),
            );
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
    let mut poles = (0..).map(PoleNumber);
    let objects = town.0.objects().into_iter().map(|it| {
        let pole = (it.kind == ObjectKind::PowerPole).then(|| poles.next()).flatten();
        let thing = pole.map_or(Thing::Object(it), |pole| Thing::Pole(it, pole));
        (Vec2::from(it.at), thing, None)
    });
    let vehicles = town
        .0
        .vehicles()
        .into_iter()
        .map(|it| (Vec2::from(it.area.middle()), Thing::Vehicle(it), None));
    let holes = street::pits(&town.0).into_iter().map(|pit| {
        let (x, z) = pit.at;
        (Vec2::new(x, z), Thing::Hole(pit), None)
    });
    let kept = clutter(&town.0)
        .into_iter()
        .map(|it| (Vec2::from(it.area.middle()), Thing::Kept(it), None));
    let all = buildings.chain(lamps).chain(objects).chain(vehicles).chain(holes).chain(kept);
    *things = Things { all: all.collect(), ..default() };
}

fn appear(
    mut commands: Commands,
    mut things: ResMut<Things>,
    (shape, town): (Res<Shape>, Res<Town>),
    wetness: Res<Wetness>,
    choice: Option<Res<QualityChoice>>,
    player: Player,
) {
    let player = player.place().translation.xz();
    let is_light = quality::now(choice).is_light();
    let started = std::mem::replace(&mut things.started, true);
    let mut left = if started { AT_ONCE } else { usize::MAX };
    for (at, thing, entity) in &mut things.all {
        let near = thing.band().is_near(entity.is_some(), at.distance(player))
            && !(is_light && matches!(thing, Thing::Kept(_)));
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
        Thing::Building(it) => {
            let Building { kind, height, variant, .. } = it;
            let (width, depth, _) = kind.size();
            let solid = |x: f32, width: f32| {
                let middle = Vec3::new(x, (height - FOOT) / 2.0, 0.0);
                (middle, Quat::IDENTITY, Collider::cuboid(width, height + FOOT, depth))
            };
            // The way through the gate stays free.
            let solids = match kind {
                BuildingKind::Veranda => veranda(),
                BuildingKind::StadiumGate => arena::gate(),
                BuildingKind::Goal => arena::goal(),
                BuildingKind::Floodlight => arena::mast(),
                BuildingKind::Hospital => hospital::main_block(),
                BuildingKind::Emergency => hospital::emergency(),
                BuildingKind::HospitalGate => hospital::gate(),
                BuildingKind::Walkway => hospital::walkway(),
                BuildingKind::LyceeGate => hospital::lycee_gate(),
                BuildingKind::FlagMast => hospital::flag_mast(),
                BuildingKind::StationGate => GATE.map(|(x, width)| solid(x, width)).to_vec(),
                BuildingKind::MarketGate => MARKET_GATE
                    .map(|x| {
                        let middle = Vec3::new(x, (height - FOOT) / 2.0, 0.0);
                        let size = Vec3::new(MARKET_TOWER.x, height + FOOT, MARKET_TOWER.y);
                        (middle, Quat::IDENTITY, Collider::cuboid(size.x, size.y, size.z))
                    })
                    .to_vec(),
                _ => vec![solid(0.0, width)],
            };
            // The stalls, tables and goods of the traders give way. A shop does not.
            let is_wood = gives_way(*kind);
            let obstacle = if is_wood { Obstacle::Wood } else { Obstacle::Wall };
            let mut building = commands.spawn(Name::new("Building"));
            if is_wood {
                // For `wares`. The physics asks for it as soon as the collider is there.
                building.insert(CollisionEventsEnabled);
            }
            building.insert((
                Built(*kind),
                Obstructs(obstacle),
                Edition(*variant),
                Streamed,
                RigidBody::Static,
                Collider::compound(solids),
                standing::building(it, shape),
            ));
            building.id()
        }
        Thing::Pole(object, number) => {
            let pole = spawn(commands, at, &Thing::Object(*object), (shape, town), wet);
            commands.entity(pole).insert(*number);
            pole
        }
        Thing::Object(it) => {
            let (kind, place) = (&it.kind, standing::object(it, shape));
            let mut object =
                commands.spawn((Name::new("Street object"), Placed(*kind), Streamed, place));
            if is_loose(*kind) || *kind == ObjectKind::PowerPole {
                // The physics asks for it as soon as the collider is there.
                object.insert(CollisionEventsEnabled);
            }
            if is_loose(*kind) {
                if kind.trunk().is_some() {
                    object.insert(Obstructs(Obstacle::Wood));
                } else {
                    // The bike goes on as if it was not there.
                    let size = wares::size_of(CONE);
                    let shape = Collider::cuboid(size.x, size.y, size.z);
                    let middle = Vec3::Y * size.y / 2.0;
                    object.insert((
                        RigidBody::Static,
                        Sensor,
                        Collider::compound(vec![(middle, Quat::IDENTITY, shape)]),
                    ));
                }
            }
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
        Thing::Vehicle(it) => {
            let Vehicle { kind, variant, .. } = it;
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
                    standing::vehicle(it, shape),
                ))
                .id()
        }
        Thing::Kept(Kept { kind, area, towards }) => {
            let (width, depth, height) = kind.size();
            let place = standing::low(area, *towards, shape);
            let mut kept = commands.spawn((Name::new("Clutter"), Beside(*kind), Streamed, place));
            if kind.is_solid() {
                let solid = Collider::cuboid(width, height + FOOT, depth);
                let middle = Vec3::Y * (height - FOOT) / 2.0;
                kept.insert((
                    Obstructs(Obstacle::Wood),
                    RigidBody::Static,
                    Collider::compound(vec![(middle, Quat::IDENTITY, solid)]),
                ));
            }
            kept.id()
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

/// The walls, the floor, the ramps and the posts of the house with a veranda, where the model has
/// them. A bike goes up one ramp, along the wall behind the posts, and down the other ramp.
fn veranda() -> Vec<(Vec3, Quat, Collider)> {
    /// Half the length of the house, and where its front wall and the edge of its floor are.
    const HOUSE: (f32, f32, f32) = (5.0, 1.3, 3.87);
    const FLOOR: f32 = 0.16;
    /// Where the ramps end.
    const RAMP: f32 = 6.1;
    const POSTS: ([f32; 4], f32, f32) = ([-4.85, -1.62, 1.62, 4.85], 3.73, 0.26);
    let boxed = |low: Vec3, high: Vec3| {
        let size = high - low;
        ((low + high) / 2.0, Quat::IDENTITY, Collider::cuboid(size.x, size.y, size.z))
    };
    let (half, wall, edge) = HOUSE;
    let mut parts = vec![
        boxed(Vec3::new(-half, -FOOT, -3.82), Vec3::new(half, 4.0, wall)),
        boxed(Vec3::new(-half, -FOOT, wall), Vec3::new(half, FLOOR, edge)),
    ];
    parts.extend(POSTS.0.map(|x| {
        let (z, thick) = (POSTS.1, POSTS.2 / 2.0);
        boxed(Vec3::new(x - thick, 0.0, z - thick), Vec3::new(x + thick, 2.6, z + thick))
    }));
    for side in [-1.0, 1.0] {
        let corners = [wall, edge].into_iter().flat_map(|z| {
            [(half, FLOOR), (half, -FOOT), (RAMP, -FOOT), (RAMP, 0.0)]
                .map(|(x, y)| Vec3::new(side * x, y, z))
        });
        let ramp = Collider::convex_hull(&corners.collect::<Vec<_>>());
        parts.extend(ramp.map(|ramp| (Vec3::ZERO, Quat::IDENTITY, ramp)));
    }
    parts
}
