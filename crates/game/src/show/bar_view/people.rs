//! Who is in the bar: the landlady, the driver at her counter and a few guests. All of them are grown
//! up.

use std::f32::consts::{FRAC_PI_2, PI};

use benskin_sim::drink::{Drink, Refusal, Sip};
use bevy::prelude::*;

use super::{
    grip,
    room::{COUNTER, TABLES, TO_THE_CHAIR},
    shapes::Shapes,
};
use crate::{
    bar::{AtTheBar, BarNews, LIFTS_FOR},
    rider_models::RiderKind,
    street_people::Worker,
    tumble::{Places, holder_of, place_of},
    walking::{ANGER, Going, Keeps, Model, STEER, Standing, Variant},
};

/// Where the driver stands, in metres from the middle of the room.
pub(super) const DRIVER: Vec3 = Vec3::new(-0.2, 0.0, 0.16);
const LANDLADY: Vec3 = Vec3::new(-0.95, 0.0, -1.3);
/// A model that sits on a bike sits on a chair when it is this much lower, in metres.
const ON_A_CHAIR: f32 = -0.36;
/// How long she shakes her arms at whoever is too drunk, in seconds.
const REFUSES_FOR: f32 = 2.6;

/// The landlady, and how long she still refuses, in seconds.
#[derive(Component, Default)]
pub(super) struct Landlady(f32);

/// The model of the driver at the counter.
#[derive(Component)]
pub(super) struct Drinks;

/// The glass in his hand.
#[derive(Component)]
pub(super) struct InHisHand(Drink);

/// Puts everyone into the room.
pub(super) fn come(room: &mut ChildSpawnerCommands) {
    let mut person = |place: Transform, model: Model, number: u8| {
        let body = (Name::new("In the bar"), place, Visibility::default(), Going::default());
        let look = (model, Variant { number, ..default() });
        room.spawn(body).with_child((look, Transform::from_rotation(model.ahead()))).id()
    };
    let turned = |at: Vec3, turn: f32| {
        Transform::from_translation(at).with_rotation(Quat::from_rotation_y(turn))
    };
    person(turned(Vec3::new(-2.25, 0.0, 0.2), 0.3), Model::Worker(Worker::Mechanic), 2);
    let sits = |table: usize, side: f32| {
        let at = TABLES[table] + Vec3::new(side * TO_THE_CHAIR, ON_A_CHAIR, 0.0);
        turned(at, side * FRAC_PI_2)
    };
    let hands_on_the_table = Keeps { clip: STEER, at: Some(0.5) };
    let guests =
        [(0, -1.0, RiderKind::Elder), (0, 1.0, RiderKind::Woman), (1, 1.0, RiderKind::Rival)];
    for (table, side, who) in guests {
        let model = Model::Rider(who);
        room.spawn((
            Name::new("Guest"),
            sits(table, side),
            Visibility::default(),
            Going::default(),
        ))
        .with_child((model, hands_on_the_table, Transform::from_rotation(model.ahead())));
    }
    let model = Model::Worker(Worker::StallOwner);
    let coat = Variant { coat: 2, number: 1 };
    room.spawn((
        Name::new("Landlady"),
        turned(LANDLADY, PI + 0.35),
        Visibility::default(),
        Going::default(),
    ))
    .with_child((model, coat, Landlady::default(), Transform::from_rotation(model.ahead())));
    let model = Model::Driver;
    room.spawn((
        Name::new("Driver at the counter"),
        Transform::from_translation(DRIVER),
        Visibility::default(),
        Going::default(),
    ))
    .with_child((model, Drinks, Transform::from_rotation(model.ahead())));
}

/// She throws her arms up at whoever is too drunk.
pub(super) fn refuse(
    mut commands: Commands,
    time: Res<Time>,
    mut news: MessageReader<BarNews>,
    mut landlady: Query<(Entity, &mut Landlady)>,
) {
    let refuses = news.read().any(|news| *news == BarNews::Refused(Refusal::TooDrunk));
    for (model, mut landlady) in &mut landlady {
        if refuses {
            landlady.0 = REFUSES_FOR;
            commands.entity(model).insert(Standing(ANGER));
        } else if landlady.0 > 0.0 {
            landlady.0 -= time.delta_secs();
            if landlady.0 <= 0.0 {
                commands.entity(model).remove::<Standing>();
            }
        }
    }
}

/// The glass for each drink: what is in it, and how high it is.
fn filled(drink: Drink) -> (Color, f32, f32) {
    match drink {
        Drink::Beer => (Color::srgb_u8(0xd8, 0x96, 0x04), 0.034, 0.15),
        Drink::Spirit => (Color::srgb_u8(0xa8, 0x9c, 0x7c), 0.032, 0.10),
        Drink::Juice => (Color::srgb_u8(0xc0, 0x98, 0x28), 0.033, 0.13),
    }
}

