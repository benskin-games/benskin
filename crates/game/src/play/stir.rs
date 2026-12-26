//! Who touches the water on the street. Wheels and feet do it by themselves; anyone else sends
//! [`Stirs`]. `water.rs` shows the waves of it, and `puffs.rs` the drops.

use avian3d::prelude::LinearVelocity;
use bevy::{ecs::system::SystemParam, prelude::*};

use crate::{
    bike::{self, Motorbike},
    cars::Car,
    hazard::{PUDDLE_SIZE, Puddle},
    river_level::RiverLevel,
    weather::Wetness,
};

/// Something touches the water once. Where no water is, nothing happens.
#[derive(Message, Debug, Clone, Copy, PartialEq)]
pub struct Stirs {
    /// The place on the map, along `x` and `z`.
    pub at: Vec2,
    /// How hard, from 0 to 1: about 0.15 for a muzzle that drinks, 0.5 for a foot, and 0.9 for a
    /// pig that rolls.
    pub strength: f32,
}

/// Someone whose steps stir the water that they walk through.
#[derive(Component, Debug, Clone, Copy, PartialEq)]
#[require(Tread)]
pub struct Wades {
    /// How hard a step is, as in [`Stirs`].
    pub strength: f32,
    /// From one step to the next, in metres.
    pub stride: f32,
}

impl Wades {
    /// Someone who walks.
    pub const PERSON: Self = Self { strength: 0.5, stride: 0.5 };
    /// Someone who runs: longer steps, and harder ones.
    pub const RUNNER: Self = Self { strength: 0.65, stride: 0.8 };
}

/// The last step of someone who walks.
#[derive(Component, Debug, Default)]
struct Tread {
    at: Option<Vec2>,
    is_left: bool,
}

/// The last place where each wheel pushed the water. A bike uses two of them, and a car four.
#[derive(Component, Debug, Default)]
struct Tracks([Option<Vec2>; 4]);

/// A wheel that rolls pushes the water again after this distance, in metres.
const PUSH_EVERY: f32 = 0.14;
/// Who moves further than this between two frames did not walk there, in metres.
const JUMP: f32 = 2.5;
/// How hard a wheel pushes when it hardly rolls, and what full speed adds.
const SLOW_WHEEL: f32 = 0.22;
const FAST_WHEEL: f32 = 0.4;
/// What the wide tyre of a car adds.
const WIDE_WHEEL: f32 = 0.2;
/// In metres per second.
const FULL_SPEED: f32 = 9.0;
/// Above this, water stands in the ruts of the street too.
pub(crate) const FLOODED_FROM: f32 = 0.35;

/// The water on the street, in the rivers and in the sea. A dry puddle is hidden.
#[derive(SystemParam)]
pub struct Waters<'w, 's> {
    puddles: Query<'w, 's, (&'static Transform, &'static Visibility), With<Puddle>>,
    wetness: Option<Res<'w, Wetness>>,
    rivers: RiverLevel<'w>,
}

impl Waters<'_, '_> {
    /// Every puddle that has water now.
    pub(crate) fn shown(&self) -> impl Iterator<Item = &Transform> {
        let shown = self.puddles.iter().filter(|(_, shown)| **shown != Visibility::Hidden);
        shown.map(|(place, _)| place)
    }

    /// How wet the street is, from 0 to 1.
    pub(crate) fn wetness(&self) -> f32 {
        self.wetness.as_ref().map_or(0.0, |wetness| wetness.0)
    }

    /// The puddle that covers this point of the street.
    #[must_use]
    pub fn at(&self, point: Vec2) -> Option<&Transform> {
        self.shown().find(|place| covers(place, point))
    }

    /// The height of the water that something touches at this point: of a puddle, a river or the sea.
    /// Who is on a bridge touches none.
    #[must_use]
    pub fn level(&self, point: Vec2) -> Option<f32> {
        let is_open = || {
            let waters = self.rivers.waters()?;
            let is_free = waters.bridge_at(point.x, point.y).is_none();
            (is_free && self.rivers.depth(point) > 0.0).then(|| self.rivers.surface(point))
        };
        let puddle = self.at(point).map(|puddle| puddle.translation.y);
        puddle.or_else(is_open)
    }

