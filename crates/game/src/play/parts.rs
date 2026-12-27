//! The parts of the player's bike that break, and the workshop that repairs them. Their rule is in
//! `benskin_sim::parts`, and how hard a crash is in `benskin_sim::crash`.

use avian3d::prelude::*;
use benskin_sim::{
    crash::{Crash, Obstacle},
    hazard::speed_over_a_pothole,
    map,
    parts::{Broken, Part},
};
use bevy::{ecs::system::SystemParam, prelude::*};

use crate::{
    bike::{self, Bike, Driven},
    client::Client,
    ground::{Ground, Shape, Town},
    purse,
    seeds::{Behaviour, Dice, Seeds},
    springs::Swallowed,
    town::solids,
    travel::{MapStage, OnEachMap},
};

/// Size of the workshop, in metres.
pub const WORKSHOP_SIZE: Vec3 = Vec3::new(4.28, 3.74, 5.8);
/// How far its middle is behind the place where the driver stops, in metres.
pub(crate) const WORKSHOP_BEHIND: f32 = 0.64;
/// Where the workshop is on the ground, in metres.
pub const WORKSHOP: Vec2 = Vec2::new(map::WORKSHOP.0, map::WORKSHOP.1);

/// One hit shakes the bike several times. Only the first one breaks something for this long, in
/// seconds.
const ONE_HIT: f32 = 1.0;
/// The way out of something that a bike cannot ride over goes up by less than this, from 0 to 1.
const STEEP: f32 = 0.6;

/// The broken parts of the player's bike.
#[derive(Component, Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Damage(pub Broken);

/// The workshop beside the street.
#[derive(Component)]
pub struct Workshop;

/// What a bike runs into when it hits this. Anything solid without it is a wall.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub struct Obstructs(pub Obstacle);

/// The player's bike crashed hard enough to break something.
#[derive(Message, Debug, Clone, Copy, PartialEq)]
pub(crate) struct Crashed(Crash);

/// The player's bike hit something that is gone before [`crash`] looks for it.
#[derive(Message, Debug, Clone, Copy, PartialEq)]
pub(crate) struct Smashed {
    pub(crate) obstacle: Obstacle,
    /// In metres per second.
    pub(crate) closing: f32,
}

/// A hit broke this part.
#[derive(Message, Debug, Clone, Copy, PartialEq, Eq)]
pub struct PartBroke(pub Part);

/// Decides which hits break something.
#[derive(Resource, Default)]
pub(crate) struct Luck(Dice);

/// Breaks parts. `counter.rs` repairs them.
pub struct PartsPlugin;

impl Plugin for PartsPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Luck>()
            .init_resource::<Seeds>()
            .add_message::<PartBroke>()
            .add_message::<Smashed>()
            .add_message::<Crashed>()
            .on_each_map(MapStage::Now, || build_the_workshop.in_set(crate::Builds::Workshop))
            // `drive` forgets how fast the bike came at an obstacle.
            .add_systems(FixedUpdate, crash.before(bike::drive))
            .add_systems(FixedUpdate, take_hits.after(purse::end_the_day));
    }
}

fn build_the_workshop(mut commands: Commands, shape: Res<Shape>, town: Res<Town>) {
    let Some((x, z)) = town.0.workshop else { return };
    commands.spawn((
        Name::new("Workshop"),
        Workshop,
        RigidBody::Static,
        Collider::compound(solids::workshop()),
        Transform::from_xyz(x, shape.0.height(x, z) + WORKSHOP_SIZE.y / 2.0, z),
        Visibility::default(),
    ));
}

/// One thing that a bike touches.
pub(crate) struct Touch {
    pub(crate) other: Entity,
    pub(crate) obstacle: Obstacle,
    /// The speed between the two, towards or away from each other, in metres per second.
    closing: f32,
    /// How fast they come together. A bike that bounces back comes at nothing.
    pub(crate) comes: f32,
    /// The way it pushes the bike along the ground. The bike goes through a sensor, and over what
    /// is not steep.
    pub(crate) away: Option<Vec3>,
}

