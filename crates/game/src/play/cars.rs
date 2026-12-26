//! A taxi, a minibus and a car that drive slowly on the main roads. Their rule is in
//! `benskin_sim::cars`.
//!
//! They are not in `SimulationPlugin`: without this plugin, every vehicle stands still.

use avian3d::prelude::*;
use benskin_sim::{
    cars::{
        self as rule, BESIDE, Crosses, DRIVES, Driver, InFront, LOST, Lane, SEES, bend, gives_way,
        stops_for,
    },
    crash::Obstacle,
    crossing as people,
    map::VehicleKind,
};
use bevy::prelude::*;

use crate::{
    bike::{self, Bike, Motorbike},
    bumps,
    crossing::{self, Crosser, Crossing},
    footing::Footing,
    ground::{Ground, Shape, Town},
    hazard::Goat,
    headlamp::HeadlampSwitch,
    noise::{Hears, careful_for},
    parts::Obstructs,
    seeds::{Behaviour, Dice, Seeds},
    standing,
    travel::{MakesAhead, MapStage, OfAMap, OnEachMap, ThisMap},
};

/// The feeler in front of a car: how high above the road it starts, how high it is and how long, in
/// metres. It passes over the bumps of the road.
const FEELER: (f32, f32, f32) = (0.45, 0.9, 0.2);
/// Someone further than this from the middle of the main street is on another street, in metres.
const ON_THE_STREET: f32 = 5.0;

/// A player who moved further than this in one step is suddenly somewhere else, in metres.
const JUMPED: f32 = 30.0;
/// So many steps are enough to fill a street. One car comes in each.
const FILLS: u8 = 100;

/// The eye of the player and the middle of a car, above the road, in metres.
const EYE: f32 = 4.0;
const MIDDLE: f32 = 1.0;
/// For so many steps, a car looks for a place that something hides. Then it takes one far away.
const LOOKS_FOR: u8 = 64;

/// How many cars drive.
#[derive(Resource, Debug, Clone, Copy, PartialEq, Eq)]
pub struct Cars {
    /// The same seed always gives the same cars.
    pub seed: u64,
    /// How many at a time.
    pub count: u8,
}

impl Default for Cars {
    fn default() -> Self {
        Self { seed: 237, count: 6 }
    }
}

/// A car that drives. Its origin is on the road under its middle, and its front looks towards
/// `+z`.
#[derive(Component, Debug)]
#[require(HeadlampSwitch, Visibility)]
pub struct Car {
    kind: VehicleKind,
    driver: Driver,
    /// Where it drives. `None` while it waits out of sight for its next way.
    lane: Option<Lane>,
}

impl Car {
    /// What it is.
    #[must_use]
    pub fn kind(&self) -> VehicleKind {
        self.kind
    }

    /// How fast it goes, in metres per second.
    #[must_use]
    pub fn speed(&self) -> f32 {
        self.driver.speed()
    }

    /// Whether it is on a road now.
    #[must_use]
    pub fn is_here(&self) -> bool {
        self.lane.is_some()
    }

    /// Half its width and half its length.
    pub(crate) fn half(&self) -> Vec2 {
        let (length, width, _) = self.kind.size();
        Vec2::new(width, length) / 2.0
    }
}

/// The height of what a car drives on: the road, or a speed bump on it.
pub(crate) fn road(shape: &Shape, town: &Town, at: (f32, f32)) -> f32 {
    shape.0.height(at.0, at.1) + bumps::above_the_road(&town.0.bumps, at)
}

/// A car on its lane at this place along it, with its tyres on the road or on a speed bump.
fn place_on(kind: VehicleKind, lane: &Lane, along: f32, shape: &Shape, town: &Town) -> Transform {
    let at = lane.at(along);
    standing::on_its_tyres(kind, at, lane.ahead(along), |at| road(shape, town, at))
}

/// Lets some cars drive on the main roads.
pub struct CarsPlugin;

