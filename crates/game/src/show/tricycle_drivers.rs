//! Who sits on the tricycles that drive. The other vehicles hide their driver behind their windows.
//!
//! The front of a tricycle for goods is that of a motorbike, so its driver holds the pose of the other
//! riders. No file has a clip for the bench of a kéké: this bends the legs and the arms after the clip.

use benskin_sim::{map::VehicleKind, quality::Level};
use bevy::{app::AnimationSystems, prelude::*, transform::TransformSystems};

use crate::{
    bones::{towards, turn},
    cars::Car,
    client::Passenger,
    quality::QualityChoice,
    rider_models::{NEAR, RiderKind, STRAIGHT},
    walking::{DrawnNear, Going, Keeps, Model, RIDE, STEER, Shown},
};

/// The middle of the motorbike in front of a tricycle for goods, ahead of the middle of the tricycle, in
/// metres.
const BIKE_AHEAD: f32 = 0.632;
/// Share of its length that an arm or a leg never passes, so no knee and no elbow snaps.
const LONGEST: f32 = 0.995;

/// Someone who sits as on a chair, seen from the middle of the vehicle, which looks towards `z`. Lengths
/// are in metres.
#[derive(Component, Debug, Clone, Copy)]
struct Seat {
    /// The middle of their hips.
    hips: Vec3,
    /// Their left ankle and their left hand, from their hips. The right ones are the mirror picture.
    foot: Vec3,
    hand: Vec3,
}

/// The driver of a kéké holds its bar.
const AT_THE_BAR: Seat = Seat {
    hips: Vec3::new(0.0, 0.79, 0.2),
    foot: Vec3::new(0.15, -0.36, 0.26),
    hand: Vec3::new(0.24, 0.2, 0.35),
};
/// Those on its bench keep their hands on their knees.
const ON_THE_BENCH: Seat = Seat {
    hips: Vec3::new(0.26, 0.75, -0.86),
    foot: Vec3::new(0.1, -0.3, 0.42),
    hand: Vec3::new(0.12, 0.11, 0.34),
};
/// Who sits on the bench, on the left and on the right. On the levels below Strong, it is empty.
const PASSENGERS: [(Passenger, f32); 2] =
    [(Passenger::Businesswoman, 1.0), (Passenger::LateStudent, -1.0)];

impl Seat {
    /// The same seat on this side of the bench.
    fn on(self, side: f32) -> Self {
        Self { hips: self.hips * Vec3::new(side, 1.0, 1.0), ..self }
    }
}

/// The bones of someone on such a seat: the hips, then the limbs of the left and of the right side.
#[derive(Component, Debug)]
struct Bones {
    hips: Entity,
    legs: [[Entity; 3]; 2],
    arms: [[Entity; 3]; 2],
}

/// Shows who drives a tricycle. It needs `CarsPlugin` and `WalkingPlugin`.
pub struct TricycleDriversPlugin;

impl Plugin for TricycleDriversPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, (get_on, find_the_bones)).add_systems(
            PostUpdate,
            sit.after(AnimationSystems).before(TransformSystems::Propagate),
        );
    }
}

fn get_on(
    mut commands: Commands,
    mut number: Local<u32>,
    tier: Option<Res<QualityChoice>>,
    cars: Query<(Entity, &Car), Added<Car>>,
) {
    // Three people in one kéké have as many triangles as four cars.
    let has_room = tier.is_none_or(|choice| choice.level() >= Level::Strong);
    for (entity, car) in &cars {
        let who = Model::Rider(RiderKind::of(*number));
        let steers = Keeps { clip: STEER, at: Some(STRAIGHT) };
        let mut body = commands.entity(entity);
        match car.kind() {
            VehicleKind::Tricycle | VehicleKind::SandTricycle | VehicleKind::GoodsTricycle => {
                let place = Transform::from_xyz(0.0, 0.0, BIKE_AHEAD);
                body.with_child((who, steers, place, Visibility::Hidden));
            }
            VehicleKind::Keke => {
                body.with_child((
                    who,
                    steers,
                    AT_THE_BAR,
                    Transform::default(),
                    Visibility::Hidden,
                ));
                for (who, side) in PASSENGERS.into_iter().filter(|_| has_room) {
                    let rides = Keeps { clip: RIDE, at: Some(0.0) };
                    let (who, seat) = (Model::Passenger(who), ON_THE_BENCH.on(side));
                    body.with_child((who, rides, seat, Transform::default(), Visibility::Hidden));
                }
            }
            _ => continue,
        }
        body.insert((Going::default(), DrawnNear(NEAR)));
        *number += 1;
    }
}

type JustSatDown = (With<Seat>, Added<Shown>);

