//! Dogs, goats and hens who run from people, attack them or make friends. Their rule is in
//! `benskin_sim::chase`.
//!
//! They are not in `SimulationPlugin`: without this plugin, no animal has a temper.

use avian3d::prelude::*;
use benskin_sim::{
    chase::{self as rule, Animal, Beast, Event, Home, Kind, Nature, Phase, Prey},
    map::{Lot, Lots},
};
use benskin_streaming::domain::near::Band;
use bevy::prelude::*;

use crate::{
    bike::{self, Bike, Motorbike, Wobbling},
    busy::Busy,
    crossing::{self, Crosser, Crossing, RealBike},
    floored::Floored,
    footing::Footing,
    games::OpenGame,
    ground::{Shape, Town},
    noise::{self, Hears},
    on_foot::{self, OnFoot, Player},
    seeds::{Behaviour, Seeds},
    stir::Wades,
    travel::{GoThere, MakesAhead, MapStage, OfAMap, OnEachMap, ThisMap},
};

/// Distance to the player under which an animal is there and acts, and distance over which nobody
/// sees it, in metres.
const NEAR: Band = Band { enter: 80.0, leave: 95.0 };
/// What an animal cannot walk through: every house, vehicle and trunk of a map.
struct Walls(Lots);

impl OfAMap for Walls {
    fn of(town: &Town, _: &Shape) -> Self {
        Self(rule::walls(&town.0))
    }
}

/// How fast an animal turns, per second.
const TURNING: f32 = 12.0;

/// Which animals have a temper.
#[derive(Resource, Debug, Clone, Copy, PartialEq, Eq)]
pub struct Beasts {
    /// The same seed always puts the same animals at the same places. Without one, there are none.
    pub seed: Option<u64>,
}

impl Beasts {
    /// None at all.
    pub const EMPTY: Self = Self { seed: None };
}

impl Default for Beasts {
    fn default() -> Self {
        Self { seed: Some(2412) }
    }
}

/// An animal that runs after others.
#[derive(Component)]
pub struct Chaser {
    animal: Animal,
    /// The houses and trunks that it can reach.
    walls: Vec<Lot>,
    near: bool,
}

impl Chaser {
    /// Which animal it is.
    #[must_use]
    pub fn beast(&self) -> Beast {
        self.animal.beast()
    }

    /// How it takes people.
    #[must_use]
    pub fn nature(&self) -> Nature {
        self.animal.nature()
    }

    /// Whether it is a friend of the player.
    #[must_use]
    pub fn is_friend(&self) -> bool {
        self.animal.is_friend()
    }

    /// What it does now.
    #[must_use]
    pub fn phase(&self) -> Phase {
        self.animal.phase()
    }

    /// Whether it is after this one now.
    #[must_use]
    pub fn attacks(&self, who: Entity) -> bool {
        let (Phase::Watches(id, _) | Phase::Chases(id, _) | Phase::Bites(id, _)) = self.phase()
        else {
            return false;
        };
        id == who.to_bits()
    }

    /// Whether it has a scrap of trousers in its mouth.
    #[must_use]
    pub fn has_cloth(&self) -> bool {
        self.animal.has_cloth()
    }
}

/// An animal starts to run after someone.
#[derive(Message, Debug, Clone, Copy, PartialEq, Eq)]
pub struct Chased {
    /// Which animal.
    pub by: Beast,
    /// The one who runs away.
    pub who: Entity,
}

/// An animal bites someone. Nobody is hurt.
#[derive(Message, Debug, Clone, Copy, PartialEq)]
pub struct Bitten {
    /// Which animal.
    pub by: Beast,
    /// The one without a piece of their trousers.
    pub who: Entity,
    /// Where the animal is.
    pub at: Vec3,
}

/// An animal is a friend of the player from now on.
#[derive(Message, Debug, Clone, Copy, PartialEq)]
pub struct Befriended {
    /// Which animal.
    pub by: Beast,
    /// Where it is.
    pub at: Vec3,
}

/// Puts animals with a temper beside the streets.
pub struct ChasePlugin;

