//! The people of a police check, as models: the officer, and the accomplice of a thief in uniform.
//! Also the service car of an honest officer.
//! The things around them are in `police_view`.
//!
//! The officer holds a hand up as soon as they watch the player. The accomplice covers his face once
//! the player stopped for the thief.

use std::f32::consts::PI;

use benskin_sim::{
    checkpoint::{Officer, Response, WATCHED},
    noise::Hearer,
};
use bevy::prelude::*;

use crate::{
    ground::Shape,
    noise::Hears,
    police::{BESIDE, CAR, Check},
    standing,
    view::{CHARCOAL, CREAM, SKIN, UNIFORM, painted},
    walking::{DrawnNear, Going, Model, SIT_ORDER, STOP_ORDER, StandIn, Standing, Variant},
};

/// How far before the line the officer is, in metres.
pub(crate) const BEFORE: f32 = 1.0;
/// Where the accomplice stands, on the road side of his bike: from the middle of the road, and
/// before the line, in metres.
const ACCOMPLICE: (f32, f32) = (BESIDE - 0.9, -3.0);
/// On the lowest tier they are models from this far, in metres: a little before the hand goes up,
/// for the camera is behind the bike.
const DRAWN: f32 = WATCHED + 10.0;

/// Shows the people of each check.
pub struct OfficersPlugin;

impl Plugin for OfficersPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, (arrive, signal, cover_the_face).chain());
    }
}

/// The model of the officer of this check.
#[derive(Component)]
struct OnDuty(Entity);

/// The model of the man who waits for the thief of this check.
#[derive(Component)]
struct WaitsAt(Entity);

/// Every check gets the next force, whoever is really in the uniform: the force says nothing about
/// them.
fn arrive(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    shape: Res<Shape>,
    checks: Query<(Entity, &Check, &Transform), Added<Check>>,
    mut force: Local<u8>,
) {
    for (entity, check, line) in &checks {
        // The files look towards `z`, as the officers do. Their feet are on the ground.
        let body = |x: f32, z: f32| {
            let x = x * check.side();
            let there = line.transform_point(Vec3::new(x, 0.0, z));
            let height = shape.0.height(there.x, there.z) - line.translation.y;
            (
                Transform::from_xyz(x, height, z),
                Visibility::default(),
                Going::default(),
                DrawnNear(DRAWN),
            )
        };
        let hears = |number| Hears::new(Hearer::Person, entity.to_bits() + number);
        let paint = MeshMaterial3d(materials.add(Color::WHITE));
        let mut plain =
            |up: f32, color| (StandIn, Mesh3d(meshes.add(someone(up, color))), paint.clone());
        let who = check.officer();
        let up = if who == Officer::Corrupt { -0.4 } else { 0.0 };
        let officer = (Model::Officer(who), Variant { coat: *force, number: 0 }, OnDuty(entity));
        *force = force.wrapping_add(1);
        commands
            .spawn((Name::new("Officer"), hears(0), ChildOf(entity), body(BESIDE, BEFORE)))
            .with_child(plain(up, UNIFORM))
            .with_child(officer);
        if who == Officer::Honest {
            // Its front looks at the player, who sees it from far: it is one mesh there.
            let car = (CAR.0 * check.side(), CAR.1);
            let ahead =
                Transform::from_rotation(Quat::from_rotation_y(PI) * Model::PoliceCar.ahead());
            commands
                .spawn((Name::new("Police car"), ChildOf(entity), body(CAR.0, CAR.1)))
                .insert((DrawnNear(f32::MAX), standing::service_car(line, car, &shape)))
                .with_child((StandIn, Mesh3d(meshes.add(plain_car())), paint))
                .with_child((Model::PoliceCar, Variant { coat: 1, number: 0 }, ahead));
        } else if who == Officer::Impostor {
            let accomplice = (Model::Accomplice, Variant::default(), WaitsAt(entity));
            commands
                .spawn((
                    Name::new("Accomplice"),
                    hears(1),
                    ChildOf(entity),
                    body(ACCOMPLICE.0, ACCOMPLICE.1),
                ))
                .with_child(plain(0.0, CREAM))
                .with_child(accomplice);
        }
    }
}

/// The officer holds a hand up while they wait for an answer.
fn signal(
    mut commands: Commands,
    checks: Query<&Check>,
    officers: Query<(Entity, &OnDuty, Has<Standing>)>,
) {
    for (officer, duty, signals) in &officers {
        let Ok(check) = checks.get(duty.0) else { continue };
        if check.waits_for_an_answer() == signals {
            continue;
        }
        if signals {
            commands.entity(officer).remove::<Standing>();
        } else {
            let sits = check.officer() == Officer::Corrupt;
            commands.entity(officer).insert(Standing(if sits { SIT_ORDER } else { STOP_ORDER }));
        }
    }
}

/// Whoever stopped for the thief sees who his friend is.
fn cover_the_face(checks: Query<&Check>, mut accomplices: Query<(&WaitsAt, &mut Model)>) {
    for (waits, mut model) in &mut accomplices {
        let answer = checks.get(waits.0).ok().and_then(Check::answer);
        if matches!(answer, Some(Response::Stop | Response::Negotiate)) {
            model.set_if_neq(Model::Bandit);
        }
    }
}

/// The service car in boxes, on the ground.
fn plain_car() -> Mesh {
    let part = |size: Vec3, color, y: f32| {
        painted(Cuboid::from_size(size).into(), color).translated_by(Vec3::Y * y)
    };
    let mut mesh = part(Vec3::new(1.85, 1.0, 4.4), CREAM, 0.7);
    for other in
        [part(Vec3::new(1.87, 0.3, 4.42), UNIFORM, 0.7), part(Vec3::new(1.7, 0.5, 2.2), CREAM, 1.4)]
    {
        // All parts have the same attributes, so merging them cannot fail.
        let _ = mesh.merge(&other);
    }
    mesh
}

/// Someone in boxes, with their feet at 0. A lower `up` makes them sit.
pub(crate) fn someone(up: f32, color: Color) -> Mesh {
    let part = |size: Vec3, color, y: f32| {
        painted(Cuboid::from_size(size).into(), color).translated_by(Vec3::Y * (y + up))
    };
    let mut mesh = part(Vec3::new(0.5, 1.4, 0.35), color, 0.7);
    for other in
        [part(Vec3::splat(0.3), SKIN, 1.55), part(Vec3::new(0.38, 0.12, 0.45), CHARCOAL, 1.75)]
    {
        // All parts have the same attributes, so merging them cannot fail.
        let _ = mesh.merge(&other);
    }
    mesh
}