    /// The height that the rivers and the sea have at this point, whether they reach it or not.
    pub(crate) fn open_level(&self, point: Vec2) -> f32 {
        self.rivers.surface(point)
    }

    /// Whether a foot can stir water at this point: in a puddle, a river or the sea, or anywhere on a
    /// flooded street.
    #[must_use]
    pub fn reach(&self, point: Vec2) -> bool {
        self.wetness() > FLOODED_FROM || self.level(point).is_some()
    }
}

/// Whether the water of a puddle at this place covers a point of the street.
pub(crate) fn covers(puddle: &Transform, point: Vec2) -> bool {
    let away = (point - puddle.translation.xz()) / (PUDDLE_SIZE.xz() * puddle.scale.xz() / 2.0);
    away.length() < 0.95
}

/// Lets wheels and feet stir the water.
pub(crate) struct StirPlugin;

impl Plugin for StirPlugin {
    fn build(&self, app: &mut App) {
        app.add_message::<Stirs>()
            .register_required_components::<Motorbike, Tracks>()
            .register_required_components::<Car, Tracks>()
            .add_systems(Update, (roll, drive, walk));
    }
}

/// The places between two others where something touches the ground again, and the last of them.
fn along(from: Vec2, to: Vec2, every: f32) -> impl Iterator<Item = Vec2> {
    let count = (from.distance(to) / every) as u32;
    let step = (to - from).normalize_or_zero() * every;
    (1..=count).map(move |number| from + step * number as f32)
}

impl Tracks {
    /// The wheels are here now, and push the water on their way.
    fn follow(
        &mut self,
        wheels: impl IntoIterator<Item = Vec3>,
        strength: f32,
        stirs: &mut MessageWriter<Stirs>,
    ) {
        for (last, wheel) in self.0.iter_mut().zip(wheels) {
            let wheel = wheel.xz();
            let from = last.filter(|last| last.distance(wheel) < JUMP);
            let Some(from) = from else {
                *last = Some(wheel);
                continue;
            };
            for at in along(from, wheel, PUSH_EVERY) {
                stirs.write(Stirs { at, strength });
                *last = Some(at);
            }
        }
    }
}

/// How hard a wheel pushes at this speed, in metres per second.
fn wheel(speed: f32) -> f32 {
    SLOW_WHEEL + FAST_WHEEL * (speed / FULL_SPEED).min(1.0)
}

fn roll(
    mut bikes: Query<(&Transform, &LinearVelocity, &mut Tracks), With<Motorbike>>,
    mut stirs: MessageWriter<Stirs>,
) {
    for (bike, velocity, mut tracks) in &mut bikes {
        let half = bike::heading(bike) * (bike::WHEELBASE / 2.0);
        let wheels = [bike.translation + half, bike.translation - half];
        tracks.follow(wheels, wheel(velocity.length()), &mut stirs);
    }
}

fn drive(mut cars: Query<(&Car, &Transform, &mut Tracks)>, mut stirs: MessageWriter<Stirs>) {
    for (car, place, mut tracks) in &mut cars {
        // A car that waits for its next road is nowhere.
        if !car.is_here() {
            *tracks = Tracks::default();
            continue;
        }
        let tyres = car.kind().tyres();
        let tyres = tyres.map(|(x, z)| place.transform_point(Vec3::new(x, 0.0, z)));
        tracks.follow(tyres, wheel(car.speed()) + WIDE_WHEEL, &mut stirs);
    }
}

fn walk(
    mut walkers: Query<(&Transform, &Wades, &mut Tread, Option<&InheritedVisibility>)>,
    mut stirs: MessageWriter<Stirs>,
) {
    for (place, wades, mut tread, shown) in &mut walkers {
        let here = place.translation.xz();
        let from = tread.at.filter(|last| last.distance(here) < JUMP);
        let (Some(from), true) = (from, shown.is_none_or(|shown| shown.get())) else {
            tread.at = Some(here);
            continue;
        };
        for step in along(from, here, wades.stride) {
            // One foot after the other, each a little beside the middle.
            let aside = (here - from).normalize_or_zero().perp() * 0.09;
            let foot = if tread.is_left { step - aside } else { step + aside };
            stirs.write(Stirs { at: foot, strength: wades.strength });
            tread.at = Some(step);
            tread.is_left = !tread.is_left;
        }
    }
}

