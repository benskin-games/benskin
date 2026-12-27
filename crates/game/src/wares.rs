//! The stalls, tables and goods of the traders that fly apart when a bike hits them, and the cones,
//! barriers and drums that fly off. The rule is in
//! `benskin_sim::breakage`.
//!
//! What stood there is made of the parts of its [`Look`]. Each part becomes a thing of its own,
//! which rolls away and stays where it lies until others take its place.

use avian3d::prelude::*;
use benskin_sim::{
    breakage::{falls_apart, flies_off, wood_damage, wood_shock},
    crash::Obstacle,
    map::BuildingKind,
    shock::{Flight, flies},
};
use bevy::prelude::*;

use crate::{
    bike::{self, Bike, Driven, Motorbike},
    breakage::{GROUND_LAYER, HitAt, PIECE_LAYER, closing_speed},
    goods_look,
    noise::Clash,
    parts::Smashed,
    patch::Lying,
    town::{Beside, Built, Edition, Placed, Things},
    town_look::{Look, Part},
    town_view::Dressed,
};

/// The model of a cone.
pub(crate) const CONE: &str = "prop-traffic-cone";

/// Every part of what flies apart or flies off, by the name of its model.
pub(crate) const PARTS: [&str; 63] = [
    "building-stall-cloth",
    "building-stall-food",
    "prop-barrier",
    "prop-basket-peppers",
    "prop-basket-tomatoes",
    "prop-bottle-crates",
    "prop-chair-blue",
    "prop-chair-red",
    "prop-chair-white",
    "prop-craft-basins",
    "prop-craft-pots",
    "prop-craft-stools",
    "prop-crate-mangoes",
    "prop-crate-oranges",
    "prop-crate-tomatoes",
    "prop-drum",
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
    "prop-goods-cassava-sticks",
    "prop-goods-charcoal",
    "prop-goods-cocoa",
    "prop-goods-coffee",
    "prop-goods-crayfish",
    "prop-goods-fish",
    "prop-goods-ginger",
    "prop-goods-greens",
    "prop-goods-herbs",
    "prop-goods-kola",
    "prop-goods-medicine",
    "prop-goods-ndole",
    "prop-goods-okra",
    "prop-goods-onions",
    "prop-goods-palm-nuts",
    "prop-goods-papaya-soursop",
    "prop-goods-peanuts",
    "prop-goods-pineapples",
    "prop-goods-plantains",
    "prop-goods-potatoes",
    "prop-goods-roots",
    "prop-goods-safou",
    "prop-goods-smoked-fish",
    "prop-goods-smoked-meat",
    "prop-goods-sugar-cane",
    "prop-goods-tomatoes",
    "prop-goods-watermelons",
    "prop-grill",
    "prop-jerrycan",
    "prop-parasol-blue",
    "prop-parasol-green",
    "prop-parasol-red",
    "prop-parasol-yellow",
    "prop-plastic-table",
    "prop-tea-basket",
    "prop-tomato-table",
    CONE,
];

/// How wide the pole of a parasol is, and the size of its cloth: half its width, and its height. The
/// cloth is a cone, so that no parasol stands on its head.
const POLE: f32 = 0.12;
const CLOTH: (f32, f32) = (1.15, 0.6);

/// Share of its flight that a part keeps when it stood too far away to be hit.
const LEAST: f32 = 0.3;
/// How far from the bike a part takes the least, in metres.
const FAR: f32 = 4.0;
/// How fast the parts fly away from each other, in metres per second.
const APART: f32 = 1.0;
/// Something high falls over, and never faster than this, in radians per second.
const TIPPING: f32 = 1.6;
/// Higher than the ground by this, a part does not start in it, in metres.
const ABOVE_THE_GROUND: f32 = 0.08;

/// A chair, a crate or another part of what a bike hit, as it flies or lies. Its origin is its foot.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub struct Ware(pub(crate) &'static str);

/// Lets a bike ride through what gives way beside the road.
pub struct WaresPlugin;