/// Puts a new glass into his hand, and takes the empty one away. What is in it gets lower.
pub(super) fn hand_the_glass(
    mut commands: Commands,
    visit: Single<&AtTheBar>,
    room: Single<Entity, With<super::Room>>,
    held: Option<Single<(Entity, &InHisHand)>>,
    (mut meshes, mut materials): (ResMut<Assets<Mesh>>, ResMut<Assets<StandardMaterial>>),
) {
    let drink = visit.glass.map(|glass| glass.drink());
    if held.as_ref().map(|held| held.1.0) == drink {
        return;
    }
    if let Some(held) = held {
        commands.entity(held.0).despawn();
    }
    let Some(drink) = drink else { return };
    let (color, wide, high) = filled(drink);
    let mut inside = Shapes::default();
    let full = high * 0.8;
    inside.turned(
        Transform::default(),
        &[(0.0, 0.006), (wide * 0.86, 0.006), (wide * 0.92, full), (0.0, full)],
        20,
    );
    let mut wall = Shapes::default();
    let ring = [
        (0.0, 0.0),
        (wide * 0.92, 0.0),
        (wide, high),
        (wide - 0.0025, high),
        (wide * 0.94 - 0.002, full),
    ];
    wall.turned(Transform::default(), &ring, 24);
    let clear = StandardMaterial {
        base_color: Color::srgba(0.85, 0.95, 0.95, 0.12),
        alpha_mode: AlphaMode::Blend,
        perceptual_roughness: 0.08,
        reflectance: 0.6,
        ..default()
    };
    let wet = StandardMaterial { perceptual_roughness: 0.15, base_color: color, ..default() };
    let mut froth = Shapes::default();
    if drink == Drink::Beer {
        let top =
            [(0.0, full), (wide * 0.93, full), (wide * 0.95, full + 0.014), (0.0, full + 0.018)];
        froth.turned(Transform::default(), &top, 20);
    }
    let foam = StandardMaterial { base_color: Color::srgb(0.96, 0.92, 0.82), ..default() };
    commands.entity(*room).with_child((
        InHisHand(drink),
        Transform::from_translation(Vec3::new(0.1, COUNTER, -0.35)),
        Visibility::default(),
        children![
            (Mesh3d(meshes.add(inside.mesh(1.0))), MeshMaterial3d(materials.add(wet))),
            (Mesh3d(meshes.add(froth.mesh(1.0))), MeshMaterial3d(materials.add(foam))),
            (Mesh3d(meshes.add(wall.mesh(1.0))), MeshMaterial3d(materials.add(clear))),
        ],
    ));
}

const ARM: [&str; 4] =
    ["mixamorig:RightArm", "mixamorig:RightForeArm", grip::HAND, "mixamorig:Head"];

/// From the bone of the head to the lips, and from there to the glass that waits, in metres: to his
/// right, up and ahead.
const LIPS: Vec3 = Vec3::new(0.0, 0.035, 0.125);
const WAITS: Vec3 = Vec3::new(0.03, -0.11, 0.17);
/// The hand is this far above the foot of the glass, in metres.
const IN_THE_HAND: f32 = 0.05;
/// How far the glass sways to each side, in metres.
const SWAYS: f32 = 0.14;
/// Where his fingers point around the glass: to his right, up and ahead.
const FINGERS: Vec3 = Vec3::new(-0.5, 0.0, 0.85);

/// How far a lift is: 0 with the glass down, and 1 at the lips.
fn lifted(since: f32) -> f32 {
    let share = (since / LIFTS_FOR).clamp(0.0, 1.0);
    let ease = |it: f32| it * it * (3.0 - 2.0 * it);
    ease((share / 0.3).min(1.0)) * ease(((1.0 - share) / 0.25).min(1.0))
}

/// Where the glass is from his head, how far it tips, and how far his head goes back.
fn pose(visit: &AtTheBar) -> Option<(Vec3, f32, f32)> {
    let glass = visit.glass?;
    let waits = LIPS + WAITS + Vec3::X * glass.aside() * SWAYS;
    let Some((sip, since)) = visit.lifts else { return Some((waits, 0.0, 0.0)) };
    let up = lifted(since);
    let beside = Vec3::X * glass.aside() * SWAYS * 0.8;
    let (to, tips, back) = match sip {
        Sip::Drinks => (LIPS + Vec3::new(0.0, -0.05, 0.035), 1.15, 0.38),
        Sip::Spills => (LIPS + beside + Vec3::new(0.0, -0.07, 0.05), 1.7, 0.12),
    };
    Some((waits.lerp(to, up), tips * up, back * up))
}

