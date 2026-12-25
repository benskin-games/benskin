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
        commands.entity(rider).insert(Stands { bones: [thigh, shin, foot, toes], foot: 0.0 });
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
        if stands.foot <= 0.0 || !visible.get() {
            continue;
        }
        // From the bike down to what holds the leg.
        let [thigh, ..] = stands.bones;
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
