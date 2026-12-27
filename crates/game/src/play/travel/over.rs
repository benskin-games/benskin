//! The player rides over a gate, and sees nothing of it. Both maps show the same things around their
//! gate, so the next one takes over while the bike rolls: all that stays keeps its place in the
//! country, its speed and its look, and only the metres that it is measured in change.

use std::{
    f32::consts::{PI, TAU},
    sync::{Mutex, PoisonError},
};

use avian3d::prelude::{AngularVelocity, LinearVelocity, Position, Rotation};
use benskin_sim::{country::Laid, region::Region};
use bevy::{ecs::schedule::ScheduleLabel, platform::collections::HashSet, prelude::*};
use bevy_transform_interpolation::{RotationEasingState, TranslationEasingState};

/// How far behind a gate the next map takes over, in metres. A rider who turns around has as far to
/// go until the last one does.
pub(super) const BEHIND: f32 = 15.0;
/// This far behind it, the picture goes dark if the next map is still not ready.
pub(super) const AT_LAST: f32 = 380.0;

/// Runs when the next map took over, before all that belonged to the last one goes. The things of the
/// last map already lie on the metres of the next one: who goes on with one says [`Over::keep`].
#[derive(ScheduleLabel, Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) struct RidesOver;

/// How the last map lies on this one. Whoever remembers a place moves it when this changes.
#[derive(Resource)]
pub(crate) struct Over {
    laid: Laid,
    /// How much higher the zero of the last map lies than that of this one, in metres.
    rise: f32,
    kept: Mutex<HashSet<Entity>>,
}

impl Over {
    /// On the metres of the map `to`, for someone who comes from the map `from`.
    pub(super) fn between(from: Region, to: Region) -> Self {
        let rise = from.zero() - to.zero();
        Self { laid: from.laid().seen_from(to.laid()), rise, kept: Mutex::default() }
    }

    /// The same place on this map.
    pub(crate) fn place(&self, at: Vec3) -> Vec3 {
        let (x, z) = self.laid.out((at.x, at.z));
        Vec3::new(x, at.y + self.rise, z)
    }

    /// The same place on this map, `x` before `z`.
    pub(crate) fn flat(&self, at: Vec2) -> Vec2 {
        self.laid.out(at.into()).into()
    }

    /// How the last map lies on this one.
    pub(crate) fn laid(&self) -> Laid {
        self.laid
    }

    /// How much everything turns.
    pub(crate) fn turn(&self) -> Quat {
        Quat::from_rotation_y(-self.laid.turn)
    }

    /// The same place, for something with a size and a direction.
    pub(crate) fn moved(&self, it: &Transform) -> Transform {
        Transform {
            translation: self.place(it.translation),
            rotation: (self.turn() * it.rotation).normalize(),
            ..*it
        }
    }

    /// This entity of the last map belongs to the new one.
    pub(crate) fn keep(&self, entity: Entity) {
        self.kept.lock().unwrap_or_else(PoisonError::into_inner).insert(entity);
    }

    /// Whether somebody goes on with this entity.
    pub(super) fn keeps(&self, entity: Entity) -> bool {
        self.kept.lock().unwrap_or_else(PoisonError::into_inner).contains(&entity)
    }
}

/// The sun, the wind and the clouds go back to their usual place over a map by this much each second,
/// in radians: a quarter turn takes four minutes, and nobody sees it.
const SKY_TURNS: f32 = 0.0065;

/// How far the sky is turned over the map, in radians. Over each map, the sun shines where it suits the
/// main street. But it does not jump when the map changes: it keeps its place, and then moves on slowly.
#[derive(Resource, Debug, Clone, Copy, Default, PartialEq)]
pub(crate) struct SkyTurn(f32);

impl SkyTurn {
    /// From the directions of the sky to those of the map.
    pub(crate) fn turn(self) -> Quat {
        Quat::from_rotation_y(self.0)
    }

    /// The same for the other way, as a cosine and a sine.
    pub(crate) fn back(self) -> Vec2 {
        Vec2::from_angle(self.0)
    }
}

/// Turns the sky with the map, and little by little back.
pub(super) fn turn_the_sky(time: Res<Time>, mut sky: ResMut<SkyTurn>) {
    if sky.0 != 0.0 {
        let step = SKY_TURNS * time.delta_secs();
        sky.0 -= sky.0.clamp(-step, step);
    }
}

type Placed = (
    &'static mut Transform,
    Option<&'static mut Position>,
    Option<&'static mut Rotation>,
    Option<&'static mut LinearVelocity>,
    Option<&'static mut AngularVelocity>,
    Option<Eased>,
);

/// Where something was one step ago and where it is now: a frame between the two shows it between them.
type Eased = (&'static mut TranslationEasingState, &'static mut RotationEasingState);

/// Everything with a place in the world gets the same place on the next map. What lies at the zero of
/// the map has no place of its own: its mesh is on the metres of the map, and is made again.
pub(super) fn move_all(world: &mut World) {
    world.resource_scope(|world, over: Mut<Over>| {
        let turn = over.turn();
        if let Some(mut sky) = world.get_resource_mut::<SkyTurn>() {
            sky.0 = (sky.0 - over.laid.turn + PI).rem_euclid(TAU) - PI;
        }
        let mut all = world.query_filtered::<Placed, Without<ChildOf>>();
        for (mut place, position, rotation, velocity, spin, eased) in all.iter_mut(world) {
            if *place == Transform::IDENTITY {
                continue;
            }
            let moved = over.moved(&place);
            if let Some((mut at, mut looks)) = eased {
                // Nobody put it somewhere else: it goes on between the same two steps.
                *place.bypass_change_detection() = moved;
                (at.start, at.end) =
                    (at.start.map(|at| over.place(at)), at.end.map(|at| over.place(at)));
                let turned = |it: Option<Quat>| it.map(|it| (turn * it).normalize());
                (looks.start, looks.end) = (turned(looks.start), turned(looks.end));
            } else {
                *place = moved;
            }
            if let Some(mut position) = position {
                position.0 = over.place(position.0);
            }
            if let Some(mut rotation) = rotation {
                rotation.0 = (turn * rotation.0).normalize();
            }
            if let Some(mut velocity) = velocity {
                velocity.0 = turn * velocity.0;
            }
            if let Some(mut spin) = spin {
                spin.0 = turn * spin.0;
            }
        }
    });
}
