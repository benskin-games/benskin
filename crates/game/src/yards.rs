//! The shortcuts through back yards, passages and verandas, with their owners, their belongings and
//! what closes them. Their places and the patience of an owner are in `benskin_sim::shortcut`.
//!
//! Nobody is ever hurt: an owner steps aside, and nothing stops a bike but wood and rope.

mod belongings;
mod memory;

use avian3d::prelude::*;
use benskin_sim::{
    crash::Obstacle,
    shortcut::{Barrier, Belonging, Reaction, SHAKES_EVERY, Shortcut, Temper, shake},
    story::Moment,
};
use benskin_streaming::domain::near::Band;
use bevy::prelude::*;

pub use belongings::Pot;
pub use memory::{YardsMemoryPlugin, platform_store};

use crate::{
    bike::{self, Bike},
    chase::Chased,
    client::{Bumped, Client},
    ground::{Shape, Town},
    on_foot::{self, OnFoot, Player},
    parts::Obstructs,
    props::{BENCH_SIZE, bench},
    weather::DaysBefore,
};

/// How far from the player the things of a yard are there, in metres.
const NEAR: Band = Band { enter: 90.0, leave: 110.0 };
/// Nobody closes or opens a way while the player is this close to it, in metres.
const UNSEEN: f32 = 22.0;
/// The owner sees a bike that is this close to the middle of the yard, in metres.
const SEES: f32 = 9.0;
/// The bike has gone through when it was this close to the middle, in metres.
const THROUGH: f32 = 3.0;
/// The owner tells a driver who comes this close to a closed way, in metres.
const TELLS: f32 = 13.0;
/// How close a bike comes before the owner steps aside, and how fast they do, in metres and metres
/// per second. A bike at its top speed needs a second for this distance.
const STEPS_ASIDE: (f32, f32) = (15.0, 2.4);
/// Below this speed the ground shakes nobody, in metres per second.
const ROLLS: f32 = 1.0;
/// How tall an owner is, in metres.
pub(crate) const TALL: f32 = 1.65;
/// How high the rope hangs, in metres. The solid part goes from the ground to there.
pub(crate) const ROPE: f32 = 0.95;
/// Where the owner stands behind a closed opening, and the dog beside them: how far behind it and how
/// far to their side, in metres.
const BEHIND: (f32, f32) = (1.3, 0.9);

/// One shortcut, as the player finds it now.
#[derive(Debug)]
pub struct Yard {
    /// Where it is.
    pub place: Shortcut,
    /// How its owner feels about the player.
    pub temper: Temper,
    /// Everything that stands in it now.
    things: Vec<Entity>,
    /// What closes its two openings, if anything does.
    shut: [Option<(Barrier, Vec<Entity>)>; 2],
    /// The benches that still stand, and where they stand.
    benches: Vec<(Entity, Vec2)>,
    owner: Option<Entity>,
    /// What the driver knocked over and has not paid yet.
    owes: Vec<Belonging>,
    visit: Visit,
}

/// What the bike did in a yard since it came in.
#[derive(Debug, Clone, Copy, Default)]
struct Visit {
    is_in: bool,
    went_through: bool,
    knocked: u8,
    /// The owner has already said that this way is closed.
    was_told: bool,
}

impl Yard {
    fn new(place: Shortcut) -> Self {
        Self {
            place,
            temper: Temper::default(),
            things: Vec::new(),
            shut: [None, None],
            benches: Vec::new(),
            owner: None,
            owes: Vec::new(),
            visit: Visit::default(),
        }
    }

    fn opening(&self, number: usize) -> Vec2 {
        self.place.way().point(self.place.openings[number].along, 0.0).into()
    }

    /// Whether something closes this opening now.
    #[must_use]
    pub fn is_shut(&self) -> [bool; 2] {
        self.shut.each_ref().map(Option::is_some)
    }
}

/// Every shortcut of the town.
#[derive(Resource, Debug, Default)]
pub struct Yards(pub Vec<Yard>);

/// The owner of the yard with this number.
#[derive(Component, Debug, Clone, Copy)]
pub struct Owner {
    /// The number of their yard.
    pub yard: usize,
    /// Where they stand, and where they step aside to.
    places: [Vec2; 2],
    /// Where they look.
    looks_at: Vec2,
}

/// A rope between two posts. Its origin is on the ground in its middle, and it goes along `x`.
#[derive(Component, Debug, Clone, Copy)]
pub struct Rope {
    /// How long it is, in metres.
    pub length: f32,
}

