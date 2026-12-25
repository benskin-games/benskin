//! How those look whom a bike knocks over: people roll, lie there and get up. A hen and
//! a goat turn over once, lie on their side, get up and run. So does an animal that the driver kicks.
//! Where they are does not change here.

use std::f32::consts::{FRAC_PI_2, PI, TAU};

use benskin_sim::shock::Moment;
use bevy::{ecs::system::SystemParam, prelude::*, transform::TransformSystems};

use crate::{
    chase::Chaser,
    crossing::Crosser,
    floored::Floored,
    hazard::GOAT_SIZE,
    patch,
    strays::Stray,
    thrown::{KNEELS, smooth},
    tumble::{self, Body, Skeleton, Tumble},
    walking::{Model, Shown, StandIn},
    watering::Drinker,
};

/// How much of the speed also goes up.
const UP: f32 = 0.3;
/// How much more the feet get than the head: the bike hits the legs.
const TRIPS: f32 = 0.5;
/// How fast a body comes back to the place that the game gives it, per second.
const COMES_BACK: f32 = 4.0;
/// Someone on the ground moves a little this often, in seconds.
const STIRS: f32 = 1.3;
/// How far an animal rocks when it does, in radians: everyone sees that it is well.
const ROCKS: f32 = 0.16;
/// How long an animal needs to turn over once, in seconds.
const TURNS_OVER: f32 = 0.7;
/// How high the middle of an animal goes meanwhile, in metres.
const HOPS: f32 = 0.18;

/// How the body of an animal is built.
#[derive(Debug, Clone, Copy)]
struct Build {
    /// From its tail to its head, seen from the body.
    long: Vec3,
    /// Its length, height and width, in metres.
    size: [f32; 3],
    /// How high its middle is above the place of the body, in metres.
    middle: f32,
}

type Animal = (
    Option<&'static Crosser>,
    Option<&'static Chaser>,
    Option<&'static Drinker>,
    Option<&'static Stray>,
);

impl Build {
    /// A goat on the street looks along its `x`, and every other animal along its `z`.
    fn of(animal: (Option<&Crosser>, Option<&Chaser>, Option<&Drinker>, Option<&Stray>)) -> Self {
        let along_z = |size| Self { long: Vec3::Z, size, middle: 0.0 };
        match animal {
            (Some(crosser), ..) => along_z(crosser.who.size()),
            (_, Some(chaser), ..) => along_z(chaser.beast().size()),
            (_, _, Some(drinker), _) => along_z(drinker.guest().size()),
            // The place of this one is between its feet.
            (.., Some(stray)) => {
                let size = stray.kind().size();
                Self { middle: size[1] / 2.0, ..along_z(size) }
            }
            _ => Self { long: Vec3::X, size: GOAT_SIZE.to_array(), middle: 0.0 },
        }
    }
}

/// A model that turns over once and lies on its side.
#[derive(Component, Debug, Clone, Copy)]
struct Flips {
    /// Around what it turns over, seen from the body.
    axis: Vec3,
    /// From its tail to its head, seen from the body.
    long: Vec3,
    /// How high its middle is above the place of the body, in metres.
    middle: f32,
    /// How much lower its middle is when it lies on its side, in metres.
    lower: f32,
    /// Where the model is without this.
    still: Option<Transform>,
    /// Its dark patch, which stays on the ground, and where that one is on the model.
    patch: Option<(Entity, Transform)>,
}

impl Flips {
    fn new(axis: Vec3, build: Build) -> Self {
        let Build { long, size: [_, height, width], middle } = build;
        Self { axis, long, middle, lower: (height - width) / 2.0, still: None, patch: None }
    }

