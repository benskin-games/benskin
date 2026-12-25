//! People on foot beside the street who jump out of the way of a bike, or fall under it. Then they
//! walk back to where they were. When someone jumps or falls is in `benskin_sim::bystander`.
//!
//! Whoever moves someone with a [`Bystander`] leaves them alone while they are [`Astray`].

use avian3d::prelude::LinearVelocity;
use benskin_sim::{
    bystander::{self, JUMPS, Meets, meets},
    crossing::scare,
    lying::Lying,
    map::Lot,
};
use bevy::prelude::*;

use crate::{
    bike::{self, Bike, Motorbike},
    client::Client,
    crossing::{self, RealBike, Scared},
    floored::{Floored, KnockedOver},
    ground::Shape,
    town::Things,
};

/// How fast they walk back, in metres per second.
const WALKS: f32 = 1.2;
/// How quickly they turn, per second.
const TURNS: f32 = 6.0;
/// Room that a body needs beside a wall or a table, in metres.
const NEEDS: f32 = 0.18;
/// The same beside a bike with its driver, in metres.
const BESIDE: f32 = 0.3;
/// Whatever stands further away is in nobody's way, in metres.
const REACH: f32 = 12.0;
/// They stand as before once they are turned this close to it, in radians.
const STANDS_AGAIN: f32 = 0.05;
/// Where something is in the way, they try to walk around it at these angles, in radians.
const AROUND: [f32; 7] = [0.0, 0.5, -0.5, 1.0, -1.0, 1.6, -1.6];

/// Someone on foot whom a bike can frighten.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub struct Bystander {
    /// Whether a fast bike knocks them over. No child, and nobody with a baby.
    pub can_fall: bool,
}

/// Someone who had to leave their place because of a bike.
#[derive(Component, Debug, Clone, Copy, PartialEq)]
pub struct Astray {
    /// Where they were, and how they stood there.
    home: Transform,
    /// The place that they jump to.
    jumps: Option<Vec2>,
}

/// Lets people jump and fall.
pub struct BystandersPlugin;

impl Plugin for BystandersPlugin {
    fn build(&self, app: &mut App) {
        app.add_message::<KnockedOver>()
            .add_message::<Scared>()
            .add_systems(FixedUpdate, (meet, go).chain().before(crossing::cross));
    }
}