/// The dog of an owner, behind its rope. It only barks.
#[derive(Component, Debug)]
pub struct WatchDog;

/// An owner has something to say.
#[derive(Message, Debug, Clone, Copy, PartialEq, Eq)]
pub struct OwnerSays {
    /// Who says it.
    pub owner: Entity,
    /// What it is about.
    pub about: Moment,
}

/// Lets the player ride through the yards of others.
pub struct YardsPlugin;

impl Plugin for YardsPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Yards>()
            .add_message::<OwnerSays>()
            .add_message::<Chased>()
            .add_observer(belongings::hit_a_pot)
            .add_systems(PostStartup, find)
            .add_systems(
                FixedUpdate,
                (a_new_day, come_and_go, close, belongings::pay, visit, step_aside)
                    .chain()
                    .after(bike::drive)
                    .after(on_foot::walk),
            )
            .add_systems(FixedUpdate, shake_the_client.after(bike::drive));
    }
}

fn find(town: Res<Town>, mut yards: ResMut<Yards>) {
    yards.0 = town.0.shortcuts.iter().copied().map(Yard::new).collect();
}

/// The owners sleep, and put everything back.
fn a_new_day(
    mut commands: Commands,
    days: Res<DaysBefore>,
    mut yards: ResMut<Yards>,
    mut last: Local<Option<u32>>,
) {
    let before = last.replace(days.0);
    if before.is_none_or(|before| before >= days.0) {
        return;
    }
    for yard in &mut yards.0 {
        yard.temper.sleep();
        clear(&mut commands, yard);
    }
}

/// Takes everything out of a yard.
fn clear(commands: &mut Commands, yard: &mut Yard) {
    let shut = yard.shut.iter_mut().filter_map(Option::take).flat_map(|(_, things)| things);
    for thing in yard.things.drain(..).chain(shut) {
        // A bike may have broken it.
        commands.entity(thing).try_despawn();
    }
    yard.benches.clear();
    yard.owner = None;
    yard.visit = Visit::default();
}

fn come_and_go(
    mut commands: Commands,
    shape: Res<Shape>,
    player: Player,
    mut yards: ResMut<Yards>,
) {
    let player = player.place().translation.xz();
    for (number, yard) in yards.bypass_change_detection().0.iter_mut().enumerate() {
        let is_there = yard.owner.is_some();
        let away = yard.place.free().distance(player.x, player.y);
        match (is_there, NEAR.is_near(is_there, away)) {
            (true, false) => clear(&mut commands, yard),
            (false, true) => fill(&mut commands, &shape, number, yard),
            _ => {}
        }
    }
}

/// Puts the owner and their belongings in a yard.
fn fill(commands: &mut Commands, shape: &Shape, number: usize, yard: &mut Yard) {
    let (stands, aside) = yard.place.owner();
    let places = [stands, aside].map(Vec2::from);
    // They look at the way, and not at their own wall.
    let owner = Owner { yard: number, places, looks_at: places[0] * 2.0 - places[1] };
    let owner = commands.spawn((
        Name::new("Owner of a yard"),
        owner,
        standing(shape, places[0], owner.looks_at),
        Visibility::default(),
    ));
    let owner = owner.id();
    yard.owner = Some(owner);
    yard.things.push(owner);
    for (what, at) in yard.place.belongings() {
        let at = Vec2::from(at);
        let place = Transform::from_xyz(at.x, shape.0.height(at.x, at.y), at.y);
        let ahead = Vec2::from(yard.place.way().ahead());
        // A bench stands along the way.
        let along = Quat::from_rotation_y(-ahead.y.atan2(ahead.x));
        let thing = match what {
            Belonging::Pot => commands.spawn((belongings::pot(number), place)).id(),
            Belonging::Bench => {
                let bench =
                    commands.spawn(bench(at.x, at.y)).insert(place.with_rotation(along)).id();
                yard.benches.push((bench, at));
                bench
            }
        };
        yard.things.push(thing);
    }
}

/// Where someone stands: the middle of their body, looking at a place.
fn standing(shape: &Shape, at: Vec2, looks_at: Vec2) -> Transform {
    let middle = Vec3::new(at.x, shape.0.height(at.x, at.y) + TALL / 2.0, at.y);
    let towards = (looks_at - at).normalize_or(Vec2::NEG_Y);
    Transform::from_translation(middle).looking_to(Vec3::new(towards.x, 0.0, towards.y), Vec3::Y)
}

