//! How those look whom a bike knocks over: people roll and get up, a hen and a goat turn over once and run.
//! Where they are does not change here.

use std::f32::consts::{PI, TAU};

use benskin_sim::shock::Moment;
use bevy::{ecs::system::SystemParam, prelude::*, transform::TransformSystems};

use crate::{
    floored::Floored,
    hazard::Running,
    thrown::{KNEELS, smooth},
    tumble::{self, Body, Skeleton, Tumble},
    walking::{Model, Shown, StandIn},
};

/// How much of the speed also goes up.
const UP: f32 = 0.3;
/// How much more the feet get than the head: the bike hits the legs.
const TRIPS: f32 = 0.5;
/// How fast a body comes back to the place that the game gives it, per second.
const COMES_BACK: f32 = 4.0;
/// How long an animal needs to turn over once, in seconds.
const TURNS_OVER: f32 = 0.7;
/// How high the middle of an animal goes meanwhile, in metres.
const HOPS: f32 = 0.18;
/// A softer push only frightens a goat, in metres per second.
const SOFT: f32 = 0.8;

/// A model that turns over once.
#[derive(Component, Debug, Clone, Copy)]
struct Flips {
    /// Since the hit, in seconds.
    seconds: f32,
    /// Around what, seen from the body.
    axis: Vec3,
    /// Where the model is without this.
    still: Option<Transform>,
}

impl Flips {
    fn new(axis: Vec3) -> Self {
        Self { seconds: 0.0, axis, still: None }
    }

    /// How it moves the model.
    fn turns(&self) -> Transform {
        let share = (self.seconds / TURNS_OVER).min(1.0);
        Transform::from_translation(Vec3::Y * HOPS * (PI * share).sin())
            .with_rotation(Quat::from_axis_angle(self.axis, TAU * share))
    }
}

/// Shows those whom a bike knocks over.
pub struct FlooredViewPlugin;

impl Plugin for FlooredViewPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(PreUpdate, put_back)
            .add_systems(Update, (stand, fall_over, trip, get_up).chain().before(tumble::fall))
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
    fallen: Query<(Entity, &Floored, &Transform), Added<Floored>>,
    looks: Looks,
) {
    for (body, floored, place) in &fallen {
        for model in looks.of(body) {
            let mut model = commands.entity(model);
            if let Some(points) = skeleton.points(model.id()) {
                let (velocity, tips) = throws(floored.thrown);
                let tumble = Tumble::new(Body::new(points, velocity, tips));
                model.insert((skeleton.of(model.id()), tumble));
            } else {
                model.insert(Flips::new(axis(place, floored.thrown)));
            }
        }
    }
}

type JustHit = (Entity, &'static Transform, &'static Running);

/// A goat rolls over, and runs on.
fn trip(mut commands: Commands, goats: Query<JustHit, Added<Running>>, looks: Looks) {
    for (goat, place, running) in goats.iter().filter(|it| it.2.hit.length() > SOFT) {
        for model in looks.of(goat) {
            commands.entity(model).insert(Flips::new(axis(place, running.hit)));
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
        let moment = Moment::after(floored.seconds, true);
        for &child in children {
            let Ok(mut tumble) = tumbles.get_mut(child) else { continue };
            let way = (place.translation - tumble.body.points()[0]).with_y(0.0);
            tumble.body.shift(way * (COMES_BACK * time.delta_secs()).min(1.0));
            tumble.weight = match moment {
                Moment::Gives | Moment::Slides => 1.0,
                Moment::Rises => 1.0 - smooth((moment.share(floored.seconds) / KNEELS).min(1.0)),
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

type Turning = (Entity, &'static mut Flips, &'static mut Transform);

/// After all others have placed the model.
fn flip(mut commands: Commands, time: Res<Time>, mut models: Query<Turning, Without<StandIn>>) {
    for (model, mut flips, mut place) in &mut models {
        flips.seconds += time.delta_secs();
        if flips.seconds >= TURNS_OVER {
            commands.entity(model).remove::<Flips>();
            continue;
        }
        flips.still = Some(*place);
        *place = flips.turns() * *place;
    }
}

fn put_back(mut models: Query<(&mut Flips, &mut Transform)>) {
    for (mut flips, mut place) in &mut models {
        if let Some(still) = flips.still.take() {
            *place = still;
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
    fn an_animal_turns_over_once_and_is_on_its_feet_again() {
        let after = |seconds| Flips { seconds, ..Flips::new(Vec3::X) }.turns();
        let (half, all) = (after(TURNS_OVER / 2.0), after(TURNS_OVER));
        assert!((half.rotation * Vec3::Y).y < -0.99 && half.translation.y > 0.1);
        assert!((all.rotation * Vec3::Y).y > 0.99 && all.translation.y < 0.01);
    }

    #[test]
    fn it_rolls_the_way_it_is_thrown() {
        let axis = axis(&Transform::IDENTITY, Vec3::Z);
        let top = Quat::from_axis_angle(axis, 0.3) * Vec3::Y;
        assert!(top.z > 0.0, "{top}");
    }
}