type OnFoot = (With<Bystander>, Without<Motorbike>);
type Person =
    (Entity, &'static Bystander, &'static Transform, Option<&'static mut Astray>, Has<Floored>);
type Bikes = (RealBike, Without<Bystander>);

/// Everyone looks at the bikes that come at them.
fn meet(
    mut commands: Commands,
    things: Res<Things>,
    bikes: Query<(Entity, &Transform, &LinearVelocity, Has<Bike>), Bikes>,
    mut people: Query<Person, OnFoot>,
    mut clients: Query<&mut Client>,
    (mut falls, mut scared): (MessageWriter<KnockedOver>, MessageWriter<Scared>),
) {
    for (body, person, place, astray, is_down) in &mut people {
        let at = place.translation.xz();
        // Whoever lies there only rolls aside.
        let can_fall = person.can_fall && !is_down;
        let met = bikes.iter().find_map(|(bike, place, velocity, is_the_players)| {
            let seen = bystander::Bike {
                at: place.translation.xz().into(),
                velocity: velocity.xz().into(),
                half_width: bike::SIZE.x / 2.0,
                half_length: bike::SIZE.z / 2.0,
            };
            Some((bike, velocity.length(), is_the_players, meets(&seen, at.into(), can_fall)?))
        });
        let Some((bike, speed, is_the_players, met)) = met else { continue };
        let mut now = astray.as_deref().copied().unwrap_or(Astray { home: *place, jumps: None });
        match met {
            Meets::Falls((x, z)) => {
                now.jumps = None;
                // Another place, another chance.
                let lying = Lying::person((at.x * 0.37 + at.y * 0.73).rem_euclid(1.0));
                let thrown = Vec3::new(x, 0.0, z);
                commands.entity(body).insert(Floored { seconds: 0.0, thrown, lying });
                falls.write(KnockedOver { who: body, bike, speed });
                if is_the_players {
                    scared.write(Scared { speed });
                    clients.iter_mut().for_each(|mut it| it.comfort_mut().jolt(scare(speed)));
                }
            }
            // They keep to the way that they chose first.
            Meets::Jumps(_) if now.jumps.is_some() => {}
            Meets::Jumps(jump) => {
                let can_go = |to: &Vec2| {
                    [0.25, 0.5, 0.75, 1.0].iter().all(|it| is_free(&things, at, at.lerp(*to, *it)))
                };
                let ways = [jump.to, jump.or].map(Vec2::from);
                now.jumps = Some(ways.into_iter().find(can_go).unwrap_or(ways[0]));
            }
        }
        if let Some(mut astray) = astray {
            astray.set_if_neq(now);
        } else {
            commands.entity(body).insert(now);
        }
    }
}

type Gone = (Entity, &'static mut Astray, &'static mut Transform, Option<&'static mut Floored>);

/// Those who left their place jump, slide, lie there and walk back. While a bike stands in their
/// place, they wait beside it.
fn go(
    mut commands: Commands,
    (time, shape, things): (Res<Time>, Res<Shape>, Res<Things>),
    bikes: Query<&Transform, Bikes>,
    mut people: Query<Gone, OnFoot>,
) {
    if people.is_empty() {
        return;
    }
    let seconds = time.delta_secs();
    let bikes: Vec<Lot> = bikes.iter().map(ground_of).collect();
    let is_taken = |at: Vec2| bikes.iter().any(|lot| lot.contains(at.x, at.y));
    let blend = 1.0 - (-TURNS * seconds).exp();
    for (body, mut astray, mut place, floored) in &mut people {
        let at = place.translation.xz();
        let is_down = floored.is_some();
        let mut to = at;
        if let Some(mut floored) = floored {
            to += floored.thrown.xz() * Lying::slides(floored.seconds) * seconds;
            floored.seconds += seconds;
            if floored.is_over() {
                commands.entity(body).remove::<Floored>();
            }
        }
        if let Some(goal) = astray.jumps {
            let (next, arrives) = bystander::goes(at.into(), goal.into(), JUMPS, seconds);
            to = next.into();
            if arrives || !is_free(&things, at, to) {
                astray.jumps = None;
            }
        } else if !is_down && !is_taken(astray.home.translation.xz()) {
            let home = astray.home;
            let (next, arrives) =
                bystander::goes(at.into(), home.translation.xz().into(), WALKS, seconds);
            to = around(at, next.into(), |to| {
                is_free(&things, at, to) && (is_taken(at) || !is_taken(to))
            });
            let turned = if arrives { home.rotation } else { looks(to - at, place.rotation) };
            place.rotation = place.rotation.slerp(turned, blend);
            if arrives && place.rotation.angle_between(turned) < STANDS_AGAIN {
                *place = home;
                commands.entity(body).remove::<Astray>();
                continue;
            }
        }
        if to != at && is_free(&things, at, to) {
            let up = place.translation.y - shape.0.height(at.x, at.y);
            place.translation = Vec3::new(to.x, shape.0.height(to.x, to.y) + up, to.y);
        }
    }
}

/// The ground that a bike takes, with room for the body of someone beside it.
pub(crate) fn ground_of(bike: &Transform) -> Lot {
    let half = (bike::SIZE.z / 2.0 + BESIDE, bike::SIZE.x / 2.0 + BESIDE);
    Lot::around(bike.translation.xz().into(), half, bike::heading(bike).xz().into())
}

/// Turns someone whose front is at `+z` to look this way. Whoever does not move stays as they are.
fn looks(way: Vec2, now: Quat) -> Quat {
    if way == Vec2::ZERO { now } else { Quat::from_rotation_y(f32::atan2(way.x, way.y)) }
}

/// The next step of someone who wants to go there. They walk around whatever stands in the way.
fn around(at: Vec2, to: Vec2, is_free: impl Fn(Vec2) -> bool) -> Vec2 {
    let ways = AROUND.iter().map(|&angle| at + Vec2::from_angle(angle).rotate(to - at));
    ways.into_iter().find(|to| is_free(*to)).unwrap_or(at)
}

/// Whether someone can stand there, or at least does not walk into anything new.
fn is_free(things: &Things, from: Vec2, to: Vec2) -> bool {
    let holds = |lot: &Lot, at: Vec2| lot.grown(NEEDS).contains(at.x, at.y);
    things.solids_near(to, REACH).all(|lot| holds(&lot, from) || !holds(&lot, to))
}