/// Closes both openings of an owner who has had enough, and opens them again. Never in front of the
/// player, and never around him: he always sees a barrier from the road.
fn close(
    mut commands: Commands,
    shape: Res<Shape>,
    player: Player<Without<Owner>>,
    mut yards: ResMut<Yards>,
    mut owners: Query<(&mut Owner, &mut Transform)>,
) {
    let player = player.place().translation.xz();
    for yard in &mut yards.bypass_change_detection().0 {
        let Some(owner) = yard.owner else { continue };
        let wanted = yard.temper.barrier();
        if yard.place.free().distance(player.x, player.y) < UNSEEN {
            continue;
        }
        for number in 0..yard.shut.len() {
            if yard.shut[number].as_ref().map(|it| it.0) == wanted {
                continue;
            }
            for thing in yard.shut[number].take().into_iter().flat_map(|(_, things)| things) {
                yard.benches.retain(|bench| bench.0 != thing);
                commands.entity(thing).try_despawn();
            }
            if let Some(barrier) = wanted {
                let things = shut(&mut commands, &shape, yard, number, barrier);
                yard.shut[number] = Some((barrier, things));
            }
        }
        let Ok((mut owner, mut body)) = owners.get_mut(owner) else { continue };
        let places = owners_places(yard, player);
        if owner.places != places {
            owner.places = places;
            owner.looks_at = if wanted.is_some() { player } else { places[0] * 2.0 - places[1] };
            *body = standing(&shape, places[0], owner.looks_at);
        }
    }
}

/// Behind the opening nearest to the player when it is closed, and in the yard when it is open.
fn owners_places(yard: &Yard, player: Vec2) -> [Vec2; 2] {
    if yard.temper.barrier().is_none() {
        let (stands, aside) = yard.place.owner();
        return [stands, aside].map(Vec2::from);
    }
    let [first, last] = [0, 1].map(|it| yard.opening(it).distance(player));
    let nearest = usize::from(last < first);
    let along =
        yard.place.openings[nearest].along + if nearest == 0 { BEHIND.0 } else { -BEHIND.0 };
    [Vec2::from(yard.place.way().point(along, BEHIND.1)); 2]
}

/// Puts a barrier into an opening, from one end of its wall to the other.
fn shut(
    commands: &mut Commands,
    shape: &Shape,
    yard: &mut Yard,
    number: usize,
    barrier: Barrier,
) -> Vec<Entity> {
    let (opening, way) = (yard.place.openings[number], yard.place.way());
    let (left, right) = opening.open;
    let ahead = Vec2::from(way.ahead());
    let across = Quat::from_rotation_y(-ahead.x.atan2(-ahead.y));
    let at = |along: f32, across: f32| Vec2::from(way.point(along, across));
    let on_the_ground = |at: Vec2| {
        Transform::from_xyz(at.x, shape.0.height(at.x, at.y), at.y).with_rotation(across)
    };
    if barrier == Barrier::Bench {
        // No bike fits between two of them.
        let count = ((left + right) / BENCH_SIZE.x).round().max(1.0) as u8;
        let step = (left + right) / f32::from(count);
        let places = (0..count).map(|it| at(opening.along, (f32::from(it) + 0.5) * step - left));
        let benches: Vec<_> = places
            .map(|at| (commands.spawn(bench(at.x, at.y)).insert(on_the_ground(at)).id(), at))
            .collect();
        yard.benches.extend(&benches);
        return benches.into_iter().map(|bench| bench.0).collect();
    }
    let length = left + right;
    let solid = Collider::cuboid(length, ROPE, 0.12);
    let rope = commands.spawn((
        Name::new("Rope across a yard"),
        Rope { length },
        Obstructs(Obstacle::Wood),
        RigidBody::Static,
        Collider::compound(vec![(Vec3::Y * ROPE / 2.0, Quat::IDENTITY, solid)]),
        on_the_ground(at(opening.along, (right - left) / 2.0)),
        Visibility::default(),
    ));
    let mut things = vec![rope.id()];
    if barrier == Barrier::Dog {
        let inside = if number == 0 { 1.0 } else { -1.0 };
        let dog = at(opening.along + inside * BEHIND.0, -BEHIND.1);
        let looks_at = at(opening.along - inside * 10.0, 0.0);
        let mut place = standing(shape, dog, looks_at);
        place.translation.y -= TALL / 2.0;
        let dog = (Name::new("Watchdog"), WatchDog, place, Visibility::default());
        things.push(commands.spawn(dog).id());
    }
    things
}

