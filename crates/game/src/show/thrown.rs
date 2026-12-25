//! The driver whom a hard crash throws off the bike: he flies on, rolls, gets up, walks back and
//! lifts the bike. When he does what is in `benskin_sim::shock`. It is for the eyes only: the
//! player's bike waits by itself, in [`knock`](crate::knock).

use benskin_sim::shock::Moment;
use bevy::prelude::*;

use crate::{
    bike::Bike,
    bike_view::Driver,
    ground::Shape,
    knock::Knocked,
    on_foot::{self, OnFoot},
    tumble::{Body, Skeleton, Tumble, TumblePlugin, Walls},
    walking::{Going, Keeps, MEND, Model, Models, Shown, looking},
};

/// Share of the speed of the bike that the driver keeps.
const FLIES_ON: f32 = 0.8;
/// Nobody flies on faster, in metres per second.
const FASTEST: f32 = 8.0;
/// How much more the head gets than the feet: the tank holds the legs back.
const TIPS: f32 = 0.35;
/// How much of the speed also goes up.
const UP: f32 = 0.35;
/// How far beside the bike he stands to lift it, in metres.
const BESIDE: f32 = 0.75;
/// How much of the time to get up he needs until he kneels, from 0 to 1.
const KNEELS: f32 = 0.6;

/// The driver on his way through the air and back.
#[derive(Component, Debug, Clone, Copy)]
pub struct Thrown {
    bike: Entity,
    model: Entity,
    /// Where he got up.
    up: Option<Vec3>,
}

/// Shows the driver whom a crash throws off.
pub struct ThrownPlugin;

impl Plugin for ThrownPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins(TumblePlugin).add_systems(
            Update,
            (throw.run_if(resource_exists::<Models>), let_go, come_back, hide_the_other).chain(),
        );
    }
}

/// How he leaves the bike: all of him, and what his head gets on top.
fn leaves(came: Vec3) -> (Vec3, Vec3) {
    let flat = came.with_y(0.0).clamp_length_max(FASTEST) * FLIES_ON;
    (flat + Vec3::Y * flat.length() * UP, flat * TIPS)
}

type JustHit = (Entity, &'static Transform, &'static Knocked);

/// His model comes with the crash, and takes over from the one that sits on the bike.
fn throw(
    mut commands: Commands,
    models: Res<Models>,
    bikes: Query<JustHit, (With<Bike>, Added<Knocked>)>,
    old: Query<Entity, With<Thrown>>,
) {
    // Asked for before the first crash, so that nobody waits for it then.
    let ready = models.ask_for(Model::Driver);
    for (bike, place, knocked) in &bikes {
        old.iter().for_each(|old| commands.entity(old).despawn());
        if !ready || !knocked.shock.falls() {
            continue;
        }
        let turned = Transform::from_rotation(Model::Driver.ahead());
        let model = commands.spawn((Model::Driver, turned)).id();
        commands
            .spawn((
                Name::new("Driver in the air"),
                Thrown { bike, model, up: None },
                Going::default(),
                *place,
                Visibility::Hidden,
            ))
            .add_child(model);
    }
}

/// Once his model is there, it starts where he sat.
fn let_go(
    mut commands: Commands,
    skeleton: Skeleton,
    drivers: Query<(Entity, &ChildOf), With<Driver>>,
    bikes: Query<&Knocked>,
    mut thrown: Query<(&Thrown, &mut Visibility)>,
    shown: Query<(), (With<Shown>, Without<Tumble>)>,
) {
    for (thrown, mut visibility) in &mut thrown {
        if !shown.contains(thrown.model) {
            continue;
        }
        let Ok(knocked) = bikes.get(thrown.bike) else { continue };
        let sat = drivers.iter().find(|(_, bike)| bike.parent() == thrown.bike);
        let Some(points) = sat.and_then(|(driver, _)| skeleton.points(driver)) else { continue };
        let (velocity, tips) = leaves(knocked.came);
        commands
            .entity(thrown.model)
            .insert((skeleton.of(thrown.model), Tumble::new(Body::new(points, velocity, tips))));
        *visibility = Visibility::Inherited;
    }
}