impl Plugin for ChasePlugin {
    fn build(&self, app: &mut App) {
        app.makes_ahead::<Walls>()
            .init_resource::<Beasts>()
            .add_message::<Chased>()
            .add_message::<Bitten>()
            .add_message::<Befriended>()
            .init_resource::<Seeds>()
            .on_each_map(MapStage::After, || spawn.after(crossing::spawn))
            .add_systems(OpenGame, (clear, spawn.after(crossing::spawn)).chain().after(GoThere))
            .add_systems(
                FixedUpdate,
                (hunt, flee, wobble)
                    .chain()
                    .after(crossing::cross)
                    .after(on_foot::walk)
                    .before(bike::drive),
            );
    }
}

/// In another game, other animals have a temper.
fn clear(mut commands: Commands, all: Query<Entity, With<Chaser>>) {
    all.iter().for_each(|it| commands.entity(it).despawn());
}

pub(crate) fn spawn(
    mut commands: Commands,
    (beasts, seeds): (Res<Beasts>, Res<Seeds>),
    (map, town): (ThisMap, Res<Town>),
    shape: Res<Shape>,
    crossings: Query<&Crossing>,
) {
    let Some(seed) = beasts.seed else { return };
    let homes = seeds.with(Behaviour::HomesOfBeasts, seed);
    let seed = seeds.with(Behaviour::Beasts, seed);
    let mut parties: Vec<_> = crossings.iter().map(|it| (it.kind(), it.along())).collect();
    parties.sort_by(|one, other| one.1.total_cmp(&other.1));
    let Walls(walls) = map.part();
    for (number, home) in (1..).zip(rule::homes(&town.0, homes, &parties)) {
        let walls = walls.near(home.at, rule::farthest());
        commands.spawn(chaser(&shape, home, seed ^ number, &walls));
    }
}

/// An animal at home. `walls` are the houses and trunks around it.
pub fn chaser(shape: &Shape, home: Home, seed: u64, walls: &[Lot]) -> impl Bundle {
    let animal = Animal::new(home, seed);
    let place = place(shape, &animal);
    let name = Name::new(format!("{:?} {:?}", home.nature, home.beast));
    let (strength, stride) = match home.beast {
        Beast::Dog => (0.3, 0.4),
        Beast::Goat => (0.3, 0.3),
        Beast::Hen => (0.12, 0.15),
    };
    let wades = Wades { strength, stride };
    (name, Chaser { animal, walls: walls.to_vec(), near: false }, wades, place, Visibility::Hidden)
}

/// Where a body is and looks. Its middle is half its height above the ground.
fn place(shape: &Shape, animal: &Animal) -> Transform {
    let ((x, z), towards) = (animal.at(), animal.facing());
    let height = shape.0.height(x, z) + animal.beast().size()[1] / 2.0 + animal.hop();
    Transform::from_xyz(x, height, z).looking_to(Vec3::new(towards.0, 0.0, towards.1), Vec3::Y)
}

