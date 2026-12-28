//! What stands along the streets: buildings, street lamps, the goods of traders, vehicles, trees,
//! power poles and the holes of the roads. Only what is around the driver exists. `town_view.rs` shows it.

mod arena;
mod campus;
mod over;
mod quarry;

use avian3d::prelude::*;
use benskin_sim::{
    breakage::{gives_way, is_loose},
    clutter::{Clutter, Kept, clutter},
    crash::Obstacle,
    hazard::Source,
    map::{Building, BuildingKind, Lot, Object, ObjectKind, Pit, StreetLamp, Vehicle, VehicleKind},
    soil::Soils,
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
    travel::{MakesAhead, MapStage, OfAMap, OnEachMap, RidesOver, ThisMap, rides_over},
    wares::{self, CONE},
    weather::{self, DaysBefore, Water, Wetness},
};

pub(crate) mod solids;

/// How far from the bike a house exists at least, in metres. It is then 7 pixels high on a phone.
pub(crate) const HOUSES_EXIST: f32 = 400.0;
const HERE: Band = Band { enter: HOUSES_EXIST, leave: 440.0 };
/// How far holes exist, with the water of a puddle: the best level shows the dip under it from 200 metres.
const HOLES_HERE: Band = Band { enter: 220.0, leave: 250.0 };
/// How far trees, poles and goods exist: they are smaller than a house. Like all below, that is farther
/// than anybody sees them (`Look::last_seen`), or they would appear in front of the player.
const SMALL_HERE: Band = Band { enter: 260.0, leave: 290.0 };
/// How far what people keep beside their houses exists.
const KEPT_HERE: Band = Band { enter: 140.0, leave: 155.0 };
/// How deep the solid part of a building goes into the ground, which goes up and down by less than
/// that.
const FOOT: f32 = 0.5;
/// The most things that appear in one step, the nearest first, so that no frame is late.
const AT_ONCE: usize = 8;
/// The game looks again for what is near after the player moved this far, in metres.
const AGAIN: f32 = 1.0;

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
/// looks towards `+z`. The light levels leave out what [`is_scenery`] names, so nobody hits what they
/// cannot see.
#[derive(Component)]
pub struct Beside(pub Clutter);

/// Whether this is only there for the eye. The player pays at the water of a washer, so that stands
/// there on every level. So does a boat, which is as large as a house.
pub(crate) fn is_scenery(kind: Clutter) -> bool {
    kind != Clutter::Wash && !kind.is_boat()
}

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
            Self::Kept(it) if !it.kind.gives_way() && !it.kind.is_boat() => KEPT_HERE,
            Self::Kept(_) | Self::Object(_) | Self::Pole(..) | Self::Vehicle(_) => SMALL_HERE,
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
    /// Where the player was when everything near was there, and whether on the lowest level.
    pub(crate) complete: Option<(Vec2, bool)>,
}

impl Things {
    /// A town that has nothing but this building.
    #[cfg(test)]
    pub(crate) fn only(building: Building) -> Self {
        let at = building.area.middle().into();
        Self { all: vec![(at, Thing::Building(building), None)], ..default() }
    }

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
    things.complete = None;
    things.all.extend(back.into_iter().map(|(at, thing)| (at, thing, None)));
}

/// Lets the town appear around the bike.
pub struct TownPlugin;

impl Plugin for TownPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Things>()
            .makes_ahead::<All>()
            .add_systems(RidesOver, over::go_on)
            .on_each_map(MapStage::Now, || list.run_if(not(rides_over)))
            .on_each_map(MapStage::After, || {
                appear.after(ground::load_around_the_bike).before(weather::fill_puddles)
            })
            .add_systems(
                FixedPreUpdate,
                (put_back.run_if(resource_exists_and_changed::<DaysBefore>), appear).chain(),
            );
    }
}

/// All things of a map, none of which is there yet.
struct All(Vec<(Vec2, Thing, Option<Entity>)>);