type Back =
    (Entity, &'static mut Thrown, &'static mut Transform, &'static mut Going, &'static Visibility);

fn come_back(
    mut commands: Commands,
    bikes: Query<(&Transform, &Knocked), Without<Thrown>>,
    walls: Walls,
    shape: Res<Shape>,
    mut thrown: Query<Back>,
    mut tumbles: Query<&mut Tumble>,
) {
    for (entity, mut thrown, mut place, mut going, visibility) in &mut thrown {
        let Ok((bike, knocked)) = bikes.get(thrown.bike) else {
            commands.entity(entity).despawn();
            continue;
        };
        if *visibility == Visibility::Hidden {
            continue;
        }
        let on_the_ground = |at: Vec3| at.with_y(shape.0.height(at.x, at.z));
        // The bike lies on the other side of its wheels.
        let beside = bike.translation + *bike.right() * knocked.side * BESIDE;
        let stands = on_the_ground(beside + walls.push(beside, on_foot::RADIUS));
        let to_the_bike = looking((bike.translation - stands).xz());
        let Ok(mut tumble) = tumbles.get_mut(thrown.model) else { continue };
        let hips = tumble.body.points()[0];
        let moment = knocked.moment();
        let share = smooth(moment.share(knocked.seconds));
        going.speed = 0.0;
        match moment {
            Moment::Gives | Moment::Slides => place.translation = on_the_ground(hips),
            Moment::Rises => {
                let up = *thrown.up.get_or_insert_with(|| {
                    let middle = hips.with_y(hips.y.max(shape.0.height(hips.x, hips.z) + 1.0));
                    on_the_ground(middle + walls.push(middle, on_foot::RADIUS))
                });
                *place = Transform::from_translation(up).with_rotation(looking((stands - up).xz()));
                tumble.weight = 1.0 - smooth((share / KNEELS).min(1.0));
                kneel(&mut commands, thrown.model, share < KNEELS);
            }
            Moment::Returns => {
                let up = thrown.up.unwrap_or(stands);
                let way = stands - up;
                let takes = Moment::Returns.lasts();
                *place = Transform::from_translation(on_the_ground(up + way * share))
                    .with_rotation(looking(way.xz()));
                going.speed = way.length() / takes;
                tumble.weight = 0.0;
                kneel(&mut commands, thrown.model, false);
            }
            Moment::Lifts | Moment::Rides => {
                *place = Transform::from_translation(stands).with_rotation(to_the_bike);
                kneel(&mut commands, thrown.model, share < 0.5);
            }
        }
    }
}

fn kneel(commands: &mut Commands, model: Entity, kneels: bool) {
    let mut model = commands.entity(model);
    if kneels {
        model.insert_if_new(Keeps { clip: MEND, at: Some(0.0) });
    } else {
        model.remove::<Keeps>();
    }
}

/// Slow at both ends.
fn smooth(share: f32) -> f32 {
    share * share * (3.0 - 2.0 * share)
}

/// There is only one driver: on the bike, on foot, or in the air.
pub(crate) fn hide_the_other(
    walkers: Query<(), With<OnFoot>>,
    thrown: Query<&Visibility, (With<Thrown>, Without<Driver>)>,
    mut drivers: Query<&mut Visibility, With<Driver>>,
) {
    let is_off = !walkers.is_empty() || thrown.iter().any(|it| *it != Visibility::Hidden);
    let look = if is_off { Visibility::Hidden } else { Visibility::Inherited };
    for mut driver in &mut drivers {
        driver.set_if_neq(look);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn he_flies_on_the_way_the_bike_went_and_never_too_fast() {
        let (slow, _) = leaves(Vec3::NEG_Z * 6.0);
        let (fast, tips) = leaves(Vec3::NEG_Z * 40.0);
        assert!(slow.z < 0.0 && slow.y > 0.0 && fast.z < slow.z);
        assert!((fast + tips).length() < 1.5 * FASTEST);
    }
}
