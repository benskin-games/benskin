//! People on foot beside the street whom a bike knocks over. They make room only for one that hardly
//! moves. Then they walk back to where they were. Who falls is in `benskin_sim::bystander`.
//!
//! Whoever moves someone with a [`Bystander`] leaves them alone while they are [`Astray`].

use avian3d::prelude::LinearVelocity;
use benskin_sim::{
    bystander::{self, JUMPS, Meets, meets},
    crash::Obstacle,
    crossing::scare,
    lying::Lying,
    map::Lot,
};
use bevy::prelude::*;

use crate::{
    bike::{self, Bike, Fitted, Motorbike},
    client::Client,
    crossing::{self, RealBike, Scared},
    floor::Floor,
    floored::{Floored, KnockedOver},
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

/// Someone on foot whom a bike can knock over.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub struct Bystander {
    /// Whether they get out of the way by themselves and turn their own model, as those do who walk
    /// through the town. Then this only makes them fall and brings them back.
    pub has_own_way: bool,
}

/// Someone who had to leave their place because of a bike.
#[derive(Component, Debug, Clone, Copy, PartialEq)]
pub struct Astray {
    /// Where they were, and how they stood there.
    home: Transform,
    /// The place that they jump to.
    jumps: Option<Vec2>,
}

/// Lets people fall.
pub struct BystandersPlugin;

impl Plugin for BystandersPlugin {
    fn build(&self, app: &mut App) {
        app.add_message::<KnockedOver>()
            .add_message::<Scared>()
            .add_systems(FixedUpdate, (meet, go).chain().before(crossing::cross));
    }
}