    /// How it moves the model, some `seconds` after the hit. It has got up again by the share `up`.
    fn turns(&self, seconds: f32, up: f32) -> Transform {
        let share = (seconds / TURNS_OVER).min(1.0);
        let lies = smooth(share) * (1.0 - smooth(up));
        let turned = Quat::from_axis_angle(self.axis, TAU * share);
        let beat = (seconds / STIRS).fract();
        let rocks = ROCKS * (TAU * 2.0 * beat).sin() * (1.0 - 2.0 * beat).max(0.0);
        let on_its_side = Quat::from_axis_angle(self.long, (FRAC_PI_2 + rocks) * lies);
        let turned = on_its_side * turned;
        let middle = Vec3::Y * self.middle;
        let hops = Vec3::Y * (HOPS * (PI * share).sin() - self.lower * lies);
        Transform::from_translation(middle + hops - turned * middle).with_rotation(turned)
    }
}

/// Shows those whom a bike knocks over.
pub struct FlooredViewPlugin;

impl Plugin for FlooredViewPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(PreUpdate, put_back)
            .add_systems(Update, (stand, fall_over, get_up).chain().before(tumble::fall))
            .add_systems(PostUpdate, flip.before(TransformSystems::Propagate));
    }
}

type NewModel = (With<Shown>, Without<Tumble>, Without<Flips>);

/// The models that someone has now.
#[derive(SystemParam)]
struct Looks<'w, 's> {
    children: Query<'w, 's, &'static Children>,
    models: Query<'w, 's, &'static InheritedVisibility, (With<Model>, NewModel)>,
}

impl Looks<'_, '_> {
    fn of(&self, body: Entity) -> impl Iterator<Item = Entity> {
        let children = self.children.get(body).into_iter().flatten().copied();
        children.filter(|it| self.models.get(*it).is_ok_and(|look| look.get()))
    }
}

/// Around what a thing rolls that goes this way, seen from a body that is turned like this.
fn axis(body: &Transform, way: Vec3) -> Vec3 {
    let across = Vec3::Y.cross(way).try_normalize().unwrap_or(Vec3::X);
    body.rotation.inverse() * across
}

/// How a hit from a bike throws someone: all of them, and what the head gets on top.
fn throws(thrown: Vec3) -> (Vec3, Vec3) {
    let faster = thrown * (1.0 + TRIPS / 2.0);
    (faster + Vec3::Y * thrown.length() * UP, -thrown * TRIPS)
}

fn fall_over(
    mut commands: Commands,
    skeleton: Skeleton,
    fallen: Query<(Entity, &Floored, &Transform, Animal), Added<Floored>>,
    looks: Looks,
) {
    for (body, floored, place, animal) in &fallen {
        for model in looks.of(body) {
            let mut model = commands.entity(model);
            if let Some(points) = skeleton.points(model.id()) {
                let (velocity, tips) = throws(floored.thrown);
                let tumble = Tumble::new(Body::new(points, velocity, tips));
                model.insert((skeleton.of(model.id()), tumble));
            } else {
                model.insert(Flips::new(axis(place, floored.thrown), Build::of(animal)));
            }
        }
    }
}

/// The body stays near the place that the game gives it, and its clip takes over again.
fn get_up(
    time: Res<Time>,
    fallen: Query<(&Floored, &Transform, &Children)>,
    mut tumbles: Query<&mut Tumble>,
) {
    for (floored, place, children) in &fallen {
        let second = floored.second();
        let moment = Moment::after(second, true);
        let beat = |seconds: f32| (seconds / STIRS) as usize;
        let stirs = floored.lying.is_still(floored.seconds)
            && beat(floored.seconds) != beat(floored.seconds - time.delta_secs());
        for &child in children {
            let Ok(mut tumble) = tumbles.get_mut(child) else { continue };
            let way = (place.translation - tumble.body.points()[0]).with_y(0.0);
            tumble.body.shift(way * (COMES_BACK * time.delta_secs()).min(1.0));
            if stirs {
                tumble.body.stirs(beat(floored.seconds));
            }
            tumble.weight = match moment {
                Moment::Gives | Moment::Slides => 1.0,
                Moment::Rises => 1.0 - smooth((moment.share(second) / KNEELS).min(1.0)),
                _ => 0.0,
            };
        }
    }
}

