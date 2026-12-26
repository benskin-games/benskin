//! The people of the town, who live their lives beside the streets around the player. What they do is
//! in `benskin_sim::townsfolk`.
//!
//! They are not in `SimulationPlugin`: without this plugin, nobody strolls.

mod bodies;

use std::time::Duration;

use benskin_sim::{
    slip,
    townsfolk::{Company, Does, Haunt, HauntKind, Haunts, Seen, Vehicle, Walker, wanted},
    weather::Weather,
};
use bevy::{platform::collections::HashMap, prelude::*};

use crate::{
    bike,
    bystanders::{self, Astray, BystandersPlugin},
    cars::Car,
    crossing::RealBike,
    floor::Floor,
    floored::Floored,
    footing::Footing,
    games::OpenGame,
    ground::Town,
    noise::{self, Hears},
    on_foot::{OnFoot, Player},
    seeds::{Behaviour, ReadSeeds, Seeds},
    town::Things,
    travel::{MakesAhead, MapStage, OnEachMap, ThisMap},
    way_home::{self, WaysHome},
    weather::Day,
};

use bodies::bodies;

/// How often the game looks who is out.
const LOOKS_EVERY: Duration = Duration::from_millis(250);
/// People are simply there, instead of coming out of a door, further than this share of the reach.
const EDGE: f32 = 0.8;
/// They leave once they are this much further than the reach.
const LEAVES: f32 = 1.12;
/// Behind the player, people come and go from this distance, in metres.
const BEHIND: f32 = 16.0;
/// A player who moved further than this between two looks has jumped, in metres.
const JUMPED: f32 = 30.0;
/// How long nobody comes to the place of those who went home, at least and at most, in seconds.
const PAUSE: (f32, f32) = (4.0, 20.0);
/// Whatever is further than this from the player is in nobody's way, in metres.
const DRIVES_NEAR: f32 = 120.0;
/// The feet follow the ground in each step up to this far from the player, in metres.
const SEES_FEET: f32 = 25.0;
/// Further away, they follow it in one step out of this many.
const FEELS_EVERY: u32 = 8;
/// A bike slower than this is a thing to walk around, in metres per second.
const STANDS: f32 = 1.2;

/// Who strolls through the town.
#[derive(Resource, Debug, Clone, Copy, PartialEq)]
pub struct Townsfolk {
    /// The same seed always gives the same people.
    pub seed: u64,
    /// How many companies are out at once, at most. Each has one to three people.
    pub most: usize,
    /// How far from the player they live, in metres.
    pub reach: f32,
}

impl Townsfolk {
    /// Nobody.
    pub const EMPTY: Self = Self { seed: 0, most: 0, reach: 0.0 };
}

impl Default for Townsfolk {
    fn default() -> Self {
        Self { seed: 1225, most: 16, reach: 65.0 }
    }
}

/// People who are out together.
#[derive(Component, Debug)]
pub struct Together {
    rule: Company,
    /// The number of the place where they live.
    haunt: usize,
    bodies: Vec<Entity>,
}

impl Together {
    /// What they do.
    #[must_use]
    pub fn does(&self) -> Does {
        self.rule.does()
    }

    /// Their bodies.
    #[must_use]
    pub fn bodies(&self) -> &[Entity] {
        &self.bodies
    }
}

/// The body of someone who strolls.
#[derive(Component, Debug, Clone, Copy, PartialEq)]
pub struct Townsperson {
    /// Who it is.
    pub who: Walker,
    /// Another number is someone else.
    pub number: u8,
    /// Which way they look, as `x` and `z`.
    pub towards: Vec2,
    /// What they do.
    pub does: Does,
    /// Whether they have someone to talk to.
    pub has_company: bool,
}

/// Where people live, and who comes next.
#[derive(Resource, Default)]
pub(crate) struct Life {
    haunts: Haunts,
    /// Those that shall have people, once it is their turn.
    queue: Vec<usize>,
    /// How many companies each place had, and when the next one may come.
    past: HashMap<usize, (u32, f32)>,
    /// The number of the last company.
    number: u32,
    player: Option<Vec2>,
    until_next_look: f32,
    /// Counts the steps, so that not everyone feels the ground in the same one.
    steps: u32,
}