type OnFoot = (With<Bystander>, Without<Motorbike>);
type Person = (
    Entity,
    &'static Bystander,
    &'static Transform,
    Option<&'static mut Astray>,
    Has<Floored>,
    Option<&'static Visibility>,
);
type Bikes = (RealBike, Without<Bystander>);
type Rides =
    (Entity, &'static Transform, &'static LinearVelocity, Has<Bike>, Option<&'static Fitted>);

/// Everyone looks at the bikes that come at them.
fn meet(
    mut commands: Commands,
    things: Res<Things>,
    bikes: Query<Rides, Bikes>,
    mut people: Query<Person, OnFoot>,
    mut clients: Query<&mut Client>,
    (mut falls, mut scared): (MessageWriter<KnockedOver>, MessageWriter<Scared>),
) {
    for (body, person, place, astray, is_down, look) in &mut people {
        // They are inside a house, on a bike or not there yet.
        if look == Some(&Visibility::Hidden) {
            continue;
        }
        let at = place.translation.xz();
        let met = bikes.iter().find_map(|(bike, place, velocity, is_the_players, fitted)| {
            let seen = bystander::Bike {
                at: place.translation.xz().into(),
                velocity: velocity.xz().into(),
                half_width: bike::half_width(bike::kind_of(fitted)),
                half_length: bike::SIZE.z / 2.0,
            };
            Some((bike, velocity.length(), is_the_players, meets(&seen, at.into(), is_down)?))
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
                falls.write(KnockedOver { who: body, what: Obstacle::Person, bike, speed });
                if is_the_players {
                    scared.write(Scared { speed });
                    clients.iter_mut().for_each(|mut it| it.comfort_mut().jolt(scare(speed)));
                }
            }
            // They keep to the way that they chose first.
            Meets::Jumps(_) if now.jumps.is_some() => {}
            Meets::Jumps(_) if person.has_own_way && astray.is_none() => continue,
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

type Gone = (
    Entity,
    &'static Bystander,
    &'static mut Astray,
    &'static mut Transform,
    Option<&'static mut Floored>,
);

/// Those who left their place jump, slide, lie there and walk back. While a bike stands in their
/// place, they wait beside it.
pub(crate) fn go(
    mut commands: Commands,
    (time, floor, things): (Res<Time>, Floor, Res<Things>),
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
    for (body, person, mut astray, mut place, floored) in &mut people {
        let at = place.translation.xz();
        let is_down = floored.is_some();
        let (mut to, mut walks_home) = (at, false);
        if let Some(mut floored) = floored {
            let slides = at + floored.thrown.xz() * Lying::slides(floored.seconds) * seconds;
            if !goes_deeper(&things, at, slides) {
                to = slides;
            }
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
        } else if !is_down && person.has_own_way && is_taken(astray.home.translation.xz()) {
            // They know another place, and how to walk around a bike.
            commands.entity(body).remove::<Astray>();
        } else if !is_down && !is_taken(astray.home.translation.xz()) {
            let home = astray.home;
            let (next, arrives) =
                bystander::goes(at.into(), home.translation.xz().into(), WALKS, seconds);
            walks_home = true;
            to = around(at, next.into(), |to| {
                leads_home(&things, (at, to), home.translation.xz())
                    && (is_taken(at) || !is_taken(to))
            });
            let turned = if person.has_own_way || arrives {
                home.rotation
            } else {
                looks(to - at, place.rotation)
            };
            place.rotation = place.rotation.slerp(turned, blend);
            if arrives && place.rotation.angle_between(turned) < STANDS_AGAIN {
                *place = home;
                commands.entity(body).remove::<Astray>();
                continue;
            }
        }
        if to != at && (walks_home || is_free(&things, at, to)) {
            let up = place.translation.y - floor.height(at.x, at.y);
            place.translation = Vec3::new(to.x, floor.height(to.x, to.y) + up, to.y);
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
    things.solids_near(to, REACH).all(|lot| holds(&lot, from) || !holds(&lot, to))
}

/// The same for someone whose place is there. It may be on a veranda, which is a part of the house.
fn leads_home(things: &Things, (from, to): (Vec2, Vec2), home: Vec2) -> bool {
    let others = things.solids_near(to, REACH).filter(|lot| !lot.contains(home.x, home.y));
    { others }.all(|lot| holds(&lot, from) || !holds(&lot, to))
}

fn holds(lot: &Lot, at: Vec2) -> bool {
    lot.grown(NEEDS).contains(at.x, at.y)
}

/// Whether someone on a veranda or beside goods would go further into the wall or the goods.
fn goes_deeper(things: &Things, from: Vec2, to: Vec2) -> bool {
    things.solids_near(to, REACH).any(|lot| {
        let middle = Vec2::from(lot.middle());
        lot.contains(from.x, from.y) && middle.distance(to) < middle.distance(from)
    })
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use benskin_sim::{
        floors::{Floors, Slab},
        map::{Building, BuildingKind},
    };
    use bevy::ecs::system::RunSystemOnce;

    use super::*;
    use crate::{floor::Raised, ground::Shape};

    fn house() -> Building {
        Building {
            kind: BuildingKind::House,
            area: Lot::around((0.0, 0.0), (4.0, 4.0), (0.0, 1.0)),
            height: 3.0,
            towards: (1.0, 0.0),
            variant: 0,
        }
    }

    /// Someone falls on a veranda and slides for a second. Returns where they lie, and where someone
    /// is who stands there.
    fn slides(veranda: Slab, thrown: Vec3) -> (Vec3, Vec3) {
        let shape = Shape::default();
        let ground = shape.0.height(0.0, 0.0);
        let mut floors = Floors::default();
        floors.add(&house(), ground, &[veranda]);
        let mut world = World::new();
        world.insert_resource(shape);
        world.insert_resource(Raised(floors));
        world.init_resource::<Things>();
        world.init_resource::<Time>();
        world.resource_mut::<Time>().advance_by(Duration::from_micros(15_625));
        let floor = |world: &mut World, at: Vec2| {
            world.run_system_once(move |floor: Floor| floor.body(at.into())).unwrap()
        };
        let place = floor(&mut world, Vec2::ZERO);
        let lying = Lying::person(0.5);
        let who = (
            Bystander { has_own_way: true },
            Astray { home: place, jumps: None },
            Floored { seconds: 0.0, thrown, lying },
            place,
        );
        let who = world.spawn(who).id();
        (0..64).for_each(|_| world.run_system_once(go).unwrap());
        let lies = world.get::<Transform>(who).unwrap().translation;
        (lies, floor(&mut world, lies.xz()).translation)
    }

    #[test]
    fn whoever_falls_on_a_veranda_lies_on_it() {
        let veranda = Slab { sides: (-6.0, 6.0), ends: (-6.0, 6.0), up: 0.4 };
        let (lies, stands) = slides(veranda, Vec3::X * 4.0);
        assert!(lies.x > 1.0, "they do not slide");
        assert!((lies.y - stands.y).abs() < 1e-3, "{} and not {}", lies.y, stands.y);
    }

    #[test]
    fn whoever_fell_off_a_veranda_walks_back_to_it() {
        let mut world = World::new();
        world.init_resource::<Shape>();
        world.insert_resource(Things::only(house()));
        world.init_resource::<Time>();
        world.resource_mut::<Time>().advance_by(Duration::from_micros(15_625));
        let home = Transform::from_xyz(3.5, 1.0, 0.0);
        let who = (
            Bystander { has_own_way: true },
            Astray { home, jumps: None },
            Transform::from_xyz(6.0, 1.0, 0.0),
        );
        let who = world.spawn(who).id();
        (0..(4 * 64)).for_each(|_| world.run_system_once(go).unwrap());
        assert!(world.get::<Astray>(who).is_none(), "they stay outside");
        assert_eq!(*world.get::<Transform>(who).unwrap(), home);
    }

    #[test]
    fn whoever_slides_off_a_veranda_lies_on_the_ground() {
        let veranda = Slab { sides: (-6.0, 6.0), ends: (-6.0, 0.5), up: 0.4 };
        let (lies, stands) = slides(veranda, Vec3::X * 4.0);
        assert!(lies.x > 1.0, "they do not slide");
        assert!((lies.y - stands.y).abs() < 1e-3, "{} and not {}", lies.y, stands.y);
    }
}
