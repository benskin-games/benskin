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
use fastrand::Rng;

use crate::{
    bike::{self, Bike, Driven},
    client::Client,
    ground::{Ground, Shape},
    purse::{self, Purse, Stop},
    runaway::Prices,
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
/// The same seed always gives the same luck.
const SEED: u64 = 69;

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
struct Crashed(Crash);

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
#[derive(Resource)]
struct Luck(Rng);

/// Breaks parts, and lets the player repair them.
pub struct PartsPlugin;

impl Plugin for PartsPlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(Luck(Rng::with_seed(SEED)))
            .add_message::<PartBroke>()
            .add_message::<Smashed>()
            .add_message::<Crashed>()
            .add_systems(Startup, build_the_workshop.in_set(crate::Builds::Workshop))
            // `drive` forgets how fast the bike came at an obstacle.
            .add_systems(FixedUpdate, crash.before(bike::drive))
            .add_systems(FixedUpdate, (take_hits, repair).chain().after(purse::end_the_day));
    }
}

fn build_the_workshop(mut commands: Commands, shape: Res<Shape>) {
    let Vec2 { x, y: z } = WORKSHOP;
    let solid = Collider::cuboid(WORKSHOP_SIZE.x, WORKSHOP_SIZE.y, WORKSHOP_SIZE.z);
    commands.spawn((
        Name::new("Workshop"),
        Workshop,
        RigidBody::Static,
        Collider::compound(vec![(Vec3::NEG_X * WORKSHOP_BEHIND, Quat::IDENTITY, solid)]),
        Transform::from_xyz(x, shape.0.height(x, z) + WORKSHOP_SIZE.y / 2.0 - 0.1, z),
        Visibility::default(),
    ));
}

type Struck =
    (Option<&'static Obstructs>, Option<&'static Driven>, Option<&'static LinearVelocity>);

/// What the player's bike touches, and how fast it came at it.
#[derive(SystemParam)]
struct Touches<'w, 's> {
    collisions: Collisions<'w>,
    others: Query<'w, 's, Struck, Without<Ground>>,
}

impl Touches<'_, '_> {
    /// Every obstacle that the bike touches now, with the speed between them. `came` is the
    /// velocity of the bike before the physics stopped it.
    fn of(&self, bike: Entity, came: Vec3) -> impl Iterator<Item = (Obstacle, f32)> {
        self.collisions.collisions_with(bike).filter_map(move |pair| {
            let other = if pair.collider1 == bike { pair.collider2 } else { pair.collider1 };
            let (obstructs, driven, velocity) = self.others.get(other).ok()?;
            let obstacle = obstructs.map(|obstructs| obstructs.0);
            if !pair.generates_constraints() {
                // The bike goes through a sensor, such as a goat that jumps aside.
                return obstacle.map(|obstacle| (obstacle, came.with_y(0.0).length()));
            }
            let goes = driven.map(|driven| driven.0).or(velocity.map(|velocity| velocity.0));
            let relative = (came - goes.unwrap_or_default()).with_y(0.0);
            let into = |manifold: &ContactManifold| relative.dot(manifold.normal).abs();
            let closing = pair.manifolds.iter().map(into).fold(0.0, f32::max);
            Some((obstacle.unwrap_or(Obstacle::Wall), closing))
        })
    }
}

/// Only the worst of what the bike hits at one moment counts.
fn crash(
    bike: Single<(Entity, &LinearVelocity, &Driven), With<Bike>>,
    clients: Query<(), With<Client>>,
    touches: Touches,
    mut smashed: MessageReader<Smashed>,
    mut crashed: MessageWriter<Crashed>,
    mut last_fall: Local<f32>,
) {
    let (bike, velocity, came) = *bike;
    let kick = velocity.y - *last_fall;
    *last_fall = velocity.y;
    let clients = clients.iter().count() as u8;
    let worst = std::iter::once((Obstacle::Road, speed_over_a_pothole(kick)))
        .chain(smashed.read().map(|hit| (hit.obstacle, hit.closing)))
        .chain(touches.of(bike, came.0))
        .map(|(obstacle, closing)| Crash { obstacle, closing, clients })
        .max_by(|one, other| one.strength().total_cmp(&other.strength()));
    if let Some(crash) = worst.filter(Crash::is_hard) {
        crashed.write(Crashed(crash));
    }
}

fn take_hits(
    time: Res<Time>,
    mut damage: Single<&mut Damage, With<Bike>>,
    mut crashed: MessageReader<Crashed>,
    mut luck: ResMut<Luck>,
    mut broke: MessageWriter<PartBroke>,
    mut spared: Local<f32>,
) {
    *spared -= time.delta_secs();
    for Crashed(crash) in crashed.read() {
        if *spared > 0.0 {
            continue;
        }
        *spared = ONE_HIT;
        let breaks = crash.breaks(luck.0.f32(), std::array::from_fn(|_| luck.0.f32()));
        for part in breaks.parts() {
            if !damage.0.has(part) {
                damage.0 = damage.0.with(part);
                broke.write(PartBroke(part));
                info!("{crash:?} broke a part: {part:?}");
            }
        }
    }
}

/// A client on board waits, as at the kiosk.
pub(crate) fn repair(
    time: Res<Time>,
    prices: Res<Prices>,
    bike: Single<(&Transform, &LinearVelocity, &mut Damage), With<Bike>>,
    mut purse: ResMut<Purse>,
    mut clients: Query<&mut Client>,
    mut stop: Local<Stop>,
) {
    let (place, velocity, mut damage) = bike.into_inner();
    if !stop.is_served((place, velocity), WORKSHOP, time.delta_secs()) {
        return;
    }
    let mut visit = None;
    purse.update(|wallet| visit = damage.0.repair(wallet, &prices.0));
    if let Some(visit) = visit {
        clients.iter_mut().for_each(|mut client| client.comfort_mut().wait(visit.delay));
        info!("the workshop repaired the bike for {} FCFA", visit.repair);
    }
}
