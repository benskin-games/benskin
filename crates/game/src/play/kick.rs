//! The driver kicks animals away, on foot or from the bike. Whom he reaches is in
//! `benskin_sim::kick`.
//!
//! An animal knows that it was kicked by its ears: a kick is like the worst noise. So every
//! animal who hears runs away in its own manner.

use benskin_sim::{
    contact::Wobble,
    crossing::Who,
    kick::{self as rule, FLEES_FOR, PUSHES_THE_BIKE, SPARED_FOR, Stance, Target},
    lying::Lying,
};
use bevy::{ecs::system::SystemParam, prelude::*};

use crate::{
    bike::{self, Bike, Wobbling},
    busy::Busy,
    chase::Chaser,
    crossing::{Crosser, Crossing},
    floored::Floored,
    ground::Shape,
    hazard::{Goat, knocked_over},
    knock::Knocked,
    noise::{self, Hears},
    on_foot::{self, OnFoot},
};

/// How fast he turns to what he kicks, per second.
const TURNING: f32 = 18.0;
/// Where a kick into the air goes, seen from the middle of the driver on foot and of the bike.
const INTO_THE_AIR: [Vec3; 2] = [Vec3::new(0.12, -0.35, -0.95), Vec3::new(0.95, -0.1, 0.2)];
/// How far an animal is thrown in the first second, in metres.
const THROWS: f32 = 3.0;

/// The player wants the driver to kick.
#[derive(Message, Debug, Clone, Copy, PartialEq, Eq)]
pub struct Kick;

/// The driver on foot, or the bike that he rides, while he kicks.
#[derive(Component, Debug, Clone, Copy, PartialEq)]
pub struct Kicks {
    /// How far he is.
    pub kick: rule::Kick,
    /// Where the shoe goes, seen from the body that has this.
    pub aim: Vec3,
    target: Option<Entity>,
}

/// An animal that was just kicked.
#[derive(Component, Debug, Clone, Copy, PartialEq)]
pub struct Kicked {
    /// Since then, in seconds.
    pub since: f32,
}

/// A kick hit an animal.
#[derive(Message, Debug, Clone, Copy, PartialEq)]
pub struct KickLanded {
    /// Which animal.
    pub who: Entity,
    /// Where the shoe met it.
    pub at: Vec3,
}

/// Whether an animal is there that the driver can kick now.
#[derive(Resource, Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct CanKick(pub bool);

/// Lets the driver kick.
pub struct KickPlugin;

impl Plugin for KickPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<CanKick>()
            .add_message::<Kick>()
            .add_message::<KickLanded>()
            .add_systems(
                FixedUpdate,
                // An animal hears of its kick in the same step.
                (get_up, get_over_it, look_out, begin, swing)
                    .chain()
                    .after(on_foot::walk)
                    .before(noise::listen)
                    .before(bike::drive),
            );
    }
}