type Rider = (Entity, &'static Transform, &'static LinearVelocity, Has<Bike>);
type Walker =
    (Entity, Option<&'static Crosser>, &'static Transform, Option<&'static LinearVelocity>);
/// Who walks: those who cross, and the driver off his bike. Nobody minds him while he pays or mends.
type OnTheirFeet = (Or<(With<Crosser>, (With<OnFoot>, Without<Busy>))>, Without<Chaser>);
type Body = (
    &'static mut Chaser,
    &'static mut Transform,
    &'static mut Visibility,
    Option<&'static Hears>,
    Option<&'static Floored>,
);

fn flat(way: Vec3) -> (f32, f32) {
    (way.x, way.z)
}

/// Lets every animal near the player act, and shows where it is.
pub(crate) fn hunt(
    (time, shape, footing): (Res<Time>, Res<Shape>, Footing),
    player: Player<Without<Chaser>>,
    bikes: Query<Rider, (RealBike, Without<Chaser>)>,
    people: Query<Walker, OnTheirFeet>,
    mut chasers: Query<Body>,
    on_foot_now: Query<(), With<OnFoot>>,
    (mut chased, mut bitten, mut befriended): (
        MessageWriter<Chased>,
        MessageWriter<Bitten>,
        MessageWriter<Befriended>,
    ),
) {
    let seconds = time.delta_secs();
    let player = player.place().translation;
    let riders = bikes.iter().map(|(rider, place, velocity, is_his)| Prey {
        id: rider.to_bits(),
        kind: Kind::Bike,
        is_player: is_his && on_foot_now.is_empty(),
        at: flat(place.translation),
        velocity: flat(velocity.0),
        ahead: flat(bike::heading(place)),
    });
    let on_foot = people
        .iter()
        .filter(|(_, crosser, ..)| crosser.is_none_or(|crosser| crosser.who.is_person()));
    let on_foot = on_foot.map(|(who, crosser, place, velocity)| Prey {
        id: who.to_bits(),
        kind: Kind::Person,
        is_player: crosser.is_none(),
        at: flat(place.translation),
        velocity: velocity.map_or((0.0, 0.0), |velocity| flat(velocity.0)),
        ahead: flat(*place.forward()),
    });
    let prey: Vec<_> = riders.chain(on_foot).collect();
    let ground = footing.now();
    let mut friends = 0;
    for (mut chaser, mut body, mut visibility, hears, floored) in &mut chasers {
        let Chaser { animal, walls, near } = &mut *chaser;
        let was_near = *near;
        *near = NEAR.is_near(was_near, player.xz().distance(body.translation.xz()));
        if !*near {
            if was_near {
                visibility.set_if_neq(Visibility::Hidden);
                animal.go_home();
                *body = place(&shape, animal);
            }
            continue;
        }
        visibility.set_if_neq(Visibility::Inherited);
        let beast = animal.beast();
        let is_free = |(x, z): (f32, f32)| !walls.iter().any(|wall| wall.contains(x, z));
        animal.runs_on(ground.grip(body.translation));
        if let Some(alert) = noise::begins(hears, seconds) {
            animal.hears(alert.reaction, alert.at, alert.left);
        }
        if matches!(animal.phase(), Phase::Follows(_)) {
            animal.goes_after(friends);
            friends += 1;
        }
        if floored.is_some() {
            animal.drops_cloth();
        }
        let seconds = seconds * Floored::pace(floored);
        let event = animal.step(&prey, is_free, seconds);
        let next = place(&shape, animal);
        match event {
            Some(Event::Chases(id)) => {
                chased.write(Chased { by: beast, who: Entity::from_bits(id) });
            }
            Some(Event::Bites(id)) => {
                let who = Entity::from_bits(id);
                bitten.write(Bitten { by: beast, who, at: next.translation });
            }
            Some(Event::Befriends(_)) => {
                befriended.write(Befriended { by: beast, at: next.translation });
            }
            None => {}
        }
        let blend = 1.0 - (-TURNING * seconds).exp();
        *body = next.with_rotation(body.rotation.slerp(next.rotation, blend));
    }
}

/// People run from an angry hen, and the rest of their party with them.
fn flee(mut chased: MessageReader<Chased>, mut crossings: Query<&mut Crossing>) {
    for chase in chased.read() {
        crossings.iter_mut().for_each(|mut party| party.flee(chase.who));
    }
}

type Shaken = (&'static Transform, &'static mut LinearVelocity, &'static mut Wobbling);

/// A bite pulls on a bike and shakes its handlebars.
fn wobble(mut bitten: MessageReader<Bitten>, mut bikes: Query<Shaken, With<Motorbike>>) {
    for bite in bitten.read() {
        let Ok((bike, mut velocity, mut wobbling)) = bikes.get_mut(bite.who) else { continue };
        let ahead = bike::heading(bike);
        let slower = rule::tug(velocity.dot(ahead));
        velocity.0 -= ahead * slower;
        wobbling.0 = rule::wobble((bite.at - bike.translation).dot(*bike.right()) < 0.0);
    }
}