impl OfAMap for All {
    fn of(town: &Town, _: &Shape) -> Self {
        let shown = town.0.shown();
        let buildings = shown.buildings().into_iter().map(|building| {
            let (x, z) = building.area.middle();
            (Vec2::new(x, z), Thing::Building(building), None)
        });
        let lamps = shown.lamps().into_iter().map(|lamp| {
            let (x, z) = lamp.at;
            (Vec2::new(x, z), Thing::Lamp(lamp), None)
        });
        // The network has them in the same order.
        let mut poles = (0..).map(PoleNumber);
        let objects = shown.objects().into_iter().map(|it| {
            let pole = (it.kind == ObjectKind::PowerPole).then(|| poles.next()).flatten();
            let thing = pole.map_or(Thing::Object(it), |pole| Thing::Pole(it, pole));
            (Vec2::from(it.at), thing, None)
        });
        let vehicles = shown
            .vehicles()
            .into_iter()
            .map(|it| (Vec2::from(it.area.middle()), Thing::Vehicle(it), None));
        let holes = street::pits(shown).into_iter().map(|pit| {
            let (x, z) = pit.at;
            (Vec2::new(x, z), Thing::Hole(pit), None)
        });
        let kept = clutter(shown)
            .into_iter()
            .map(|it| (Vec2::from(it.area.middle()), Thing::Kept(it), None));
        let all = buildings.chain(lamps).chain(objects).chain(vehicles).chain(holes).chain(kept);
        Self(all.collect())
    }
}

/// The water in a hole of the road.
fn water_at(Vec2 { x, y: z }: Vec2, source: Source, shape: &Shape, soils: &Soils) -> Water {
    Water { hole: street::dip(x, z), rim: shape.0.rim(x, z), source, drinks: soils.drinks(x, z) }
}

fn list(map: ThisMap, mut things: ResMut<Things>) {
    let All(all) = map.part();
    // A player who comes from another map gets the first things in the dark, and the others while
    // they ride: all at once would hold a frame back.
    *things = Things { all, started: things.started, ..default() };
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
    let is_complete = |(at, light): (Vec2, bool)| light == is_light && at.distance(player) < AGAIN;
    if things.complete.is_some_and(is_complete) {
        return;
    }
    let started = std::mem::replace(&mut things.started, true);
    let mut missing = Vec::new();
    for (number, (at, thing, entity)) in things.all.iter_mut().enumerate() {
        let near = thing.band().is_near(entity.is_some(), at.distance(player))
            && !(is_light && matches!(thing, Thing::Kept(it) if is_scenery(it.kind)));
        match *entity {
            Some(old) if !near => {
                commands.entity(old).despawn();
                *entity = None;
            }
            None if near => missing.push((at.distance_squared(player), number)),
            _ => {}
        }
    }
    let waits = started && missing.len() > AT_ONCE;
    things.complete = (!waits).then_some((player, is_light));
    if waits {
        missing.select_nth_unstable_by(AT_ONCE, |one, other| one.0.total_cmp(&other.0));
        missing.truncate(AT_ONCE);
    }
    for (_, number) in missing {
        let (at, thing, entity) = &mut things.all[number];
        *entity = Some(spawn(&mut commands, *at, thing, (&shape, &town), wetness.0));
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
                Collider::compound(solids::of(*kind, *variant, *height)),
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
        Thing::Kept(it) => {
            let kind = &it.kind;
            let (width, depth, height) = kind.size();
            let place = standing::kept(it, shape);
            let mut kept = commands.spawn((Name::new("Clutter"), Beside(*kind), Streamed, place));
            if kind.gives_way() {
                // For `wares`. The physics asks for it as soon as the collider is there.
                kept.insert(CollisionEventsEnabled);
            }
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
            let water = water_at(at, *source, shape, &town.0.shown().soils());
            let place = water.place(wet);
            commands
                .spawn(puddle(x, z))
                .insert((place, Visibility::default(), water, Streamed))
                .id()
        }
    }
}
