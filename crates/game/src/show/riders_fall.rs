//! What falls with another rider in a hard crash: the bike lies down on its side, and a goat jumps off
//! the lap. [`thrown`](crate::thrown) shows the people, and [`knock`](crate::knock) moves the bike.

use benskin_sim::shock::Moment;
use bevy::prelude::*;

use crate::{
    bike,
    bike_motion::{Swinging, falls_over},
    knock::Knocked,
    rider_models::{BIKE_TURNS, Ridden},
    riders::OtherRider,
    walking::{Keeps, Model, StandIn},
};

/// The longest step of a fall, in seconds: a slow device skips no part of it.
const LONGEST: f32 = 1.0 / 30.0;
/// How far beside the bike a goat waits, in metres.
const BESIDE: f32 = 1.1;

/// How far the bike of another rider fell over.
#[derive(Component, Debug, Clone, Copy, Default)]
pub(crate) struct Leans(Swinging);

/// A goat that jumped off, and how the rider held it.
#[derive(Component, Debug, Clone, Copy)]
struct Lap(Transform, Keeps);

/// Lets the bikes of the other riders fall over.
pub struct RidersFallPlugin;

impl Plugin for RidersFallPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, (tip, lay_down, let_the_goat_go).chain());
    }
}

type Tips = (Entity, Option<&'static Knocked>, Option<&'static mut Leans>);

fn tip(mut commands: Commands, time: Res<Time>, mut bikes: Query<Tips, With<OtherRider>>) {
    let seconds = time.delta_secs().min(LONGEST);
    for (bike, knocked, leans) in &mut bikes {
        let side = knocked.filter(|it| it.lies()).map_or(0.0, |it| it.side);
        match leans {
            Some(mut leans) => {
                leans.0 = falls_over(leans.0, side, seconds);
                if knocked.is_none() && leans.0 == Swinging::default() {
                    commands.entity(bike).remove::<Leans>();
                }
            }
            None if side != 0.0 => {
                commands.entity(bike).insert(Leans::default());
            }
            None => {}
        }
    }
}

/// A box that stands in for a rider turns around the line between its wheels.
fn boxes_at(lean: f32) -> Transform {
    let turned = Quat::from_rotation_z(lean);
    let wheels = Vec3::NEG_Y * bike::SIZE.y / 2.0;
    Transform::from_translation(wheels - turned * wheels).with_rotation(turned)
}

/// The model of the rider holds the bike, and looks the other way.
fn bike_at(lean: f32) -> Quat {
    Quat::from_rotation_z(-lean) * Quat::from_rotation_y(BIKE_TURNS)
}

type Boxes = (With<StandIn>, Without<Ridden>);

fn lay_down(
    bikes: Query<&Leans>,
    parents: Query<&ChildOf>,
    mut ridden: Query<(Entity, &mut Transform), With<Ridden>>,
    mut boxes: Query<(&ChildOf, &mut Transform), Boxes>,
) {
    if bikes.is_empty() {
        return;
    }
    for (bike, mut place) in &mut ridden {
        if let Some(leans) = parents.iter_ancestors(bike).find_map(|it| bikes.get(it).ok()) {
            place.rotation = bike_at(leans.0.at);
        }
    }
    for (bike, mut place) in &mut boxes {
        if let Ok(leans) = bikes.get(bike.parent()) {
            *place = boxes_at(leans.0.at);
        }
    }
}

type Held = (Entity, &'static ChildOf, &'static Model, &'static mut Transform);

fn let_the_goat_go(
    mut commands: Commands,
    bikes: Query<Option<&Knocked>, With<OtherRider>>,
    mut goats: Query<(Held, Option<&Keeps>, Option<&Lap>)>,
) {
    for ((goat, bike, model, mut place), keeps, lap) in &mut goats {
        if *model != Model::Goat {
            continue;
        }
        let Ok(knocked) = bikes.get(bike.parent()) else { continue };
        let is_off = knocked.is_some_and(|it| it.shock.falls() && it.moment() != Moment::Gives);
        match (lap, keeps) {
            (None, Some(keeps)) if is_off => {
                // The bike falls on the other side.
                let side = knocked.map_or(1.0, |it| it.side);
                commands.entity(goat).insert(Lap(*place, *keeps)).remove::<Keeps>();
                *place = Transform::from_xyz(side * BESIDE, -bike::SIZE.y / 2.0, 0.0)
                    .with_rotation(model.ahead());
            }
            (Some(&Lap(was, keeps)), _) if !is_off => {
                commands.entity(goat).insert(keeps).remove::<Lap>();
                *place = was;
            }
            _ => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_bike_that_falls_to_the_left_lies_on_the_left_and_keeps_its_wheels_on_the_ground() {
        let boxes = boxes_at(1.2);
        assert!(boxes.transform_point(Vec3::Y).x < -0.5);
        let wheels = Vec3::NEG_Y * bike::SIZE.y / 2.0;
        assert!(boxes.transform_point(wheels).distance(wheels) < 1e-5);
    }

    #[test]
    fn the_model_of_a_bike_falls_to_the_same_side_as_its_box() {
        let ahead = Model::Driver.ahead();
        let top = ahead * bike_at(1.2) * Vec3::Y;
        assert!(top.distance(boxes_at(1.2).rotation * Vec3::Y) < 1e-5, "{top}");
    }
}