impl Plugin for CarsPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Cars>()
            .init_resource::<Seeds>()
            .makes_ahead::<Lanes>()
            .on_each_map(MapStage::After, || spawn)
            .add_systems(
                FixedUpdate,
                (count_again.run_if(resource_changed::<Cars>), come_and_go, drive)
                    .chain()
                    .after(crossing::cross)
                    .before(bike::drive),
            );
    }
}

/// Where cars may drive.
#[derive(Resource, Default)]
struct Lanes {
    all: Vec<Lane>,
    /// Where another road crosses the main street.
    crossings: Vec<(f32, f32)>,
    /// The dice that choose a lane.
    dice: Dice,
    /// Where the player was in the last step.
    player: Option<Vec2>,
    /// For so many steps still, the street fills with cars, because the player is suddenly there.
    fills: u8,
    /// For so many steps, no place was hidden.
    looked: u8,
}

impl OfAMap for Lanes {
    fn of(town: &Town, _: &Shape) -> Self {
        Self {
            all: rule::lanes(&town.0),
            crossings: town.0.crossings().into_iter().filter(|it| it.0 == 0.0).collect(),
            ..Self::default()
        }
    }
}

fn spawn(mut commands: Commands, cars: Res<Cars>, map: ThisMap) {
    commands.insert_resource(map.part::<Lanes>());
    bring(&mut commands, 0..cars.count);
}

/// The player chose another level: more cars come, or the last ones go.
fn count_again(mut commands: Commands, cars: Res<Cars>, there: Query<Entity, With<Car>>) {
    let known = there.iter().count();
    if known < cars.count.into() {
        bring(&mut commands, known as u8..cars.count);
    }
    for car in there.iter().skip(cars.count.into()) {
        commands.entity(car).despawn();
    }
}

fn bring(commands: &mut Commands, numbers: std::ops::Range<u8>) {
    for number in numbers {
        let kind = DRIVES[usize::from(number) % DRIVES.len()];
        let (length, width, height) = kind.size();
        // Its foot is above the road, or it would push the ground.
        let solid = Collider::cuboid(width, height - 0.2, length);
        let middle = Vec3::Y * (height + 0.2) / 2.0;
        commands.spawn((
            Name::new("Car"),
            Car { kind, driver: Driver::default(), lane: None },
            Obstructs(Obstacle::Vehicle),
            Transform::default(),
            Visibility::Hidden,
            RigidBody::Kinematic,
            ColliderDisabled,
            Collider::compound(vec![(middle, Quat::IDENTITY, solid)]),
        ));
    }
}

/// Puts a car on a lane.
pub fn put(car: &mut EntityWorldMut, lane: Lane, along: f32) {
    let driver = car.world_scope(|world| {
        let quality = world.resource::<Town>().0.quality(lane.at(along).0, lane.at(along).1);
        Driver::on_the_way(quality)
    });
    let Some(kind) = car.get::<Car>().map(Car::kind) else { return };
    let place = car.world_scope(|world| {
        place_on(kind, &lane, along, world.resource::<Shape>(), world.resource::<Town>())
    });
    if let Some(mut it) = car.get_mut::<Car>() {
        (it.lane, it.driver) = (Some(lane), driver);
    }
    car.insert((place, Visibility::Inherited)).remove::<ColliderDisabled>();
}

/// What hides a car from the player: anything that stands still.
type Hides = (With<RigidBody>, Without<Car>, Without<Motorbike>, Without<Crosser>, Without<Sensor>);