fn find_the_bones(
    mut commands: Commands,
    shown: Query<(Entity, &Model), JustSatDown>,
    children: Query<&Children>,
    names: Query<&Name>,
) {
    for (model, who) in &shown {
        let find = |bone: &str| {
            children.iter_descendants(model).find(|&part| {
                let name = names.get(part).ok().and_then(|it| it.strip_prefix("mixamorig:"));
                name == Some(bone)
            })
        };
        let limb = |side: &str, parts: [&str; 3]| -> Option<[Entity; 3]> {
            let [upper, lower, end] = parts.map(|part| find(&format!("{side}{part}")));
            Some([upper?, lower?, end?])
        };
        let both = |parts| Some([limb("Left", parts)?, limb("Right", parts)?]);
        let found = || {
            let legs = both(["UpLeg", "Leg", "Foot"])?;
            let arms = both(["Arm", "ForeArm", "Hand"])?;
            Some(Bones { hips: find("Hips")?, legs, arms })
        };
        match found() {
            Some(bones) => _ = commands.entity(model).insert(bones),
            None => error!("a bone of {who:?} is missing: they sit in a kéké as on a bike"),
        }
    }
}

/// Runs after the clips have moved the bones.
fn sit(
    people: Query<(Entity, &InheritedVisibility, &Shown, &Seat, &Bones)>,
    parents: Query<&ChildOf>,
    mut places: Query<&mut Transform>,
) {
    for (model, visible, shown, seat, bones) in &people {
        if !visible.get() || shown.rests {
            continue;
        }
        // Seen from the model, which looks the same way as its vehicle.
        let hips = seen((model, bones.hips), &parents, &places);
        if let Ok(mut place) = places.get_mut(model) {
            place.translation = seat.hips - hips;
        }
        for (mirror, (leg, arm)) in [1.0, -1.0].into_iter().zip(bones.legs.iter().zip(&bones.arms))
        {
            let aside = Vec3::new(mirror, 1.0, 1.0);
            let limbs = [
                (leg, seat.foot, Vec3::new(0.15, 1.0, 0.6)),
                (arm, seat.hand, Vec3::new(0.7, -1.0, -0.4)),
            ];
            for (limb, end, points) in limbs {
                let start = seen((model, limb[0]), &parents, &places);
                let length =
                    |it: usize| places.get(limb[it]).map_or(0.0, |it| it.translation.length());
                let ways = ways([length(1), length(2)], hips + end * aside - start, points * aside);
                for (&bone, way) in limb.iter().zip(ways) {
                    turn((model, bone), &parents, &mut places, |now| towards(now, way, 1.0));
                }
            }
            // The clip leaves the toes on the pedal of a bike.
            let ahead = Vec3::new(0.12, -0.5, 0.85).normalize() * aside;
            turn((model, leg[2]), &parents, &mut places, |now| towards(now, ahead, 1.0));
        }
    }
}

/// Where a bone starts, seen from its model.
fn seen(
    (model, bone): (Entity, Entity),
    parents: &Query<&ChildOf>,
    places: &Query<&mut Transform>,
) -> Vec3 {
    std::iter::once(bone)
        .chain(parents.iter_ancestors(bone))
        .take_while(|&part| part != model)
        .filter_map(|part| places.get(part).ok())
        .fold(Vec3::ZERO, |at, part| part.transform_point(at))
}

/// Which way the two bones of a limb lie, so that it ends at `reach` from its start, or as near as it
/// can. Its joint points to `points`.
fn ways([upper, lower]: [f32; 2], reach: Vec3, points: Vec3) -> [Vec3; 2] {
    let reach = reach.clamp_length_max((upper + lower) * LONGEST);
    let far = reach.length();
    let along = (far * far + upper * upper - lower * lower) / (2.0 * far);
    let out = (upper * upper - along * along).max(0.0).sqrt();
    let aside = points.reject_from(reach).normalize_or_zero();
    let joint = reach / far * along + aside * out;
    [joint, reach - joint].map(|way| way.normalize_or(Vec3::Z))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_limb_ends_where_it_should_and_its_joint_points_the_right_way() {
        let (lengths, reach) = ([0.42, 0.4], Vec3::new(0.05, -0.3, 0.4));
        let [upper, lower] = ways(lengths, reach, Vec3::Y);
        let knee = upper * lengths[0];
        assert!((knee + lower * lengths[1]).distance(reach) < 1e-3);
        assert!(knee.y > reach.y / 2.0, "{knee}");
    }

    #[test]
    fn a_limb_that_is_too_short_points_to_its_end() {
        let ways = ways([0.3, 0.3], Vec3::Z * 2.0, Vec3::NEG_Y);
        assert!(ways.iter().all(|way| way.z > 0.99), "{ways:?}");
    }
}