/// His right arm holds the glass, wherever the hand sways. Runs once the clips have moved the bones.
pub(super) fn raise_the_arm(
    visit: Option<Single<&AtTheBar>>,
    driver: Option<Single<Entity, With<Drinks>>>,
    held: Option<Single<Entity, With<InHisHand>>>,
    (children, names): (Query<&Children>, Query<&Name>),
    mut places: Places,
) {
    let (Some(visit), Some(driver)) = (visit, driver) else { return };
    let Some((at, tips, back)) = pose(&visit) else { return };
    let bone = |bone: &str| {
        let mut parts = children.iter_descendants(*driver);
        parts.find(|&part| names.get(part).is_ok_and(|name| name.as_str() == bone))
    };
    let [Some(upper), Some(fore), Some(hand), Some(head)] = ARM.map(bone) else { return };
    let body = place_of(*driver, &places);
    // His file looks towards `+z`, so his right hand is at its `-x`.
    let of_his = |at: Vec3| body.rotation * Vec3::new(-at.x, at.y, at.z);

    turn(head, Quat::from_axis_angle(body.rotation * Vec3::X, -back), &mut places);
    let skull = place_of(head, &places).translation;
    let glass = skull + of_his(at);
    let tipped = Quat::from_axis_angle(body.rotation * Vec3::X, -tips);
    let fingers = tipped * of_his(FINGERS).normalize();
    let holds = grip::turned(fingers, tipped * Vec3::Y);
    let wrist = glass - holds * grip::middle();
    let [shoulder, elbow, end] = [upper, fore, hand].map(|it| place_of(it, &places).translation);
    let bent = elbow_of(shoulder, wrist, [shoulder.distance(elbow), elbow.distance(end)], {
        of_his(Vec3::new(0.55, -1.0, -0.1))
    });
    turn(upper, arc(elbow - shoulder, bent - shoulder), &mut places);
    let [elbow, end] = [fore, hand].map(|it| place_of(it, &places).translation);
    turn(fore, arc(end - elbow, wrist - elbow), &mut places);
    let is = place_of(hand, &places).rotation;
    turn(hand, holds * is.inverse(), &mut places);
    for (name, closes) in grip::FINGERS {
        if let Some(finger) = bone(name) {
            turn(finger, Quat::from_axis_angle(holds * grip::closes(), closes), &mut places);
        }
    }
    if let Some(thumb) = bone(grip::THUMB.0) {
        turn(thumb, Quat::from_axis_angle(fingers, -grip::THUMB.1), &mut places);
    }

    if let Some(held) = held {
        let holder = holder_of(*held, &places);
        let foot = glass + tipped * Vec3::NEG_Y * IN_THE_HAND;
        if let Ok((mut place, _)) = places.get_mut(*held) {
            place.translation = holder.compute_affine().inverse().transform_point3(foot);
            place.rotation = (holder.rotation.inverse() * tipped).normalize();
        }
    }
}

fn arc(from: Vec3, to: Vec3) -> Quat {
    Quat::from_rotation_arc(from.normalize_or(Vec3::Y), to.normalize_or(Vec3::Y))
}

/// Turns a bone where it is, as the street sees it.
fn turn(bone: Entity, by: Quat, places: &mut Places) {
    let holder = holder_of(bone, places).rotation;
    if let Ok((mut place, _)) = places.get_mut(bone) {
        place.rotation = (holder.inverse() * by * holder * place.rotation).normalize();
    }
}

/// Where the elbow is between a shoulder and a wrist, for an arm of these two lengths that bends
/// towards `bends`.
fn elbow_of(shoulder: Vec3, wrist: Vec3, [upper, fore]: [f32; 2], bends: Vec3) -> Vec3 {
    let way = wrist - shoulder;
    let far = way.length().clamp((upper - fore).abs() + 0.01, upper + fore - 0.005);
    let way = way.normalize_or(Vec3::Y);
    let along = (upper * upper - fore * fore + far * far) / (2.0 * far);
    let out = (upper * upper - along * along).max(0.0).sqrt();
    shoulder + way * along + bends.reject_from(way).normalize_or(Vec3::NEG_Y) * out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_elbow_keeps_the_length_of_the_arm() {
        let wrist = Vec3::new(0.1, 0.2, 0.3);
        let elbow = elbow_of(Vec3::ZERO, wrist, [0.28, 0.26], Vec3::NEG_Y);
        assert!((elbow.length() - 0.28).abs() < 1e-4);
        assert!((elbow.distance(wrist) - 0.26).abs() < 1e-4);
    }

    #[test]
    fn a_lift_begins_and_ends_with_the_glass_down() {
        assert_eq!((lifted(0.0), lifted(LIFTS_FOR)), (0.0, 0.0));
        assert_eq!(lifted(LIFTS_FOR / 2.0), 1.0);
    }
}
