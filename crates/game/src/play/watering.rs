//! Animals who drink from the puddles, and pigs who play in them. Their rule is in
//! `benskin_sim::watering`.

use avian3d::prelude::*;
use benskin_sim::{
    map::Area,
    watering::{Grounds, Guest, PLAY, Passing, Phase, Visitor},
};
use benskin_streaming::domain::near::Band;
use bevy::prelude::*;

use crate::{
    bike::{self, Bike},
    chase::{self, Chaser},
    crossing::{self, Crossing, RealBike},
    floored::Floored,
    footing::Footing,
    games::OpenGame,
    ground::{Shape, Town},
    hazard::PUDDLE_SIZE,
    noise::{self, Hears},
    on_foot::OnFoot,
    seeds::{Behaviour, Seeds},
    stir::{Stirs, Wades},
    travel::{MapStage, OnEachMap},
    weather::Water,
};

/// Distance to the player under which an animal is there and acts, and distance over which nobody
/// sees it, in metres.
const NEAR: Band = Band { enter: 80.0, leave: 95.0 };
/// How fast an animal turns, per second.
const TURNING: f32 = 5.0;
/// Half the ground that an animal with a temper keeps for itself, in metres.
const ROOM_OF_A_CHASER: f32 = 1.4;
/// A tongue touches the water this often, in seconds, and this hard.
const LAPS: (f32, f32) = (0.4, 0.15);
/// The same for a pig that rolls, and when it does so in each [`PLAY`].
const ROLLS: (f32, f32) = (0.3, 0.9);
const IS_DOWN: std::ops::Range<f32> = 0.9..5.2;

/// Which puddles have animals.
#[derive(Resource, Debug, Clone, Copy, PartialEq, Eq)]
pub struct Watering {
    /// The same seed always sends the same animals to the same puddles. Without one, none come.
    pub seed: Option<u64>,
}

impl Default for Watering {
    /// A pig plays in the first puddle that never dries out.
    fn default() -> Self {
        Self { seed: Some(15) }
    }
}

/// The ground beside the road that is free for these animals.
#[derive(Resource)]
struct Free(Grounds);

/// A puddle that the animals know. One of them may come to it, or none.
#[derive(Component)]
struct Known;

/// An animal at a puddle.
#[derive(Component)]
pub struct Drinker {
    animal: Visitor,
    puddle: Entity,
    near: bool,
}

impl Drinker {
    /// This animal, at the puddle that this entity is.
    #[must_use]
    pub fn new(animal: Visitor, puddle: Entity) -> Self {
        Self { animal, puddle, near: false }
    }

    /// Which animal it is.
    #[must_use]
    pub fn guest(&self) -> Guest {
        self.animal.guest()
    }

    /// What it does now.
    #[must_use]
    pub fn phase(&self) -> Phase {
        self.animal.phase()
    }
}

/// Sends animals to the puddles.
pub struct WateringPlugin;

impl Plugin for WateringPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Watering>()
            .add_message::<Stirs>()
            .init_resource::<Seeds>()
            .on_each_map(MapStage::After, || {
                find_free_ground.after(crossing::spawn).after(chase::spawn)
            })
            .add_systems(OpenGame, (clear, find_free_ground).chain().after(chase::spawn))
            .add_systems(
                FixedUpdate,
                (invite.run_if(resource_exists::<Free>), visit, stir)
                    .chain()
                    .after(crossing::cross)
                    .before(bike::drive),
            );
    }
}

fn find_free_ground(
    mut commands: Commands,
    town: Res<Town>,
    crossings: Query<&Crossing>,
    chasers: Query<&Transform, With<Chaser>>,
) {
    let parties = crossings.iter().map(|party| party.kind().ground(party.along()));
    let room = (ROOM_OF_A_CHASER, ROOM_OF_A_CHASER);
    let homes = chasers.iter().map(|it| Area::around((it.translation.x, it.translation.z), room));
    commands.insert_resource(Free(Grounds::of(&town.0, parties.chain(homes))));
}

/// In another game, other animals come to the puddles.
fn clear(
    mut commands: Commands,
    drinkers: Query<Entity, With<Drinker>>,
    known: Query<Entity, With<Known>>,
) {
    drinkers.iter().for_each(|it| commands.entity(it).despawn());
    known.iter().for_each(|it| _ = commands.entity(it).remove::<Known>());
}

/// Finds an animal for each new puddle.
fn invite(
    mut commands: Commands,
    (watering, seeds): (Res<Watering>, Res<Seeds>),
    free: Res<Free>,
    puddles: Query<(Entity, &Water), Without<Known>>,
) {
    let Some(seed) = watering.seed else { return };
    let homes = seeds.with(Behaviour::Puddles, seed);
    let seed = seeds.with(Behaviour::Drinkers, seed);
    for (puddle, water) in &puddles {
        commands.entity(puddle).insert(Known);
        let Some(bank) = free.0.bank((water.hole.x, water.hole.z), homes) else { continue };
        let animal = Visitor::new(bank, seed ^ puddle.to_bits());
        commands.spawn((
            Name::new(format!("{:?} at a puddle", bank.guest)),
            Drinker::new(animal, puddle),
            wades(bank.guest),
            Transform::from_xyz(bank.at.0, 0.0, bank.at.1),
            Visibility::Hidden,
        ));
    }
}