impl Life {
    /// Whether the player is suddenly somewhere else. Then the street is full from the first moment.
    fn jumped(&self, here: Vec2) -> bool {
        self.player.is_none_or(|last| last.distance(here) > JUMPED)
    }
}

/// Lets the people of the town live their lives.
pub struct TownsfolkPlugin;

impl Plugin for TownsfolkPlugin {
    fn build(&self, app: &mut App) {
        if !app.is_plugin_added::<BystandersPlugin>() {
            app.add_plugins(BystandersPlugin);
        }
        app.init_resource::<Townsfolk>()
            .init_resource::<Seeds>()
            .init_resource::<Life>()
            .makes_ahead::<Haunts>()
            .on_each_map(MapStage::Now, || find_the_haunts)
            .add_systems(OpenGame, begin_again.after(ReadSeeds))
            .add_systems(
                FixedUpdate,
                (choose, come, think, live)
                    .chain()
                    .after(noise::listen)
                    .after(way_home::go_home)
                    .after(bystanders::go),
            );
    }
}

/// Each map has other people. Those of the last one stay behind.
fn find_the_haunts(
    mut commands: Commands,
    map: ThisMap,
    mut life: ResMut<Life>,
    there: Query<(Entity, &Together)>,
) {
    there.iter().for_each(|(entity, company)| leave(&mut commands, entity, company));
    *life = Life { haunts: map.part(), ..default() };
}

/// Another game has other people.
fn begin_again(mut commands: Commands, mut life: ResMut<Life>, there: Query<(Entity, &Together)>) {
    there.iter().for_each(|(entity, company)| leave(&mut commands, entity, company));
    *life = Life { haunts: std::mem::take(&mut life.haunts), ..default() };
}