type Walker = (Entity, &'static Transform, Has<Busy>, Has<Kicks>);
type OnlyTheBike = (With<Bike>, Without<OnFoot>);
type Ridden = (Entity, &'static Transform, Has<Knocked>, Has<Kicks>);
type Animals<'w, 's> = Query<
    'w,
    's,
    (Entity, &'static Transform, &'static Hears, Option<&'static Chaser>, Option<&'static Crosser>),
    (Without<Kicked>, Without<Floored>, Without<Bike>, Without<OnFoot>),
>;

/// The driver, and the animals around him.
#[derive(SystemParam)]
struct Around<'w, 's> {
    walker: Option<Single<'w, 's, Walker, With<OnFoot>>>,
    bike: Option<Single<'w, 's, Ridden, OnlyTheBike>>,
    animals: Animals<'w, 's>,
}

impl Around<'_, '_> {
    /// The body that kicks, when his legs are free.
    fn kicker(&self) -> Option<(Entity, &Transform, Stance)> {
        let (body, place, is_kept, kicks, stance) =
            match (self.walker.as_deref(), self.bike.as_deref()) {
                (Some(&(body, place, works, kicks)), _) => {
                    (body, place, works, kicks, Stance::Stands)
                }
                (None, Some(&(body, place, falls, kicks))) => {
                    (body, place, falls, kicks, Stance::Rides)
                }
                (None, None) => return None,
            };
        (!is_kept && !kicks).then_some((body, place, stance))
    }

    /// Whom he kicks at now.
    fn target(&self) -> Option<Entity> {
        let (body, place, stance) = self.kicker()?;
        let (bodies, near): (Vec<_>, Vec<_>) = self
            .animals
            .iter()
            // Nobody kicks a chick.
            .filter(|(.., crosser)| crosser.is_none_or(|it| it.who != Who::Chick))
            .map(|(animal, at, hears, chaser, _)| {
                let attacks = chaser.is_some_and(|chaser| chaser.attacks(body));
                (animal, seen(place, at.translation, hears, attacks))
            })
            .unzip();
        rule::choose(stance, &near).map(|at| bodies[at])
    }
}

/// An animal as this body sees it.
fn seen(body: &Transform, at: Vec3, hears: &Hears, attacks: bool) -> Target {
    let way = at - body.translation;
    let ahead = bike::heading(body);
    let (ahead, right) = (way.dot(ahead), way.dot(ahead.cross(Vec3::Y)));
    Target { who: hears.0.hearer(), ahead, right, attacks }
}

fn look_out(around: Around, mut can: ResMut<CanKick>) {
    can.set_if_neq(CanKick(around.target().is_some()));
}

fn begin(mut commands: Commands, mut asked: MessageReader<Kick>, around: Around) {
    if asked.read().count() == 0 {
        return;
    }
    let Some((body, _, stance)) = around.kicker() else { return };
    let aim = INTO_THE_AIR[usize::from(stance == Stance::Rides)];
    let target = around.target();
    commands.entity(body).insert(Kicks { kick: rule::Kick::default(), aim, target });
}

type Kicker = (
    Entity,
    &'static mut Kicks,
    &'static mut Transform,
    Has<OnFoot>,
    Option<&'static mut Wobbling>,
);
type Kickable = (&'static Transform, &'static mut Hears, Option<&'static Chaser>, Has<Goat>);

/// The shoe follows the animal until it hits. An animal that got away in time is not hit.
fn swing(
    mut commands: Commands,
    (time, shape): (Res<Time>, Res<Shape>),
    mut kickers: Query<Kicker>,
    mut animals: Query<Kickable, Without<Kicks>>,
    (mut crossings, crossers): (Query<&mut Crossing>, Query<(), With<Crosser>>),
    mut landed: MessageWriter<KickLanded>,
) {
    let seconds = time.delta_secs();
    for (body, mut kicks, mut place, stands, wobbling) in &mut kickers {
        let lands = kicks.kick.step(seconds);
        if kicks.kick.is_over() {
            commands.entity(body).remove::<Kicks>();
            continue;
        }
        if kicks.kick.has_landed() && !lands {
            continue;
        }
        let Some(target) = kicks.target else { continue };
        let Ok((animal, mut hears, chaser, is_goat)) = animals.get_mut(target) else { continue };
        let way = (animal.translation - place.translation).with_y(0.0);
        if stands && way != Vec3::ZERO {
            let turned = Quat::from_rotation_y((-way.x).atan2(-way.z));
            place.rotation = place.rotation.slerp(turned, 1.0 - (-TURNING * seconds).exp());
        }
        let who = hears.0.hearer();
        let Vec3 { x, z, .. } = animal.translation;
        let at = Vec3::new(x, shape.0.height(x, z) + rule::height(who), z);
        kicks.aim = place.rotation.inverse() * (at - place.translation);
        if !lands {
            continue;
        }
        let stance = if stands { Stance::Stands } else { Stance::Rides };
        let attacks = chaser.is_some_and(|chaser| chaser.attacks(body));
        let seen = seen(&place, animal.translation, &hears, attacks);
        if !seen.is_in_reach(stance) {
            continue;
        }
        hears.0.is_struck(place.translation.xz().into(), FLEES_FOR);
        let thrown = way.normalize_or(bike::heading(&place)) * THROWS;
        let mut body = commands.entity(target);
        body.insert(Kicked { since: 0.0 });
        if rule::rolls(who) {
            let lying = Lying::animal((7.0 * (x + z)).fract().abs());
            if is_goat {
                body.insert(knocked_over(thrown, lying));
            } else if crossers.contains(target) {
                crossings.iter_mut().for_each(|mut it| it.knock_over(target, thrown, lying));
            } else {
                body.insert(Floored { seconds: 0.0, thrown, lying });
            }
        }
        landed.write(KickLanded { who: target, at });
        if let Some(mut wobbling) = wobbling {
            wobbling.0 = Wobble::after_a_touch(PUSHES_THE_BIKE, seen.right > 0.0);
        }
    }
}

/// The goats on the street and those who cross get up by themselves.
type LiesThere = (With<Kicked>, Without<Goat>, Without<Crosser>);

fn get_up(
    mut commands: Commands,
    time: Res<Time>,
    mut animals: Query<(Entity, &mut Floored), LiesThere>,
) {
    for (animal, mut floored) in &mut animals {
        floored.seconds += time.delta_secs();
        if floored.is_over() {
            commands.entity(animal).remove::<Floored>();
        }
    }
}

fn get_over_it(
    mut commands: Commands,
    time: Res<Time>,
    mut animals: Query<(Entity, &mut Kicked, Has<Floored>)>,
) {
    for (animal, mut kicked, lies) in &mut animals {
        kicked.since += time.delta_secs();
        if kicked.since >= SPARED_FOR && !lies {
            commands.entity(animal).remove::<Kicked>();
        }
    }
}
