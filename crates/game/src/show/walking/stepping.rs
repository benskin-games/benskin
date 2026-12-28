//! Feet and wheels that follow the way someone really goes.

use std::{f32::consts::FRAC_PI_2, time::Duration};

use avian3d::prelude::LinearVelocity;
use bevy::{
    animation::{AnimatedBy, RepeatAnimation},
    ecs::system::SystemParam,
    prelude::*,
};

use super::{
    ANGER, CATCH_BREATH, DRINK, KNEEL, Keeps, Model, Models, PAY, SIT_ORDER, STOP_ORDER, Shown,
    StandIn, Standing, Variant, WALLOW,
    model::{HEAD_GOES_DOWN, STANDS},
};
pub(crate) use crate::bike::looking;
use crate::{floored::Floored, hazard::Goat, mirror::Eye};

/// How long one movement melts into the next.
const MELTS: Duration = Duration::from_millis(250);
/// How fast a goat turns around, per second.
const TURNING: f32 = 6.0;
/// Radius of a wheel of the handcart, in metres.
const WHEEL_RADIUS: f32 = 0.33;
/// These end, and then stay as they are.
const ONCE: [&str; 6] = [CATCH_BREATH, STOP_ORDER, SIT_ORDER, PAY, KNEEL, ANGER];
/// How much later in their steps each one is than the one before, in seconds.
const OUT_OF_STEP: f32 = 0.37;

/// How someone really goes. It sits on the body, and its models are its children.
#[derive(Component, Debug, Default, Clone, Copy, PartialEq)]
pub struct Going {
    /// In metres per second.
    pub(crate) speed: f32,
    /// In metres, since the start.
    pub(crate) way: f32,
    pub(super) last: Option<Vec3>,
    /// Where they went last, seen from above.
    pub(super) towards: Vec2,
}

impl Going {
    /// Turns something that looks towards `-z` to where this body goes.
    pub(crate) fn heading(&self) -> Option<Quat> {
        (self.towards != Vec2::ZERO).then(|| looking(self.towards))
    }
}

/// A model that rolls as a whole, as far as its body goes. In its file it stands on the ground.
#[derive(Component, Debug, Clone, Copy)]
pub(crate) struct Rolls {
    /// Its middle, from the middle of the body, in metres.
    pub(crate) middle: Vec3,
    /// In metres.
    pub(crate) radius: f32,
}

pub(super) type EitherLook = Or<(With<Model>, With<StandIn>)>;

/// The goats have no front for the physics: they only look where they go. One on the ground slides
/// without turning.
pub(super) fn face_ahead(
    time: Res<Time>,
    goats: Query<&LinearVelocity, (With<Goat>, Without<Floored>)>,
    mut models: Query<(Option<&Model>, &ChildOf, &mut Transform), EitherLook>,
) {
    let blend = 1.0 - (-TURNING * time.delta_secs()).exp();
    for (model, body, mut place) in &mut models {
        let Ok(velocity) = goats.get(body.parent()) else { continue };
        // The plain shape already looks ahead.
        let ahead = model.map_or(Quat::IDENTITY, |model| model.ahead());
        let across = Quat::from_rotation_y(-FRAC_PI_2.copysign(velocity.x)) * ahead;
        place.rotation = place.rotation.slerp(across, blend);
    }
}

type WhoSteps = (
    &'static Model,
    Option<&'static Variant>,
    Option<&'static Standing>,
    Option<&'static Keeps>,
    &'static ChildOf,
    &'static InheritedVisibility,
    &'static mut Shown,
);

/// Tells who was in the last picture: of the player, of a mirror, of the water, or as a shadow.
#[derive(SystemParam)]
pub(super) struct Pictures<'w, 's> {
    cameras: Query<'w, 's, (), Eye>,
    parts: Query<'w, 's, (&'static ViewVisibility, Option<&'static Children>)>,
}

impl Pictures<'_, '_> {
    /// Whether one of these skins was there, or its copy in the water. Without a camera, everyone counts
    /// as seen, and so does a model without a skin.
    pub(super) fn show(&self, skins: &[Entity]) -> bool {
        let is_in = |part: Entity| self.parts.get(part).is_ok_and(|(seen, _)| seen.get());
        let copies = |skin: Entity| self.parts.get(skin).ok().and_then(|(_, copies)| copies);
        self.cameras.is_empty()
            || skins.is_empty()
            || skins.iter().any(|&skin| {
                is_in(skin) || copies(skin).is_some_and(|copies| copies.iter().any(is_in))
            })
    }
}

/// Finds the bones that a movement moves.
#[derive(SystemParam)]
pub(super) struct Limbs<'w, 's> {
    children: Query<'w, 's, &'static Children>,
    moved: Query<'w, 's, &'static AnimatedBy>,
}