/// How its hooves stir the water that it walks through.
fn wades(guest: Guest) -> Wades {
    let (strength, stride) = match guest {
        Guest::Pig | Guest::Goat => (0.3, 0.3),
        Guest::Dog => (0.3, 0.4),
        Guest::Zebu => (0.55, 0.6),
    };
    Wades { strength, stride }
}

/// Where a body is and looks. Its middle is half its height above the ground.
fn place(shape: &Shape, animal: &Visitor) -> Transform {
    let ((x, z), towards) = (animal.at(), animal.facing());
    let height = shape.0.height(x, z) + animal.guest().size()[1] / 2.0;
    Transform::from_xyz(x, height, z).looking_to(Vec3::new(towards.0, 0.0, towards.1), Vec3::Y)
}

type Puddles<'w, 's> =
    Query<'w, 's, (&'static Transform, Has<ColliderDisabled>), (With<Water>, Without<Drinker>)>;
type Body = (
    Entity,
    &'static mut Drinker,
    &'static mut Transform,
    &'static mut Visibility,
    Option<&'static Hears>,
    Option<&'static Floored>,
);

type Moving = (&'static Transform, &'static LinearVelocity);

/// Lets every animal near the player act, and shows where it is.
pub(crate) fn visit(
    mut commands: Commands,
    (time, shape, footing): (Res<Time>, Res<Shape>, Footing),
    player: Single<&Transform, (With<Bike>, Without<Drinker>)>,
    bikes: Query<Moving, (RealBike, Without<Drinker>)>,
    driver: Query<Moving, (With<OnFoot>, Without<Drinker>)>,
    puddles: Puddles,
    mut drinkers: Query<Body>,
) {
    let seconds = time.delta_secs();
    let flat = |way: Vec3| (way.x, way.z);
    let bikes: Vec<_> = bikes
        .iter()
        .map(|(place, velocity)| Passing {
            at: flat(place.translation),
            velocity: flat(velocity.0),
            ahead: flat(bike::heading(place)),
        })
        // They also run from the driver on foot.
        .chain(driver.iter().map(|(place, velocity)| Passing {
            at: flat(place.translation),
            velocity: flat(velocity.0),
            ahead: flat(*place.forward()),
        }))
        .collect();
    let ground = footing.now();
    for (body, mut drinker, mut body_place, mut visibility, hears, floored) in &mut drinkers {
        let Drinker { animal, puddle, near } = &mut *drinker;
        // The town takes its far puddles away.
        let Ok((water, is_dry)) = puddles.get(*puddle) else {
            commands.entity(body).despawn();
            continue;
        };
        let out = animal.bank().out;
        let half = 0.5 / (out.0 / PUDDLE_SIZE.x).hypot(out.1 / PUDDLE_SIZE.z);
        let shore = (!is_dry).then_some(half * water.scale.x);
        let was_near = *near;
        let far = player.translation.xz().distance(body_place.translation.xz());
        *near = NEAR.is_near(was_near, far);
        if !*near {
            visibility.set_if_neq(Visibility::Hidden);
            continue;
        }
        if was_near {
            animal.goes_on(ground.grip(body_place.translation));
            if let Some(alert) = noise::begins(hears, seconds) {
                animal.hears(alert.reaction);
            }
            let seconds = seconds * Floored::pace(floored);
            let blend = 1.0 - (-TURNING * seconds).exp();
            animal.step(shore, &bikes, seconds);
            let next = place(&shape, animal);
            *body_place = next.with_rotation(body_place.rotation.slerp(next.rotation, blend));
        } else {
            animal.settle(shore, &bikes);
            *body_place = place(&shape, animal);
            visibility.set_if_neq(Visibility::Inherited);
        }
    }
}

/// Whoever drinks laps, and the pig splashes while it rolls.
fn stir(time: Res<Time>, drinkers: Query<&Drinker>, mut stirs: MessageWriter<Stirs>) {
    let seconds = time.delta_secs();
    let is_time = |now: f32, every: f32| (now / every).floor() > ((now - seconds) / every).floor();
    for Drinker { animal, .. } in drinkers.iter().filter(|drinker| drinker.near) {
        let (now, (every, strength), (x, z)) = match animal.phase() {
            Phase::Drinks(left) => (left, LAPS, animal.muzzle()),
            Phase::Plays(so_far) if IS_DOWN.contains(&(so_far % PLAY)) => {
                (so_far, ROLLS, animal.at())
            }
            _ => continue,
        };
        if is_time(now, every) {
            stirs.write(Stirs { at: Vec2::new(x, z), strength });
        }
    }
}