/// The bike comes into a yard, goes through its middle, and leaves.
fn visit(
    bike: Single<(Entity, &Transform), With<Bike>>,
    walkers: Query<(), With<OnFoot>>,
    dogs: Query<(), With<WatchDog>>,
    mut yards: ResMut<Yards>,
    mut says: MessageWriter<OwnerSays>,
    mut chased: MessageWriter<Chased>,
) {
    // A bike that waits for its driver goes nowhere.
    if !walkers.is_empty() {
        return;
    }
    let (rider, bike) = *bike;
    let at = bike.translation.xz();
    let mut changed = false;
    for yard in &mut yards.bypass_change_detection().0 {
        let Some(owner) = yard.owner else { continue };
        let mut say = |about| {
            says.write(OwnerSays { owner, about });
        };
        let place = yard.place.way().locate(at.x, at.y);
        let from_the_middle = (place.along - yard.place.middle()).hypot(place.across);
        let is_in = from_the_middle < SEES;
        let came = is_in && !std::mem::replace(&mut yard.visit.is_in, is_in);
        yard.visit.went_through |= from_the_middle < THROUGH;
        if came && yard.temper.barrier().is_none() {
            say(Moment::Trespasses);
        }
        let Visit { went_through, knocked, .. } = yard.visit;
        if !is_in && (went_through || knocked > 0) && yard.shut.iter().all(Option::is_none) {
            changed = true;
            match yard.temper.pass(yard.place.patience, knocked) {
                Reaction::Shouts => {}
                Reaction::Warns => say(Moment::LastWarning),
                Reaction::Closes(_) | Reaction::StaysClosed(_) => say(Moment::WayClosed),
            }
            yard.visit = Visit::default();
        }
        let Some(shut) = (0..2).find(|&it| yard.opening(it).distance(at) < TELLS) else {
            if !is_in {
                if yard.shut.iter().any(Option::is_some) && went_through {
                    // He came in although it was closed.
                    changed = true;
                    let _ = yard.temper.pass(yard.place.patience, knocked);
                    (yard.visit.went_through, yard.visit.knocked) = (false, 0);
                }
                yard.visit.was_told = false;
            }
            continue;
        };
        if let Some((_, things)) = &yard.shut[shut]
            && !std::mem::replace(&mut yard.visit.was_told, true)
        {
            say(Moment::WayClosed);
            if things.iter().any(|it| dogs.contains(*it)) {
                chased.write(Chased { by: benskin_sim::chase::Beast::Dog, who: rider });
            }
        }
    }
    if changed {
        yards.set_changed();
    }
}

type Someone = (&'static Owner, &'static mut Transform);

/// An owner is out of the way before the bike is there, and comes back when it is gone.
fn step_aside(
    time: Res<Time>,
    shape: Res<Shape>,
    bike: Single<&Transform, (With<Bike>, Without<Owner>)>,
    mut owners: Query<Someone>,
) {
    let bike = bike.translation.xz();
    for (owner, mut body) in &mut owners {
        let is_near = bike.distance(owner.places[0]) < STEPS_ASIDE.0;
        let goal = owner.places[usize::from(is_near)];
        let at = body.translation.xz();
        let next = at.move_towards(goal, STEPS_ASIDE.1 * time.delta_secs());
        if next != at {
            body.translation = standing(&shape, next, owner.looks_at).translation;
        }
    }
}

/// The ground of a yard is no road: it shakes the client of a driver who does not slow down.
fn shake_the_client(
    yards: Res<Yards>,
    bike: Single<(&Transform, &LinearVelocity), With<Bike>>,
    time: Res<Time>,
    mut clients: Query<&mut Client>,
    mut bumped: MessageWriter<Bumped>,
    mut ridden: Local<f32>,
) {
    let (bike, velocity) = *bike;
    let (at, speed) = (bike.translation.xz(), velocity.0.with_y(0.0).length());
    let is_in = |yard: &Yard| {
        let place = yard.place.way().locate(at.x, at.y);
        let [first, last] = yard.place.openings.map(|it| it.along);
        (first..last).contains(&place.along) && place.across.abs() < 3.0
    };
    if speed < ROLLS || !yards.0.iter().any(is_in) {
        return;
    }
    *ridden += speed * time.delta_secs();
    if *ridden < SHAKES_EVERY {
        return;
    }
    *ridden -= SHAKES_EVERY;
    for mut client in &mut clients {
        client.comfort_mut().jolt(shake(speed));
        if benskin_sim::comfort::is_felt(shake(speed)) {
            bumped.write(Bumped);
        }
    }
}
