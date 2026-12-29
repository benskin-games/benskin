//! The left foot of whoever rides a bike goes to the ground when the bike stands still, and back to its
//! peg when it leaves. The right foot stays on the brake.
//!
//! No clip shows this. The leg is bent after the clip, so the foot finds the ground on any slope.

mod leg;

use bevy::{app::AnimationSystems, prelude::*, transform::TransformSystems};

use self::leg::{Leg, Step};
use crate::{
    bike,
    bike_motion::{Moving, foot_later, move_the_people},
    driver_view::{Astride, ride},
    ground::Shape,
    knock::Knocked,
    walking::{Going, Keeps, STEER, Shown},
};

/// The bones from the hip to the front of the foot.
const BONES: [&str; 4] = ["LeftUpLeg", "LeftLeg", "LeftFoot", "LeftToeBase"];
/// The ground beside a bike is never farther from that below it, in metres. Beyond, the foot would
/// leave its leg.
const UNEVEN: f32 = 0.12;

/// The left leg of someone on a bike, and how far its foot is on its way: from 0, on its peg, to 1, on
/// the ground.
#[derive(Component, Debug, Clone, Copy)]
pub(crate) struct Stands {
    bones: [Entity; 4],
    /// Where the thigh starts in the file. No clip puts it back there after a step: see `walking/still.rs`.
    hip: Vec3,
    foot: f32,
}

/// Puts the feet of the riders down. It needs `DriverViewPlugin` or `RiderModelsPlugin`.
pub struct FootDownViewPlugin;

impl Plugin for FootDownViewPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, find_the_legs.after(ride)).add_systems(
            PostUpdate,
            put_down
                .after(AnimationSystems)
                .after(move_the_people)
                .before(TransformSystems::Propagate),
        );
    }
}

type OnABike = Or<(Added<Astride>, (Added<Shown>, With<Keeps>))>;

fn find_the_legs(
    mut commands: Commands,
    riders: Query<(Entity, Option<&Keeps>), OnABike>,
    children: Query<&Children>,
    names: Query<&Name>,
    places: Query<&Transform>,
) {
    for (rider, keeps) in &riders {
        // Clients keep still on a bike too, but only its rider holds the handlebar.
        if keeps.is_some_and(|it| it.clip != STEER) {
            continue;
        }
        let found = BONES.map(|bone| {
            children.iter_descendants(rider).find(|&part| {
                let name = names.get(part).ok().and_then(|it| it.strip_prefix("mixamorig:"));
                name == Some(bone)
            })
        });
        let [Some(thigh), Some(shin), Some(foot), Some(toes)] = found else {
            error!("a rider has no left leg: the foot stays on its peg");
            continue;
        };
        let Ok(hip) = places.get(thigh).map(|it| it.translation) else { continue };
        commands.entity(rider).insert(Stands { bones: [thigh, shin, foot, toes], hip, foot: 0.0 });
    }
}

type Ridden = (
    &'static GlobalTransform,
    Option<&'static Moving>,
    Option<&'static Going>,
    Option<&'static Knocked>,
);

pub(crate) fn put_down(
    time: Res<Time>,
    steps: Res<Time<Fixed>>,
    shape: Option<Res<Shape>>,
    bikes: Query<Ridden>,
    mut riders: Query<(Entity, &ChildOf, &InheritedVisibility, &mut Stands)>,
    parents: Query<&ChildOf>,
    mut bones: Query<&mut Transform>,
) {
    for (rider, bike, visible, mut stands) in &mut riders {
        let Ok((bike, moving, going, knocked)) = bikes.get(bike.parent()) else { continue };
        stands.foot = if let Some(moving) = moving {
            moving.shown(steps.overstep_fraction()).foot
        } else {
            let rides = !knocked.is_some_and(Knocked::lies);
            let speed = going.map_or(0.0, |it| it.speed);
            foot_later(stands.foot, speed, rides, time.delta_secs())
        };
        let [thigh, ..] = stands.bones;
        // The step before may have brought the hip down. Without this, the leg grows with each step.
        if let Ok(mut thigh) = bones.get_mut(thigh)
            && thigh.translation != stands.hip
        {
            thigh.translation = stands.hip;
        }
        if stands.foot <= 0.0 || !visible.get() {
            continue;
        }
        // From the bike down to what holds the leg.
        let hips = parents
            .iter_ancestors(thigh)
            .take_while(|&part| part != rider)
            .chain([rider])
            .filter_map(|part| bones.get(part).ok())
            .fold(Transform::IDENTITY, |below, part| *part * below);
        let Ok(places) = bones.get_many(stands.bones) else { continue };
        let leg = Leg::new(hips, places.map(|it| *it));
        let ground = |beside: Vec3| {
            let flat = -bike::SIZE.y / 2.0;
            let Some(shape) = &shape else { return flat };
            let at = bike.transform_point(beside.with_y(flat));
            let found = shape.0.height(at.x, at.z) - at.y;
            flat + found.clamp(-UNEVEN, UNEVEN)
        };
        let turned = leg.stepped(&Step { share: stands.foot, ground: &ground });
        for (bone, turned) in stands.bones.into_iter().zip(turned) {
            if let Ok(mut bone) = bones.get_mut(bone) {
                *bone = turned;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use bevy::ecs::system::RunSystemOnce;

    use super::*;

    /// A rider whose left leg hangs from the model itself, as `leg.rs` has it, on a bike that stands. No
    /// clip moves a bone, as in the game.
    fn rider(world: &mut World) -> (Entity, Entity) {
        world.init_resource::<Time>();
        world.init_resource::<Time<Fixed>>();
        let bike = world.spawn((GlobalTransform::IDENTITY, Going::default())).id();
        let rider = world.spawn((ChildOf(bike), InheritedVisibility::VISIBLE)).id();
        world.entity_mut(rider).insert(Transform::from_xyz(0.0, -0.5, 0.0));
        let mut holder = rider;
        let places = [
            Vec3::new(-0.094, 0.872, -0.444),
            Vec3::new(-0.190, -0.137, -0.291),
            Vec3::new(0.073, -0.302, 0.203),
            Vec3::new(-0.053, -0.101, -0.059),
        ];
        let bones = places.map(|place| {
            holder = world.spawn((ChildOf(holder), Transform::from_translation(place))).id();
            holder
        });
        world.entity_mut(rider).insert(Stands { bones, hip: places[0], foot: 1.0 });
        (bike, bones[0])
    }

    #[test]
    fn the_leg_never_grows_however_long_the_bike_stands() {
        let mut world = World::new();
        let (bike, thigh) = rider(&mut world);
        let starts = world.get::<Transform>(thigh).unwrap().translation;
        let mut furthest = 0.0_f32;
        for _ in 0..200 {
            world.run_system_once(put_down).unwrap();
            let hip = world.get::<Transform>(thigh).unwrap().translation;
            furthest = furthest.max(hip.distance(starts));
        }
        assert!(furthest > 0.0, "the hip never came down, so this shows nothing");
        assert!(furthest < 0.051, "the hip is {furthest} m away from its place");

        world.get_mut::<Going>(bike).unwrap().speed = 10.0;
        world.resource_mut::<Time>().advance_by(std::time::Duration::from_secs(5));
        world.run_system_once(put_down).unwrap();
        assert_eq!(world.get::<Transform>(thigh).unwrap().translation, starts);
    }
}
