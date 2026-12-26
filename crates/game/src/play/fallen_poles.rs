//! A pole of the power lines that a bike knocks over. It falls across the road, and its torn cables
//! close the street until the power company comes. The rule is in `benskin_sim::fallen_pole`.
//!
//! A pole that falls touches nobody: it and its cables turn solid once nobody is under them.

use std::collections::HashMap;

use avian3d::prelude::*;
use benskin_sim::{
    crash::Obstacle,
    fallen_pole::{Down, Fall, breaks, tilt},
    map::{Lot, ObjectKind},
    power::End,
    region::Region,
};
use bevy::prelude::*;

use crate::{
    bike::{self, Motorbike},
    games::OpenGame,
    ground::{Shape, Town},
    knock::{self, Struck},
    on_foot::OnFoot,
    parts::Obstructs,
    power::{LowWire, Power},
    town::{Placed, Things},
    travel::{MapStage, OnEachMap},
    weather::DaysBefore,
};

/// How high the torn cables hang, in metres: neighbours hold them up with forked sticks. The solid
/// part goes from the ground to there.
pub(crate) const CABLE: f32 = 0.95;
/// How thick the solid part of a cable is, in metres.
const THICK: f32 = 0.12;
/// Half the thickness of a pole, in metres: it lies on the ground, and not in it.
const HALF_THICK: f32 = 0.13;
/// A shorter cable is not worth a stick, in metres.
const SHORTEST: f32 = 0.6;
/// Two poles never stand this close to each other, in metres.
const SAME: f32 = 0.5;
/// How far around a pole something can be in its way, in metres.
const AROUND: f32 = 18.0;

/// A torn cable between two sticks. Its origin is on the ground in its middle, and it goes along `x`.
#[derive(Component, Debug, Clone, Copy)]
pub struct TornCable {
    /// How long it is, in metres.
    pub length: f32,
}

/// What is left of a pole in the ground. Its origin is on the ground.
#[derive(Component, Debug, Clone, Copy)]
pub struct Stump;

/// It lies, but someone may still be in it.
#[derive(Component)]
struct Settles;

/// A pole that lies, or is on its way down.
#[derive(Debug)]
pub struct Fallen {
    /// How it lies.
    pub fall: Fall,
    /// For how many nights it still does.
    down: Down,
    /// How long it has been falling, in seconds.
    seconds: f32,
    /// The pole itself, while the player is near it, and how it stood.
    pole: Option<(Entity, Transform)>,
    /// The cables and the stump, once it lies.
    rest: Vec<Entity>,
}

impl Fallen {
    /// A pole that fell before the player came.
    #[must_use]
    pub fn lying(fall: Fall, down: Down) -> Self {
        Self { fall, down, seconds: f32::MAX, pole: None, rest: Vec::new() }
    }

    fn is_at(&self, at: Vec2) -> bool {
        at.distance(self.fall.foot.into()) < SAME
    }

    /// Whether it lies, and closes the street.
    #[must_use]
    pub fn lies(&self) -> bool {
        !self.rest.is_empty()
    }
}

/// Every pole that is down now.
#[derive(Resource, Debug, Default)]
pub struct FallenPoles(pub Vec<Fallen>);

impl FallenPoles {
    /// Where the main street, along `z`, is closed now: the two ends of each pole across it.
    pub(crate) fn on_the_main_street(&self) -> impl Iterator<Item = f32> {
        let across = self.0.iter().filter(|it| {
            let closes = it.fall.cables().map(|[near, far]| near[1].0 * far[1].0 < 0.0);
            it.lies() && closes.unwrap_or_default()
        });
        across.flat_map(|it| [it.fall.foot.1, it.fall.top().1])
    }
}

/// The poles that are down on the other maps, and the map that the player is on.
#[derive(Resource, Debug, Default)]
struct Elsewhere {
    here: Option<Region>,
    poles: HashMap<Region, Vec<Fallen>>,
}

/// How many days had ended when the poles last had a night, since the player opened this game.
#[derive(Resource, Default)]
struct Today(Option<u32>);

/// Lets a bike knock over a pole.
pub struct FallenPolesPlugin;

impl Plugin for FallenPolesPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<FallenPoles>()
            .init_resource::<Elsewhere>()
            .init_resource::<Today>()
            .on_each_map(MapStage::Before, || change_the_map);
        app.add_systems(OpenGame, open_another_game).add_systems(
            FixedUpdate,
            (
                a_new_day.run_if(resource_exists::<DaysBefore>),
                forget_the_far,
                knock_over,
                find_again,
                fall,
                close_the_street,
                loosen_the_low_wires,
                turn_solid,
            )
                .chain()
                .after(knock::hit)
                .before(bike::drive),
        );
    }
}