impl Plugin for WaresPlugin {
    fn build(&self, app: &mut App) {
        app.add_observer(hit_what_stands);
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
    if let Some(goods) = goods_look::of(part) {
        return goods.size;
    }
    match part {
        "building-stall-cloth" => Vec3::new(3.2, 2.33, 2.16),
        "building-stall-food" => Vec3::new(3.38, 2.45, 2.3),
        "prop-barrier" => Vec3::new(2.0, 1.04, 0.58),
        "prop-bottle-crates" => Vec3::new(1.28, 0.85, 0.36),
        "prop-craft-basins" => Vec3::new(0.64, 0.9, 0.64),
        "prop-craft-pots" => Vec3::new(1.08, 0.44, 0.68),
        "prop-craft-stools" => Vec3::new(0.88, 1.09, 0.48),
        "prop-food-beignet-fire" => Vec3::new(0.74, 0.41, 0.7),
        "prop-food-beignet-stool" => Vec3::new(0.68, 0.8, 0.68),
        "prop-food-braise" => Vec3::new(0.55, 0.34, 0.49),
        "prop-food-breakfast" => Vec3::new(1.0, 1.11, 0.52),
        "prop-food-palm-wine" => Vec3::new(1.1, 0.76, 0.34),
        "prop-food-pot" => Vec3::new(0.72, 0.74, 0.68),
        "prop-food-soya" => Vec3::new(0.93, 0.61, 0.93),
        "prop-food-water" => Vec3::new(0.68, 0.53, 0.4),
        "prop-fuel-bottles" => Vec3::new(0.84, 1.02, 0.59),
        "prop-goods-avocados" => Vec3::new(0.96, 0.26, 0.68),
        "prop-goods-charcoal" => Vec3::new(0.89, 0.76, 0.52),
        "prop-goods-fish" => Vec3::new(0.69, 0.13, 0.69),
        "prop-goods-greens" => Vec3::new(0.94, 0.13, 0.7),
        "prop-goods-onions" => Vec3::new(0.54, 0.63, 0.53),
        "prop-goods-peanuts" => Vec3::new(0.89, 0.25, 0.48),
        "prop-goods-pineapples" => Vec3::new(0.56, 0.39, 0.51),
        "prop-goods-plantains" => Vec3::new(0.71, 0.5, 0.51),
        "prop-goods-potatoes" => Vec3::new(0.49, 0.49, 0.49),
        "prop-goods-roots" => Vec3::new(0.55, 0.24, 0.56),
        "prop-goods-tomatoes" => Vec3::new(0.59, 0.32, 0.59),
        "prop-goods-watermelons" => Vec3::new(0.74, 0.43, 0.64),
        "prop-drum" => Vec3::new(0.59, 0.89, 0.59),
        "prop-grill" => Vec3::new(1.0, 0.89, 0.48),
        "prop-jerrycan" => Vec3::new(0.28, 0.39, 0.18),
        "prop-plastic-table" => Vec3::new(0.86, 0.72, 0.86),
        "prop-tomato-table" => Vec3::new(1.4, 0.86, 0.88),
        CONE => Vec3::new(0.42, 0.7, 0.42),
        basket if basket.starts_with("prop-basket") => Vec3::new(0.58, 0.37, 0.53),
        fruit if fruit.starts_with("prop-crate") => Vec3::new(0.59, 0.31, 0.43),
        chair if chair.starts_with("prop-chair") => Vec3::new(0.52, 0.86, 0.54),
        _ => Vec3::new(2.4, 2.5, 2.28),
    }
}

/// How heavy a part is, in kilograms: an estimate for a full crate, an empty drum and a dry sack.
fn weight_of(part: &str) -> f32 {
    if let Some(goods) = goods_look::of(part) {
        return goods.weight;
    }
    match part {
        "building-stall-cloth" | "building-stall-food" => 70.0,
        "prop-barrier" | "prop-grill" | "prop-goods-potatoes" | "prop-goods-watermelons" => 45.0,
        "prop-goods-charcoal" | "prop-goods-onions" | "prop-goods-roots" => 35.0,
        "prop-bottle-crates" | "prop-fuel-bottles" | "prop-tomato-table" | "prop-jerrycan" => 25.0,
        "prop-drum" => 18.0,
        "prop-goods-greens" | "prop-food-water" | CONE => 3.0,
        "prop-plastic-table" | "prop-craft-basins" => 6.0,
        goods if goods.starts_with("prop-goods") || goods.starts_with("prop-food") => 15.0,
        fruit if fruit.starts_with("prop-crate") => 18.0,
        basket if basket.starts_with("prop-basket") => 8.0,
        chair if chair.starts_with("prop-chair") => 2.5,
        // A parasol with its foot, and whatever is new.
        _ => 12.0,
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

type MayGiveWay = Or<(With<Built>, With<Placed>, With<Beside>)>;
type Standing = (
    &'static Transform,
    Option<(&'static Built, &'static Edition)>,
    Option<&'static Placed>,
    Option<&'static Beside>,
);

fn hit_what_stands(
    hit: On<CollisionStart>,
    mut commands: Commands,
    time: Res<Time>,
    standing: Query<Standing, MayGiveWay>,
    mut things: ResMut<Things>,
    (mut smashed, mut clashes): (MessageWriter<Smashed>, MessageWriter<Clash>),
    mut bikes: Query<Hitting, With<Motorbike>>,
) {
    let (one, other) = (hit.collider1, hit.collider2);
    let (thing, bike) = if standing.contains(one) { (one, other) } else { (other, one) };
    let Ok((place, building, object, beside)) = standing.get(thing) else { return };
    let Ok((bike, mut velocity, driven, is_player)) = bikes.get_mut(bike) else { return };
    // The physics has already stopped the bike: this is how it came.
    let came = driven.0;
    let closing = |half| closing_speed(place, half, bike.translation, came);
    let (look, closing, goes) = if let Some((&Built(kind), edition)) = building {
        let (width, depth, _) = kind.size();
        let closing = closing(Vec2::new(width, depth) / 2.0);
        (Look::of(kind, edition.0), closing, falls_apart(kind, closing))
    } else if let Some(&Placed(kind)) = object {
        let (half, deep, _) = kind.trunk().unwrap_or_default();
        let closing = closing(Vec2::new(half, deep));
        (Look::Object(kind), closing, flies_off(kind, closing))
    } else if let Some(&Beside(kind)) = beside {
        let (width, depth, _) = kind.size();
        let closing = closing(Vec2::new(width, depth) / 2.0);
        (Look::Beside(kind), closing, kind.falls_apart(closing))
    } else {
        return;
    };
    // Two bikes can hit it in the same step: only the first finds it on the list.
    if !goes || !things.lose(thing) {
        return;
    }
    let is_felt = object.is_none_or(|object| object.0.trunk().is_some());
    if is_felt {
        if is_player {
            smashed.write(Smashed { obstacle: Obstacle::Wood, closing });
        } else {
            clashes.write(Clash::into_wood(bike.translation, closing));
        }
        let ahead = bike::heading(bike);
        velocity.0 = came - ahead * wood_shock(wood_damage(closing), came.dot(ahead));
    }
    commands.entity(thing).despawn();
    let now = time.elapsed_secs();
    let is_terrace = matches!(look, Look::Building(BuildingKind::Terrace, _));
    for part in look.parts() {
        if let Part::Model(name, at) = part {
            let mut part =
                commands.spawn(ware(name, *place, at, bike.translation, came.with_y(0.0), now));
            if let Some(&Placed(kind)) = object {
                part.insert(Look::ObjectInDetail(kind));
            }
            if is_terrace {
                part.insert(Look::OffATerrace(name));
            }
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
    let near = 1.0_f32.lerp(LEAST, (away.length() / FAR).min(1.0));
    let outwards = away.normalize_or_zero();
    let Flight { share, up, spin } = flies(weight_of(name));
    let spin = if size_of(name).y > 2.0 { spin.min(TIPPING) } else { spin };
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
        LinearVelocity((came * share + Vec3::Y * up) * near + outwards * APART),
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
    use benskin_sim::{breakage::is_loose, clutter::Clutter, map::ObjectKind};

    use super::*;

    #[test]
    fn the_list_names_every_part_of_what_falls_apart() {
        let falling = BuildingKind::ALL.into_iter().filter(|&kind| falls_apart(kind, 14.0));
        let looks = falling.flat_map(|kind| (0..8).map(move |edition| Look::of(kind, edition)));
        let loose = ObjectKind::ALL.into_iter().filter(|&kind| is_loose(kind)).map(Look::Object);
        let pitches = Clutter::ALL.into_iter().filter(|kind| kind.gives_way()).map(Look::Beside);
        let mut names: Vec<_> = looks
            .chain(loose)
            .chain(pitches)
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
    fn a_chair_flies_higher_than_a_sack_of_potatoes() {
        let mut app = App::new();
        let mut up = |name| {
            let bike = Vec3::new(0.0, 0.5, 1.0);
            let came = Vec3::NEG_Z * 12.0;
            let part = ware(name, Transform::IDENTITY, Transform::IDENTITY, bike, came, 0.0);
            let part = app.world_mut().spawn(part).id();
            app.world().get::<LinearVelocity>(part).unwrap().y
        };
        assert!(up("prop-chair-red") > 2.0 * up("prop-goods-potatoes"));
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