/// A car that the player left behind goes away, and comes back somewhere else. The player sees neither.
fn come_and_go(
    mut commands: Commands,
    (space, hides): (SpatialQuery, Query<&RigidBody, Hides>),
    (cars_of_the_game, seeds, shape): (Res<Cars>, Res<Seeds>, Res<Shape>),
    mut lanes: ResMut<Lanes>,
    player: Single<&Transform, (With<Bike>, Without<Car>)>,
    mut cars: Query<(Entity, &mut Car, &Transform, &mut LinearVelocity)>,
) {
    let eye = player.translation + Vec3::Y * EYE;
    let player = player.translation.xz();
    let is_hidden = |at: Vec3| {
        let way = at + Vec3::Y * MIDDLE - eye;
        let stands = |it: Entity| hides.get(it).is_ok_and(RigidBody::is_static);
        let filter = SpatialQueryFilter::default();
        Dir3::new(way).is_ok_and(|to| {
            space.cast_ray_predicate(eye, to, way.length(), true, &filter, &stands).is_some()
        })
    };
    if lanes.player.replace(player).is_none_or(|last| last.distance(player) > JUMPED) {
        lanes.fills = FILLS;
    }
    lanes.fills = lanes.fills.saturating_sub(1);
    let fills = lanes.fills > 0;
    let here: Vec<(f32, f32)> = cars
        .iter()
        .filter(|(_, car, ..)| car.is_here())
        .map(|(_, _, place, _)| place.translation.xz().into())
        .collect();
    let mut is_taken = false;
    for (entity, mut car, place, mut velocity) in &mut cars {
        if let Some(lane) = &car.lane {
            let at = place.translation.xz();
            let along = lane.locate(at.into()).0;
            let far = at.distance(player);
            let is_over = !lane.goes_on(along);
            if is_over || far > LOST || car.driver.is_lost(far) && is_hidden(place.translation) {
                (car.lane, car.driver, velocity.0) = (None, Driver::default(), Vec3::ZERO);
                commands.entity(entity).insert((ColliderDisabled, Visibility::Hidden));
            } else {
                let Lanes { all, dice, .. } = &mut *lanes;
                let rng = dice.of(seeds.with(Behaviour::Cars, cars_of_the_game.seed));
                if let Some(next) = rule::turns(all, lane, along, rng) {
                    car.lane = Some(next);
                }
            }
        } else if !is_taken {
            let Lanes { all, dice, looked, .. } = &mut *lanes;
            let rng = dice.of(seeds.with(Behaviour::Cars, cars_of_the_game.seed));
            let is_seen = |&(lane, along): &(usize, f32)| {
                let (x, z) = all[lane].at(along);
                !is_hidden(Vec3::new(x, shape.0.height(x, z), z))
            };
            let found = if !fills && *looked >= LOOKS_FOR {
                rule::appears_in_view(all, player.into(), &here, rng)
            } else {
                rule::appears(all, player.into(), &here, fills, rng)
                    .filter(|place| fills || !is_seen(place))
            };
            *looked = if found.is_some() { 0 } else { looked.saturating_add(1) };
            // One at a time: the next one must see where this one is.
            is_taken = true;
            if let Some((lane, along)) = found {
                let lane = all[lane].clone();
                commands.entity(entity).queue(move |mut car: EntityWorldMut| {
                    put(&mut car, lane, along);
                });
            }
        }
    }
}

type AnyBike = (With<Motorbike>, Without<Car>, Without<RigidBodyDisabled>);
type Way<'a> = (&'a Transform, &'a LinearVelocity);
/// What a car drives over, and those who cross: `stops_for` tells about them.
type Passed = Or<(With<Ground>, With<Crosser>, (With<Sensor>, Without<Goat>))>;