/// Each map keeps its own poles. What lay on the last one left with it, also when it is the same map
/// on the next day.
fn change_the_map(
    town: Res<Town>,
    mut poles: ResMut<FallenPoles>,
    mut elsewhere: ResMut<Elsewhere>,
) {
    let here = town.0.region;
    let Some(last) = elsewhere.here.replace(here) else { return };
    let mut left = std::mem::take(&mut poles.0);
    for fallen in &mut left {
        fallen.pole = None;
        fallen.rest.clear();
    }
    elsewhere.poles.insert(last, left);
    poles.0 = elsewhere.poles.remove(&here).unwrap_or_default();
}

/// Another game of the player has its own poles.
fn open_another_game(
    mut commands: Commands,
    (mut poles, mut elsewhere): (ResMut<FallenPoles>, ResMut<Elsewhere>),
    mut today: ResMut<Today>,
) {
    poles.0.iter_mut().for_each(|fallen| put_up(&mut commands, fallen));
    poles.0.clear();
    elsewhere.poles.clear();
    today.0 = None;
}

/// The company puts up a pole that has lain long enough.
fn a_new_day(
    mut commands: Commands,
    days: Res<DaysBefore>,
    mut today: ResMut<Today>,
    (mut poles, mut elsewhere): (ResMut<FallenPoles>, ResMut<Elsewhere>),
) {
    // The first day has no night before it.
    let nights = days.0.saturating_sub(today.0.replace(days.0).unwrap_or(days.0));
    if nights == 0 {
        return;
    }
    let mut lies_on = |fallen: &mut Fallen| {
        let left = (0..nights).try_fold(fallen.down, |down, _| down.sleep());
        match left {
            Some(left) => fallen.down = left,
            None => put_up(&mut commands, fallen),
        }
        left.is_some()
    };
    poles.0.retain_mut(&mut lies_on);
    elsewhere.poles.values_mut().for_each(|there| there.retain_mut(&mut lies_on));
}

/// The pole stands as before, and its cables hang again.
fn put_up(commands: &mut Commands, fallen: &mut Fallen) {
    if let Some((pole, stood)) = fallen.pole.take()
        && let Ok(mut pole) = commands.get_entity(pole)
    {
        pole.insert(stood).remove::<(ColliderDisabled, Settles)>();
    }
    fallen.rest.drain(..).for_each(|it| commands.entity(it).try_despawn());
}

/// A pole that the player left behind takes its cables with it.
fn forget_the_far(
    mut commands: Commands,
    mut poles: ResMut<FallenPoles>,
    there: Query<(), With<Placed>>,
) {
    for fallen in &mut poles.bypass_change_detection().0 {
        if fallen.pole.is_some_and(|(pole, _)| !there.contains(pole)) {
            fallen.pole = None;
            fallen.rest.drain(..).for_each(|it| commands.entity(it).try_despawn());
        }
    }
}

type Pole = (Entity, &'static Placed, &'static Transform);

fn knock_over(
    mut commands: Commands,
    mut struck: MessageReader<Struck>,
    (town, things): (Res<Town>, Res<Things>),
    standing: Query<Pole>,
    mut poles: ResMut<FallenPoles>,
) {
    for hit in struck.read() {
        let Ok((entity, &Placed(ObjectKind::PowerPole), place)) = standing.get(hit.entity) else {
            continue;
        };
        let foot = place.translation.xz();
        if !breaks(hit.shock.bike(), hit.shock.closing) || poles.0.iter().any(|it| it.is_at(foot)) {
            continue;
        }
        let height = ObjectKind::PowerPole.trunk().map_or(0.0, |trunk| trunk.2);
        let taken: Vec<Lot> = things
            .solids_near(foot, AROUND)
            .filter(|lot| foot.distance(lot.middle().into()) > SAME)
            .collect();
        let push = hit.away.xz().into();
        let Some(fall) = Fall::after(&town.0, foot.into(), height, push, &taken) else {
            info!("the pole has no room to fall");
            continue;
        };
        info!("a pole falls at {foot}");
        commands.entity(entity).insert(ColliderDisabled);
        poles.0.push(Fallen {
            pole: Some((entity, *place)),
            seconds: 0.0,
            ..Fallen::lying(fall, Down::default())
        });
    }
}

/// A pole that comes back with the player still lies where it fell.
fn find_again(
    mut commands: Commands,
    mut poles: ResMut<FallenPoles>,
    back: Query<Pole, Added<Placed>>,
) {
    if poles.0.is_empty() {
        return;
    }
    for (entity, _, place) in back.iter().filter(|it| it.1.0 == ObjectKind::PowerPole) {
        let lost = poles.0.iter_mut().find(|it| it.is_at(place.translation.xz()));
        if let Some(fallen) = lost {
            (fallen.pole, fallen.seconds) = (Some((entity, *place)), f32::MAX);
            commands.entity(entity).insert(ColliderDisabled);
        }
    }
}

