//! The stalls, tables and goods of the traders that fly apart when a bike hits them. The rule is in
//! `benskin_sim::breakage`.
//!
//! What stood there is made of the parts of its [`Look`]. Each part becomes a thing of its own,
//! which rolls away and stays where it lies until others take its place.

use avian3d::prelude::*;
use benskin_sim::{
    breakage::{falls_apart, wood_damage, wood_shock},
    crash::Obstacle,
};
use bevy::prelude::*;

use crate::{
    bike::{self, Bike, Driven, Motorbike},
    breakage::{GROUND_LAYER, HitAt, PIECE_LAYER, closing_speed},
    parts::Smashed,
    patch::Lying,
    town::{Built, Edition, Things},
    town_look::{Look, Part},
    town_view::Dressed,
};

/// Every part of the stalls, tables and goods, by the name of its model.
pub(crate) const PARTS: [&str; 39] = [
    "building-stall-cloth",
    "building-stall-food",
    "prop-basket-peppers",
    "prop-basket-tomatoes",
    "prop-bottle-crates",
    "prop-chair-blue",
    "prop-chair-red",
    "prop-chair-white",
    "prop-crate-mangoes",
    "prop-crate-oranges",
    "prop-crate-tomatoes",
    "prop-food-beignet-fire",
    "prop-food-beignet-stool",
    "prop-food-braise",
    "prop-food-breakfast",
    "prop-food-palm-wine",
    "prop-food-pot",
    "prop-food-soya",
    "prop-food-water",
    "prop-fuel-bottles",
    "prop-goods-avocados",
    "prop-goods-charcoal",
    "prop-goods-fish",
    "prop-goods-greens",
    "prop-goods-onions",
    "prop-goods-pineapples",
    "prop-goods-plantains",
    "prop-goods-potatoes",
    "prop-goods-roots",
    "prop-goods-tomatoes",
    "prop-goods-watermelons",
    "prop-grill",
    "prop-jerrycan",
    "prop-parasol-blue",
    "prop-parasol-green",
    "prop-parasol-red",
    "prop-parasol-yellow",
    "prop-plastic-table",
    "prop-tomato-table",
];

/// How wide the pole of a parasol is, and the size of its cloth: half its width, and its height. The
/// cloth is a cone, so that no parasol stands on its head.
const POLE: f32 = 0.12;
const CLOTH: (f32, f32) = (1.15, 0.6);

/// Share of the bike's speed that a part takes when the bike hits it, and when it stood too far away
/// to be hit.
const PUSH: (f32, f32) = (0.5, 0.15);
/// How far from the bike a part takes the least, in metres.
const FAR: f32 = 4.0;
/// How fast the parts fly up, and away from each other, in metres per second.
const UP: f32 = 1.8;
const APART: f32 = 1.0;
/// How fast a part tumbles, and how fast something high falls over, in radians per second.
const TUMBLING: f32 = 4.0;
const TIPPING: f32 = 1.6;
/// Higher than the ground by this, a part does not start in it, in metres.
const ABOVE_THE_GROUND: f32 = 0.08;

/// A chair, a crate or another part of what a bike hit, as it flies or lies. Its origin is its foot.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub struct Ware(pub(crate) &'static str);

/// Lets a bike ride through what the traders put beside the road.
pub struct WaresPlugin;

impl Plugin for WaresPlugin {
    fn build(&self, app: &mut App) {
        app.add_observer(hit_a_stall);
    }
}

/// Shows the parts as they lie.
pub struct WaresViewPlugin;

impl Plugin for WaresViewPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, lift_the_patch);
    }
}