/// Every driver looks in front of the car, then drives on or stops.
fn drive(
    time: Res<Time>,
    (town, shape, lanes, footing): (Res<Town>, Res<Shape>, Res<Lanes>, Footing),
    (space, passed): (SpatialQuery, Query<(), Passed>),
    moving: Query<&LinearVelocity, Without<Car>>,
    bikes: Query<Way, AnyBike>,
    crossings: Query<&Crossing>,
    mut cars: Query<(Entity, &mut Car, &mut Transform, &mut LinearVelocity, Option<&Hears>)>,
) {
    let seconds = time.delta_secs();
    if seconds <= 0.0 {
        return;
    }
    let others: Vec<(Entity, Vec3, Vec3)> = cars
        .iter()
        .filter(|(_, car, ..)| car.is_here())
        .map(|(entity, car, place, ..)| {
            (entity, place.translation, place.rotation * Vec3::Z * car.speed())
        })
        .collect();
    let on_the_main_street: Vec<(f32, f32)> = bikes
        .iter()
        .map(|(place, velocity)| (place.translation, velocity.0))
        .chain(others.iter().map(|&(_, at, velocity)| (at, velocity)))
        .filter(|(at, velocity)| at.x.abs() < ON_THE_STREET && velocity.z.abs() > velocity.x.abs())
        .map(|(at, velocity)| (at.z, velocity.z))
        .collect();
    let ground = footing.now();
    for (entity, mut car, mut place, mut velocity, hears) in &mut cars {
        let Some(lane) = car.lane.clone() else { continue };
        if let Some(seconds) = careful_for(hears, seconds) {
            car.driver.hears(seconds);
        }
        let at = place.translation;
        let half = car.half();
        let (along, _) = lane.locate(at.xz().into());
        let ahead = |it: f32| (it - along) * lane.towards - half.y;
        let mut in_front: Vec<InFront> = bend(&lane, along).into_iter().collect();

        let (low, high, long) = FEELER;
        let feeler = Collider::cuboid(2.0 * (half.x + BESIDE), high, long);
        let way = place.rotation * Vec3::Z;
        // It starts inside the car, which it does not feel.
        let from = at + way * (half.y - long / 2.0) + Vec3::Y * (low + high / 2.0);
        let feels = |it: Entity| it != entity && !passed.contains(it);
        let hit = Dir3::new(way).ok().and_then(|way| {
            space.cast_shape_predicate(
                &feeler,
                from,
                place.rotation,
                way,
                &ShapeCastConfig::from_max_distance(SEES),
                &SpatialQueryFilter::default(),
                &feels,
            )
        });
        in_front.extend(hit.map(|hit| {
            let other = others.iter().find(|other| other.0 == hit.entity).map(|other| other.2);
            let other = other.or_else(|| moving.get(hit.entity).ok().map(|it| it.0));
            InFront { gap: hit.distance, speed: other.unwrap_or_default().dot(way) }
        }));

        if lane.is_on_the_main_street(along) {
            let people = crossings.iter().flat_map(Crossing::on_the_road);
            in_front.extend(people.filter_map(|(member, z)| {
                let [length, _, width] = member.who.size();
                let aside = (member.across - at.x).abs() - half.x - length / 2.0;
                // The main street lies along `z`.
                let gap = (z - at.z) * way.z.signum() - half.y;
                stops_for(member.who, gap - width / 2.0, aside)
            }));
        } else {
            for &(x, z) in &lanes.crossings {
                let (place, aside) = lane.locate((x, z));
                if aside > ON_THE_STREET {
                    continue;
                }
                let comes = on_the_main_street.iter().map(|&(other, speed)| Crosses {
                    before: (z - other) * speed.signum(),
                    speed: speed.abs(),
                });
                in_front.extend(gives_way(ahead(place), comes));
            }
        }

        let quality = town.0.quality(at.x, at.z);
        let speed = car.driver.drive(quality, ground.grip(at), in_front, seconds);
        let next = place_on(car.kind, &lane, along + lane.towards * speed * seconds, &shape, &town);
        // The physics moves it there, so that a bike feels it.
        velocity.0 = (next.translation - at) / seconds;
        place.rotation = next.rotation;
    }
}

/// A car on the main street, as those who cross see it: like a wide bike.
pub(crate) fn seen(car: &Car, place: &Transform, along: f32, grip: f32) -> Option<people::Bike> {
    let on_the_main_street =
        |lane: &&Lane| lane.is_on_the_main_street(lane.locate(place.translation.xz().into()).0);
    let lane = car.lane.as_ref().filter(on_the_main_street)?;
    let half = car.half();
    Some(people::Bike {
        across: place.translation.x,
        along: place.translation.z - along,
        speed_across: 0.0,
        speed_along: lane.towards * car.speed(),
        half_width: half.x,
        half_length: half.y,
        grip,
    })
}