/// Whoever is on their feet again has no body without strength.
fn stand(
    mut commands: Commands,
    mut up: RemovedComponents<Floored>,
    children: Query<&Children>,
    tumbles: Query<(), With<Tumble>>,
) {
    for body in up.read() {
        for &child in children.get(body).into_iter().flatten() {
            if tumbles.contains(child) {
                commands.entity(child).remove::<Tumble>();
            }
        }
    }
}

type Turning = (
    Entity,
    &'static ChildOf,
    Option<&'static Children>,
    &'static mut Flips,
    &'static mut Transform,
);
type OnlyModels = (Without<StandIn>, Without<patch::Lying>);

/// After all others have placed the model.
fn flip(
    mut commands: Commands,
    fallen: Query<&Floored>,
    mut models: Query<Turning, OnlyModels>,
    mut patches: Query<&mut Transform, With<patch::Lying>>,
) {
    for (model, body, parts, mut flips, mut place) in &mut models {
        let Ok(floored) = fallen.get(body.parent()) else {
            commands.entity(model).remove::<Flips>();
            continue;
        };
        flips.still = Some(*place);
        let up = floored.lying.gets_up(floored.seconds);
        let still = place.compute_affine();
        *place = flips.turns(floored.seconds, up) * *place;
        for &part in parts.into_iter().flatten() {
            let Ok(mut patch) = patches.get_mut(part) else { continue };
            flips.patch = Some((part, *patch));
            let there = place.compute_affine().inverse() * still * patch.compute_affine();
            *patch = Transform::from_matrix(there.into());
        }
    }
}

fn put_back(
    mut models: Query<(&mut Flips, &mut Transform), OnlyModels>,
    mut patches: Query<&mut Transform, With<patch::Lying>>,
) {
    for (mut flips, mut place) in &mut models {
        if let Some(still) = flips.still.take() {
            *place = still;
        }
        if let Some((patch, there)) = flips.patch.take()
            && let Ok(mut patch) = patches.get_mut(patch)
        {
            *patch = there;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_legs_go_away_from_under_whoever_is_hit() {
        let (all, head) = throws(Vec3::Z * 5.0);
        assert!(all.z > 5.0 && all.y > 0.0, "{all}");
        assert!(head.z < 0.0 && (all + head).z > 0.0, "{head}");
    }

    #[test]
    fn an_animal_turns_over_lies_on_its_side_and_is_on_its_feet_again() {
        let goat = Build::of((None, None, None, None));
        let flips = Flips::new(Vec3::Z, goat);
        let top = |it: Transform| (it.rotation * Vec3::Y).y;
        let (half, lies) = (flips.turns(TURNS_OVER / 2.0, 0.0), flips.turns(3.0, 0.0));
        assert!(top(half) < -0.5 && half.translation.y > 0.0, "{half:?}");
        assert!(top(lies).abs() < ROCKS && lies.translation.y < -0.1, "{lies:?}");
        let up = flips.turns(9.0, 1.0);
        assert!(top(up) > 0.99 && up.translation.y.abs() < 0.01, "{up:?}");
    }

    #[test]
    fn an_animal_with_its_place_between_its_feet_never_turns_through_the_ground() {
        let build = Build { long: Vec3::Z, size: [0.6, 0.4, 0.2], middle: 0.2 };
        let flips = Flips::new(Vec3::X, build);
        for step in 0..60 {
            let middle = flips.turns(step as f32 * 0.05, 0.0) * (Vec3::Y * 0.2);
            assert!(middle.y > 0.09, "{middle}");
        }
    }

    #[test]
    fn it_rolls_the_way_it_is_thrown() {
        let axis = axis(&Transform::IDENTITY, Vec3::Z);
        let top = Quat::from_axis_angle(axis, 0.3) * Vec3::Y;
        assert!(top.z > 0.0, "{top}");
    }
}