/// How large a part is along `x`, up and along `z`, in metres.
pub(crate) fn size_of(part: &str) -> Vec3 {
    match part {
        "building-stall-cloth" => Vec3::new(3.2, 2.33, 2.16),
        "building-stall-food" => Vec3::new(3.38, 2.45, 2.3),
        "prop-bottle-crates" => Vec3::new(1.28, 0.85, 0.36),
        "prop-food-beignet-fire" => Vec3::new(0.75, 0.38, 0.65),
        "prop-food-beignet-stool" => Vec3::new(0.69, 0.9, 0.67),
        "prop-food-braise" => Vec3::new(0.55, 0.33, 0.55),
        "prop-food-breakfast" => Vec3::new(1.0, 1.06, 0.53),
        "prop-food-palm-wine" => Vec3::new(1.1, 0.75, 0.36),
        "prop-food-pot" => Vec3::new(0.7, 0.73, 0.64),
        "prop-food-soya" => Vec3::new(0.94, 0.66, 0.93),
        "prop-food-water" => Vec3::new(0.67, 0.53, 0.4),
        "prop-fuel-bottles" => Vec3::new(0.84, 1.02, 0.59),
        "prop-goods-avocados" => Vec3::new(1.0, 0.36, 0.72),
        "prop-goods-charcoal" => Vec3::new(0.89, 0.76, 0.52),
        "prop-goods-fish" => Vec3::new(0.7, 0.18, 0.7),
        "prop-goods-greens" => Vec3::new(0.89, 0.13, 0.55),
        "prop-goods-onions" => Vec3::new(0.53, 0.63, 0.55),
        "prop-goods-pineapples" => Vec3::new(0.48, 0.5, 0.49),
        "prop-goods-plantains" => Vec3::new(0.83, 0.41, 0.72),
        "prop-goods-potatoes" => Vec3::new(0.49, 0.48, 0.48),
        "prop-goods-roots" => Vec3::new(0.7, 0.27, 0.64),
        "prop-goods-tomatoes" => Vec3::new(0.6, 0.38, 0.58),
        "prop-goods-watermelons" => Vec3::new(0.78, 0.48, 0.66),
        "prop-grill" => Vec3::new(1.0, 0.89, 0.48),
        "prop-jerrycan" => Vec3::new(0.28, 0.39, 0.18),
        "prop-plastic-table" => Vec3::new(0.86, 0.72, 0.86),
        "prop-tomato-table" => Vec3::new(1.4, 0.92, 0.8),
        basket if basket.starts_with("prop-basket") => Vec3::new(0.5, 0.38, 0.5),
        fruit if fruit.starts_with("prop-crate") => Vec3::new(0.56, 0.31, 0.4),
        chair if chair.starts_with("prop-chair") => Vec3::new(0.52, 0.86, 0.54),
        _ => Vec3::new(2.4, 2.5, 2.28),
    }
}

fn solid(part: &str) -> Collider {
    let size = size_of(part);
    let at = |height: f32, shape: Collider| (Vec3::Y * height, Quat::IDENTITY, shape);
    if part.starts_with("prop-parasol") {
        let pole = Collider::cuboid(POLE, size.y, POLE);
        let cloth = Collider::cone(CLOTH.0, CLOTH.1);
        return Collider::compound(vec![at(size.y / 2.0, pole), at(size.y - CLOTH.1 / 2.0, cloth)]);
    }
    Collider::compound(vec![at(size.y / 2.0, Collider::cuboid(size.x, size.y, size.z))])
}