impl Limbs<'_, '_> {
    /// What this player moves. What someone holds or carries may have a player of its own.
    fn of(&self, player: Entity) -> Vec<Entity> {
        let is_its_own = |&part: &Entity| self.moved.get(part).is_ok_and(|it| it.0 == player);
        std::iter::once(player)
            .chain(self.children.iter_descendants(player))
            .filter(is_its_own)
            .collect()
    }
}

/// Plays the movement that fits the speed. Those whom nobody sees stand still, after a first movement:
/// without one, they would come into view with their arms stretched out, as in their file.
///
/// Bevy works out every bone of a paused movement too, and most people of the town are hidden. So they
/// also give their graph back until someone sees them again. Their bones forget who moves them: on the
/// best level, Bevy would ask some 27,000 of them in each frame.
pub(super) fn step(
    mut commands: Commands,
    models: Res<Models>,
    limbs: Limbs,
    bodies: Query<&Going>,
    mut shown: Query<WhoSteps>,
    pictures: Pictures,
    mut players: Query<(&mut AnimationPlayer, &mut AnimationTransitions)>,
) {
    for (model, variant, standing, keeps, body, visible, mut shown) in &mut shown {
        let Some(bones) = shown.player else { continue };
        let Ok((mut player, mut transitions)) = players.get_mut(bones) else { continue };
        let Ok(going) = bodies.get(body.parent()) else { continue };
        if shown.plays.is_some() && !(visible.get() && pictures.show(&shown.skins)) {
            if !player.all_paused() {
                player.pause_all();
                shown.rests = true;
                commands.entity(bones).try_remove::<AnimationGraphHandle>();
                shown.resting_limbs = limbs.of(bones);
                for &limb in &shown.resting_limbs {
                    commands.entity(limb).try_remove::<AnimatedBy>();
                }
            }
            continue;
        }
        let stands = standing.filter(|_| going.speed < STANDS).map(|it| (it.0, 1.0));
        let kept = keeps.map(|it| (it.clip, if it.at.is_some() { 0.0 } else { 1.0 }));
        let Some((name, pace)) = kept.or(stands).or_else(|| model.movement(going.speed)) else {
            continue;
        };
        let Some(ready) = models.ready.get(model) else { continue };
        let Some(&movement) = ready.movements.get(name) else { continue };
        // Whoever just came has their graph already. One made in this same frame, when the level changes,
        // would not move them before the next.
        if shown.rests {
            player.resume_all();
            shown.rests = false;
            commands.entity(bones).try_insert(AnimationGraphHandle(ready.graph.clone()));
            for limb in shown.resting_limbs.drain(..) {
                commands.entity(limb).try_insert(AnimatedBy(bones));
            }
        }
        if shown.plays != Some(name) {
            let first = shown.plays.is_none();
            let drinks = name == DRINK || shown.plays == Some(DRINK);
            shown.plays = Some(name);
            let melts = match (first, drinks) {
                (true, _) => Duration::ZERO,
                (_, true) => HEAD_GOES_DOWN,
                _ => MELTS,
            };
            let active = transitions.play(&mut player, movement, melts);
            active.set_repeat(if ONCE.contains(&name) {
                RepeatAnimation::Never
            } else {
                RepeatAnimation::Forever
            });
            if first && name != WALLOW {
                let number = variant.map_or(0, |variant| variant.number);
                active.seek_to(f32::from(number) * OUT_OF_STEP % 1.0);
            }
        }
        if let Some(active) = player.animation_mut(movement) {
            active.set_speed(pace);
            if let Some(at) = keeps.and_then(|it| it.at) {
                active.seek_to(at);
            }
        }
    }
}

/// Turns the wheels as far as the cart went. The cart looks towards `-x` in its file.
pub(super) fn turn_wheels(
    bodies: Query<&Going>,
    shown: Query<(&ChildOf, &Shown)>,
    mut wheels: Query<&mut Transform, Without<Shown>>,
) {
    for (body, shown) in shown.iter().filter(|(_, shown)| !shown.wheels.is_empty()) {
        let Ok(going) = bodies.get(body.parent()) else { continue };
        for &wheel in &shown.wheels {
            if let Ok(mut wheel) = wheels.get_mut(wheel) {
                wheel.rotation = Quat::from_rotation_z(going.way / WHEEL_RADIUS);
            }
        }
    }
}

/// The football and the tyre roll on the ground, as far as the one behind them goes.
pub(super) fn roll(
    bodies: Query<&Going>,
    mut rolling: Query<(&Model, &Rolls, &ChildOf, &mut Transform), Without<Going>>,
) {
    for (model, rolls, body, mut place) in &mut rolling {
        let Ok(going) = bodies.get(body.parent()) else { continue };
        let turn = model.ahead() * Quat::from_rotation_z(going.way / rolls.radius);
        let lowest = turn * Vec3::NEG_Y * rolls.radius;
        place.set_if_neq(Transform::from_translation(rolls.middle + lowest).with_rotation(turn));
    }
}