type Struck =
    (Option<&'static Obstructs>, Option<&'static Driven>, Option<&'static LinearVelocity>);

/// What the player's bike touches, and how fast it came at it.
#[derive(SystemParam)]
pub(crate) struct Touches<'w, 's> {
    collisions: Collisions<'w>,
    others: Query<'w, 's, Struck, Without<Ground>>,
}

impl Touches<'_, '_> {
    /// Every obstacle that the bike touches now. `came` is the velocity of the bike before the
    /// physics stopped it.
    pub(crate) fn of(&self, bike: Entity, came: Vec3) -> impl Iterator<Item = Touch> {
        self.collisions.collisions_with(bike).filter_map(move |pair| {
            let other = if pair.collider1 == bike { pair.collider2 } else { pair.collider1 };
            let (obstructs, driven, velocity) = self.others.get(other).ok()?;
            let obstacle = obstructs.map(|obstructs| obstructs.0);
            if !pair.generates_constraints() {
                // The bike goes through a sensor, such as a goat that jumps aside.
                let closing = came.with_y(0.0).length();
                return obstacle.map(|obstacle| Touch {
                    other,
                    obstacle,
                    closing,
                    comes: closing,
                    away: None,
                });
            }
            let goes = driven.map(|driven| driven.0).or(velocity.map(|velocity| velocity.0));
            let relative = (came - goes.unwrap_or_default()).with_y(0.0);
            let into = |manifold: &ContactManifold| relative.dot(manifold.normal).abs();
            let closing = pair.manifolds.iter().map(into).fold(0.0, f32::max);
            // The normal goes from the first of the two to the second.
            let side = if pair.collider1 == bike { -1.0 } else { 1.0 };
            let away = pair
                .manifolds
                .iter()
                .map(|it| side * it.normal)
                .filter(|normal| normal.y.abs() < STEEP)
                .filter_map(|normal| normal.with_y(0.0).try_normalize())
                .min_by(|one, other| relative.dot(*one).total_cmp(&relative.dot(*other)));
            let comes = away.map_or(0.0, |away| -relative.dot(away)).max(0.0);
            let obstacle = obstacle.unwrap_or(Obstacle::Wall);
            Some(Touch { other, obstacle, closing, comes, away })
        })
    }
}

/// Only the worst of what the bike hits at one moment counts.
pub(crate) fn crash(
    bike: Single<(Entity, &LinearVelocity, &Driven, &Swallowed), With<Bike>>,
    clients: Query<(), With<Client>>,
    touches: Touches,
    mut smashed: MessageReader<Smashed>,
    mut crashed: MessageWriter<Crashed>,
    mut last_fall: Local<f32>,
) {
    let (bike, velocity, came, swallowed) = *bike;
    // Springs spare the people, and not the wheels.
    let climb = swallowed.of_the_wheels(velocity).y;
    let kick = climb - *last_fall;
    *last_fall = climb;
    let clients = clients.iter().count() as u8;
    let worst = std::iter::once((Obstacle::Road, speed_over_a_pothole(kick)))
        .chain(smashed.read().map(|hit| (hit.obstacle, hit.closing)))
        .chain(touches.of(bike, came.0).map(|touch| (touch.obstacle, touch.closing)))
        .map(|(obstacle, closing)| Crash { obstacle, closing, clients })
        .max_by(|one, other| one.strength().total_cmp(&other.strength()));
    if let Some(crash) = worst.filter(Crash::is_hard) {
        crashed.write(Crashed(crash));
    }
}

/// The bike feels the same jolts as the client.
pub(crate) fn take_hits(
    time: Res<Time>,
    mut damage: Single<&mut Damage, With<Bike>>,
    mut crashed: MessageReader<Crashed>,
    (seeds, mut luck): (Res<Seeds>, ResMut<Luck>),
    mut broke: MessageWriter<PartBroke>,
    mut spared: Local<f32>,
) {
    *spared -= time.delta_secs();
    for Crashed(crash) in crashed.read() {
        if *spared > 0.0 {
            continue;
        }
        *spared = ONE_HIT;
        let luck = luck.0.of(seeds.of(Behaviour::Parts));
        let breaks = crash.breaks(luck.f32(), std::array::from_fn(|_| luck.f32()));
        for part in breaks.parts() {
            if !damage.0.has(part) {
                damage.0 = damage.0.with(part);
                broke.write(PartBroke(part));
                info!("{crash:?} broke a part: {part:?}");
            }
        }
    }
}