type Hitting = (&'static Transform, &'static mut LinearVelocity, &'static Driven, Has<Bike>);

fn hit_a_stall(
    hit: On<CollisionStart>,
    mut commands: Commands,
    time: Res<Time>,
    stalls: Query<(&Transform, &Built, &Edition)>,
    mut things: ResMut<Things>,
    mut smashed: MessageWriter<Smashed>,
    mut bikes: Query<Hitting, With<Motorbike>>,
) {
    let (one, other) = (hit.collider1, hit.collider2);
    let (stall, bike) = if stalls.contains(one) { (one, other) } else { (other, one) };
    let Ok((place, &Built(kind), &Edition(edition))) = stalls.get(stall) else { return };
    let Ok((bike, mut velocity, driven, is_player)) = bikes.get_mut(bike) else { return };
    // The physics has already stopped the bike: this is how it came.
    let came = driven.0;
    let (width, depth, _) = kind.size();
    let closing = closing_speed(place, Vec2::new(width, depth) / 2.0, bike.translation, came);
    // Two bikes can hit it in the same step: only the first finds it on the list.
    if !falls_apart(kind, closing) || !things.lose(stall) {
        return;
    }
    if is_player {
        smashed.write(Smashed { obstacle: Obstacle::Wood, closing });
    }
    let ahead = bike::heading(bike);
    velocity.0 = came - ahead * wood_shock(wood_damage(closing), came.dot(ahead));
    commands.entity(stall).despawn();
    let now = time.elapsed_secs();
    for part in Look::of(kind, edition).parts() {
        if let Part::Model(name, at) = part {
            commands.spawn(ware(name, *place, at, bike.translation, came.with_y(0.0), now));
        }
    }
}

/// A part that a bike at `bike` hits as it comes with this velocity.
fn ware(
    name: &'static str,
    stall: Transform,
    at: Transform,
    bike: Vec3,
    came: Vec3,
    now: f32,
) -> impl Bundle {
    let place = stall * at;
    let away = (place.translation - bike).with_y(0.0);
    let share = PUSH.0.lerp(PUSH.1, (away.length() / FAR).min(1.0));
    let outwards = away.normalize_or_zero();
    let spin = if size_of(name).y > 2.0 { TIPPING } else { TUMBLING };
    let falls = (came.normalize_or_zero() + outwards).normalize_or_zero();
    (
        Name::new("Ware"),
        Ware(name),
        Look::Ware(name),
        HitAt(now),
        RigidBody::Dynamic,
        solid(name),
        CollisionLayers::new(PIECE_LAYER, GROUND_LAYER),
        place.with_translation(place.translation + Vec3::Y * ABOVE_THE_GROUND),
        Visibility::default(),
        LinearVelocity(came * share + Vec3::Y * UP * (share / PUSH.0) + outwards * APART),
        AngularVelocity(Vec3::Y.cross(falls) * spin),
    )
}

/// The dark patch of something that stands would turn over with it.
fn lift_the_patch(
    mut commands: Commands,
    wares: Query<&Children, (With<Ware>, Added<Dressed>)>,
    patches: Query<(), With<Lying>>,
) {
    for children in &wares {
        for child in children.iter().filter(|&child| patches.contains(child)) {
            commands.entity(child).despawn();
        }
    }
}

#[cfg(test)]
mod tests {
    use benskin_sim::map::BuildingKind;

    use super::*;

    #[test]
    fn the_list_names_every_part_of_what_falls_apart() {
        let falling = BuildingKind::ALL.into_iter().filter(|&kind| falls_apart(kind, 14.0));
        let looks = falling.flat_map(|kind| (0..8).map(move |edition| Look::of(kind, edition)));
        let mut names: Vec<_> = looks
            .flat_map(Look::parts)
            .map(|part| match part {
                Part::Model(name, _) => name,
                Part::Plain(..) => "a plain box",
            })
            .collect();
        names.sort_unstable();
        names.dedup();
        assert_eq!(names, PARTS);
    }

    #[test]
    fn a_part_near_the_bike_flies_farther_than_one_at_the_other_end() {
        let mut app = App::new();
        let mut speed = |x: f32| {
            let at = Transform::from_xyz(x, 0.0, 0.0);
            let bike = Vec3::new(0.0, 0.5, 1.0);
            let came = Vec3::NEG_Z * 12.0;
            let part = ware("prop-basket-peppers", Transform::IDENTITY, at, bike, came, 0.0);
            let part = app.world_mut().spawn(part).id();
            app.world().get::<LinearVelocity>(part).unwrap().0.dot(Vec3::NEG_Z)
        };
        let (near, far) = (speed(0.0), speed(5.0));
        assert!(near > far && far > 0.0, "{near} and {far}");
    }
}