/// How a pole leans after some seconds: at the end, its top lies on the ground.
fn leaning(fall: &Fall, stood: &Transform, shape: &Shape, seconds: f32) -> Transform {
    let top = shape.0.height(fall.top().0, fall.top().1);
    let slope = ((top - stood.translation.y) / fall.height).clamp(-1.0, 1.0).asin();
    let angle = tilt(fall.height, seconds).min(std::f32::consts::FRAC_PI_2 - slope);
    let towards = Vec3::new(fall.towards.0, 0.0, fall.towards.1);
    let turned = Quat::from_axis_angle(Vec3::Y.cross(towards), angle);
    Transform {
        translation: stood.translation + Vec3::Y * HALF_THICK * angle.sin(),
        rotation: turned * stood.rotation,
        ..*stood
    }
}

fn fall(
    time: Res<Time>,
    shape: Res<Shape>,
    mut poles: ResMut<FallenPoles>,
    mut places: Query<&mut Transform, With<Placed>>,
) {
    for fallen in &mut poles.bypass_change_detection().0 {
        let Some((pole, stood)) = &fallen.pole else { continue };
        if fallen.lies() {
            continue;
        }
        fallen.seconds += time.delta_secs();
        if let Ok(mut place) = places.get_mut(*pole) {
            place.set_if_neq(leaning(&fallen.fall, stood, &shape, fallen.seconds));
        }
    }
}

/// Puts up the sticks with the cables, once the pole lies.
fn close_the_street(mut commands: Commands, shape: Res<Shape>, mut poles: ResMut<FallenPoles>) {
    let is_down = |it: &Fallen| {
        let lies = tilt(it.fall.height, it.seconds) >= std::f32::consts::FRAC_PI_2;
        it.pole.is_some() && !it.lies() && lies
    };
    if !poles.0.iter().any(is_down) {
        return;
    }
    for fallen in poles.0.iter_mut().filter(|it| is_down(it)) {
        let on_the_ground = |at: Vec2| Vec3::new(at.x, shape.0.height(at.x, at.y), at.y);
        let stump = Transform::from_translation(on_the_ground(fallen.fall.foot.into()));
        let stump = (Name::new("Stump of a pole"), Stump, stump, Visibility::default());
        fallen.rest = vec![commands.spawn(stump).id()];
        if let Some((pole, _)) = fallen.pole {
            commands.entity(pole).insert(Settles);
        }
        for ends in fallen.fall.cables().into_iter().flatten() {
            let [from, to] = ends.map(Vec2::from);
            let (length, along) = (from.distance(to), to - from);
            if length < SHORTEST {
                continue;
            }
            let solid = Collider::cuboid(length, CABLE, THICK);
            let place = Transform::from_translation(on_the_ground(from.midpoint(to)))
                .with_rotation(Quat::from_rotation_y(-along.y.atan2(along.x)));
            let cable = commands.spawn((
                Name::new("Torn cable"),
                TornCable { length },
                Obstructs(Obstacle::Wood),
                (RigidBody::Static, ColliderDisabled, Settles),
                Collider::compound(vec![(Vec3::Y * CABLE / 2.0, Quat::IDENTITY, solid)]),
                place,
                Visibility::default(),
            ));
            fallen.rest.push(cable.id());
        }
    }
}

type Wire = (Entity, &'static LowWire, Has<ColliderDisabled>, Has<Settles>);

/// A low wire stops nobody while a pole that held it lies.
fn loosen_the_low_wires(
    mut commands: Commands,
    power: Option<Res<Power>>,
    poles: Res<FallenPoles>,
    wires: Query<Wire>,
) {
    let Some(network) = power.as_ref().map(|it| &it.network) else { return };
    let lies = |pole: usize| poles.0.iter().any(|it| it.is_at(network.poles[pole].at.into()));
    for (entity, wire, is_loose, settles) in &wires {
        let cable = network.cables[wire.0];
        let is_down = lies(cable.from) || matches!(cable.to, End::Pole(pole) if lies(pole));
        if is_down && (!is_loose || settles) {
            commands.entity(entity).insert(ColliderDisabled).remove::<Settles>();
        } else if !is_down && is_loose && !settles {
            commands.entity(entity).insert(Settles);
        }
    }
}

type Settling = (Entity, &'static Collider, &'static Transform);
type BikeOrDriver = Or<(With<Motorbike>, With<OnFoot>)>;

/// What fell turns solid once no bike and no driver is in it.
fn turn_solid(
    mut commands: Commands,
    space: SpatialQuery,
    fallen: Query<Settling, With<Settles>>,
    people: Query<(), BikeOrDriver>,
) {
    for (entity, solid, place) in &fallen {
        let filter = SpatialQueryFilter::default();
        let there = space.shape_intersections(solid, place.translation, place.rotation, &filter);
        if !there.into_iter().any(|it| people.contains(it)) {
            commands.entity(entity).remove::<(ColliderDisabled, Settles)>();
        }
    }
}