#[cfg(test)]
mod tests {
    use bevy::ecs::system::RunSystemOnce;

    use super::*;
    use crate::{hazard::Goat, on_foot::OnFoot};

    #[test]
    fn a_puddle_covers_its_oval_and_no_corner() {
        let puddle = Transform::from_xyz(5.0, 0.0, -10.0).with_scale(Vec3::new(0.5, 1.0, 0.5));
        assert!(covers(&puddle, Vec2::new(5.6, -10.0)));
        assert!(!covers(&puddle, Vec2::new(5.7, -10.9)));
        assert!(!covers(&puddle, Vec2::new(5.0, -12.0)));
    }

    #[test]
    fn a_puddle_that_dried_out_has_no_water_and_a_flooded_street_has_it_everywhere() {
        let mut world = World::new();
        let puddle = world.spawn((Puddle, Transform::default(), Visibility::Inherited)).id();
        let reaches = |world: &mut World, point: Vec2| {
            world.run_system_once(move |waters: Waters| waters.reach(point)).unwrap()
        };
        assert!(reaches(&mut world, Vec2::ZERO) && !reaches(&mut world, Vec2::X * 9.0));
        world.entity_mut(puddle).insert(Visibility::Hidden);
        assert!(!reaches(&mut world, Vec2::ZERO));
        world.insert_resource(Wetness(1.0));
        assert!(reaches(&mut world, Vec2::X * 9.0));
    }

    /// The steps of someone who is at each of these places in turn.
    fn steps(who: impl Bundle, places: &[f32]) -> Vec<Stirs> {
        let mut world = World::new();
        world.init_resource::<Messages<Stirs>>();
        let walker = world.spawn((who, Transform::default())).id();
        for &z in places {
            world.get_mut::<Transform>(walker).unwrap().translation.z = z;
            world.run_system_once(walk).unwrap();
        }
        world.resource_mut::<Messages<Stirs>>().drain().collect()
    }

    #[test]
    fn a_walker_puts_one_foot_after_the_other() {
        let steps = steps(Wades::PERSON, &[0.0, 0.3, 0.6, 0.9, 1.2, 1.2]);
        assert_eq!(steps.len(), 2, "{steps:?}");
        assert!(steps[0].at.x * steps[1].at.x < 0.0, "{steps:?}");
    }

    #[test]
    fn the_driver_and_a_goat_stir_the_water_with_their_feet() {
        assert!(!steps(OnFoot { view: 0.0 }, &[0.0, 0.6]).is_empty());
        assert!(!steps(Goat, &[0.0, 0.6]).is_empty());
    }

    #[test]
    fn who_is_put_somewhere_else_leaves_no_steps_on_the_way() {
        assert!(steps(Wades::PERSON, &[0.0, 60.0]).is_empty());
    }

    #[test]
    fn a_fast_wheel_pushes_harder_and_leaves_no_gap() {
        let pushes = |speed: f32| {
            let mut world = World::new();
            world.init_resource::<Messages<Stirs>>();
            let velocity = LinearVelocity(Vec3::NEG_Z * speed);
            let bike = world.spawn((Motorbike, Transform::default(), velocity)).id();
            world.entity_mut(bike).insert(Tracks::default());
            for frame in 0..5 {
                world.get_mut::<Transform>(bike).unwrap().translation.z =
                    -speed / 60.0 * frame as f32;
                world.run_system_once(roll).unwrap();
            }
            world.resource_mut::<Messages<Stirs>>().drain().collect::<Vec<_>>()
        };
        let (slow, fast) = (pushes(3.0), pushes(12.0));
        // Two wheels, 0.2 m and 0.8 m.
        assert_eq!((slow.len(), fast.len()), (2, 10));
        assert!(fast[0].strength > 1.5 * slow[0].strength);
    }
}