type Everyone<'w, 's> = Query<'w, 's, (Entity, &'static mut Together)>;

/// Looks who shall be out around the player, and sends the others home.
fn choose(
    mut commands: Commands,
    (time, folk): (Res<Time>, Res<Townsfolk>),
    day: Option<Res<Day>>,
    player: Player,
    mut life: ResMut<Life>,
    things: Option<Res<Things>>,
    mut there: Everyone,
) {
    life.until_next_look -= time.delta_secs();
    let here = player.place().translation.xz();
    if life.until_next_look > 0.0 && !folk.is_changed() && !life.jumped(here) {
        return;
    }
    life.until_next_look = LOOKS_EVERY.as_secs_f32();
    let share = |haunt: &Haunt| match &day {
        Some(day) => haunt.share(day.hour(), day.weather() == Weather::Rain),
        None => 1.0,
    };
    let is_out = |number| there.iter().any(|it| it.1.haunt == number);
    let wanted = wanted(&life.haunts, (here.into(), folk.reach), folk.most, share, is_out);
    for (entity, mut company) in &mut there {
        let at = Vec2::from(company.rule.members()[0].at);
        let away = at.distance(here);
        if is_broken(things.as_deref(), &life.haunts.all()[company.haunt]) {
            company.rule.get_up();
        }
        // Nobody vanishes from the ground.
        let shall_stay = wanted.contains(&company.haunt) || company.rule.misses_someone();
        if away > folk.reach * LEAVES || (!shall_stay && is_behind(&player, at)) {
            leave(&mut commands, entity, &company);
        } else if !shall_stay && away < folk.reach {
            company.rule.go_home();
        }
    }
    let is_new = |number: &usize| {
        let haunt = &life.haunts.all()[*number];
        there.iter().all(|it| it.1.haunt != *number) && !is_broken(things.as_deref(), haunt)
    };
    // The first of them is the last in the queue, because it comes next.
    let queue = wanted.into_iter().rev().filter(is_new).collect();
    life.queue = queue;
}

/// Whether a bike rode into this table today. The trader puts it back overnight.
fn is_broken(things: Option<&Things>, haunt: &Haunt) -> bool {
    let (x, z) = haunt.at;
    haunt.kind == HauntKind::Table
        && things.is_some_and(|things| things.broken().any(|it| it.contains(x, z)))
}

fn leave(commands: &mut Commands, entity: Entity, company: &Together) {
    for body in company.bodies.iter().copied().chain([entity]) {
        commands.entity(body).try_despawn();
    }
}

fn is_behind(player: &Player, at: Vec2) -> bool {
    let to = at - player.place().translation.xz();
    to.length() > BEHIND && player.ahead().dot(to) < -0.4 * to.length()
}

/// One company comes in each step, because it takes time to find a way. After a jump they all come at
/// once.
fn come(
    mut commands: Commands,
    (time, folk, seeds): (Res<Time>, Res<Townsfolk>, Res<Seeds>),
    (ways, floor): (Res<WaysHome>, Floor),
    day: Option<Res<Day>>,
    player: Player,
    mut life: ResMut<Life>,
    there: Query<&Together>,
) {
    let here = player.place().translation.xz();
    let jumped = life.jumped(here);
    life.player = Some(here);
    let hour = day.map_or(12.0, |day| day.hour());
    let seed = seeds.with(Behaviour::Townsfolk, folk.seed);
    let now = time.elapsed_secs();
    let mut taken: Vec<_> = there.iter().map(|it| it.rule.goal()).collect();
    while let Some(number) = life.queue.pop() {
        let haunt = life.haunts.all()[number];
        let (count, since) = life.past.get(&number).copied().unwrap_or_default();
        let at = Vec2::from(haunt.at);
        let is_unseen = at.distance(here) > EDGE * folk.reach || is_behind(&player, at);
        if now < since && !jumped {
            continue;
        }
        life.number = life.number.wrapping_add(1);
        // By where it is and not by its number, so a new quarter changes nobody elsewhere.
        let place = u64::from(haunt.at.0.to_bits()) << 32 | u64::from(haunt.at.1.to_bits());
        let place = place ^ u64::from(count) << 32;
        let id = (life.number, seed ^ place.wrapping_mul(0x9E37_79B9_7F4A_7C15));
        // Nobody walks to a table or into a field: its people come when nobody looks.
        if haunt.kind.is_apart() && !jumped && !is_unseen {
            continue;
        }
        let company = if jumped || is_unseen {
            Company::at(id, &haunt, hour, ways.ways(), &taken)
        } else {
            Company::from_a_door(id, &haunt, hour, ways.ways(), &taken)
        };
        let Some(rule) = company else {
            // Something stands there, or no door is near: it can wait.
            life.past.insert(number, (count, now + PAUSE.1));
            if jumped { continue } else { break }
        };
        taken.push(rule.goal());
        life.past.insert(number, (count + 1, now));
        let bodies = bodies(&mut commands, &rule, &floor);
        commands.spawn((Name::new("Townsfolk"), Together { rule, haunt: number, bodies }));
        if !jumped {
            break;
        }
    }
}

/// The first one who wants to go on finds out where.
fn think(ways: Res<WaysHome>, life: Res<Life>, mut there: Query<&mut Together>) {
    if !there.iter().any(|it| it.rule.wants_to_go()) {
        return;
    }
    let taken: Vec<_> = there.iter().map(|it| it.rule.goal()).collect();
    if let Some(mut company) = there.iter_mut().find(|it| it.rule.wants_to_go()) {
        company.rule.think(&life.haunts, ways.ways(), &taken);
    }
}

type OnWheels<'w, 's> = (
    Query<'w, 's, (&'static Transform, &'static avian3d::prelude::LinearVelocity), Bikes>,
    Query<'w, 's, (&'static Transform, &'static Car), Without<Townsperson>>,
);
type Bikes = (RealBike, Without<Townsperson>, Without<Car>);
type Others = (Or<(With<Hears>, With<OnFoot>)>, NotThem);
type NotThem = (Without<Townsperson>, Without<ChildOf>, Without<Car>);
type Body =
    (&'static mut Townsperson, &'static mut Transform, &'static Hears, Has<Floored>, Has<Astray>);

/// Everyone goes on with what they do.
pub(crate) fn live(
    mut commands: Commands,
    (time, floor, footing): (Res<Time>, Floor, Footing),
    mut life: ResMut<Life>,
    (bikes, cars): OnWheels,
    others: Query<&Transform, Others>,
    mut there: Everyone,
    mut bodies: Query<Body>,
) {
    if there.is_empty() {
        return;
    }
    let seconds = time.delta_secs();
    let ground = footing.now();
    life.steps = life.steps.wrapping_add(1);
    let steps = life.steps;
    let here = life.player.unwrap_or_default();
    let is_near = |at: &Transform| at.translation.xz().distance(here) < DRIVES_NEAR;
    let cars = cars.iter().filter(|(place, car)| car.is_here() && is_near(place));
    let cars = cars.map(|(place, car)| Vehicle {
        at: place.translation.xz().into(),
        velocity: ((place.rotation * Vec3::Z).xz() * car.speed()).into(),
        half_width: car.half().x,
    });
    let bikes = bikes.iter().filter(|(place, _)| is_near(place)).map(|(place, velocity)| Vehicle {
        at: place.translation.xz().into(),
        velocity: velocity.xz().into(),
        half_width: bike::SIZE.x / 2.0,
    });
    let vehicles: Vec<_> = bikes.chain(cars).collect();
    let stands = |it: &&Vehicle| Vec2::from(it.velocity).length() < STANDS;
    let on_foot = others.iter().filter(|at| is_near(at)).map(|at| (0, at.translation.xz().into()));
    let on_foot = on_foot.chain(vehicles.iter().filter(stands).map(|it| (0, it.at)));
    let numbered = there.iter().flat_map(|(_, company)| {
        company.rule.members().iter().map(|member| (company.rule.number(), member.at))
    });
    let everyone: Vec<_> = on_foot.chain(numbered).collect();
    let seen = Seen { vehicles: &vehicles, others: &everyone };
    for (entity, mut company) in &mut there {
        let first = company.bodies.first().and_then(|body| bodies.get(*body).ok());
        let (hurry, at) = first.map_or((1.0, Vec3::ZERO), |it| (it.2.0.pace(), it.1.translation));
        // The ground takes the most time, and nobody sees a step of a centimetre from far away.
        let is_turn = steps.wrapping_add(company.rule.number()).is_multiple_of(FEELS_EVERY);
        let feels = is_turn || at.xz().distance(here) < SEES_FEET;
        let grip = if feels { slip::on_foot(ground.grip(at)) } else { 1.0 };
        let company = &mut *company;
        for (number, body) in company.bodies.iter().enumerate() {
            let astray = bodies.get(*body).ok().filter(|it| it.4);
            company.rule.strays(number, astray.map(|it| it.1.translation.xz().into()));
        }
        company.rule.step(seconds, hurry * grip, seen);
        let does = company.rule.does();
        for (member, body) in company.rule.members().iter().zip(&company.bodies) {
            let Ok((mut person, mut place, _, is_down, is_astray)) = bodies.get_mut(*body) else {
                continue;
            };
            if !is_astray && place.translation.xz() != Vec2::from(member.at) {
                (place.translation.x, place.translation.z) = member.at;
                if feels {
                    *place = floor.body(member.at);
                }
            }
            let towards = if is_down { person.towards } else { member.towards.into() };
            person.set_if_neq(Townsperson { does, towards, ..*person });
        }
        if does == Does::IsHome {
            let (least, most) = PAUSE;
            let share = company.haunt as f32 * 0.618 % 1.0;
            let next = time.elapsed_secs() + least + (most - least) * share;
            life.past.entry(company.haunt).or_default().1 = next;
            leave(&mut commands, entity, company);
        }
    }
}
