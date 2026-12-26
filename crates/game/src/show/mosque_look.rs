//! What the buildings of the quarter of the mosque look like: their files, whose textures show
//! flaked paint, rain streaks and red dust, and the boxes that stand in for them from far.

use benskin_sim::{floors::Slab, map::BuildingKind, quality::Level};
use bevy::prelude::*;

use crate::town_look::{Reach, slab};

/// Where the men who grill soya have their coals: in the hearth, and in the drum beside it.
pub(crate) const COALS: [Vec3; 2] = [Vec3::new(-1.2, 0.82, 1.15), Vec3::new(1.55, 0.88, 1.18)];

/// The files of its model: the whole one, and a light copy that shows the same texture. `None` for
/// a building of another quarter.
pub(crate) fn models(kind: BuildingKind) -> Option<[&'static str; 2]> {
    Some(match kind {
        BuildingKind::Mosque => ["building-mosque", "building-mosque-light"],
        BuildingKind::MosqueGate => ["building-mosque-gate", "building-mosque-gate-light"],
        BuildingKind::MosqueWash => ["building-mosque-wash", "building-mosque-wash-light"],
        BuildingKind::OldMosque => ["building-mosque-old", "building-mosque-old-light"],
        BuildingKind::SoyaGrill => ["building-soya-grill", "building-soya-grill-light"],
        BuildingKind::Butcher => ["building-butcher", "building-butcher-light"],
        BuildingKind::Tailor => ["building-tailor", "building-tailor-light"],
        BuildingKind::Embroiderer => ["building-embroiderer", "building-embroiderer-light"],
        BuildingKind::LaneHouse => ["building-lane-house", "building-lane-house-light"],
        BuildingKind::PassageHouse => ["building-lane-house-2", "building-lane-house-2-light"],
        BuildingKind::BalconyHouse => ["building-lane-house-3", "building-lane-house-3-light"],
        _ => return None,
    })
}

/// Whether it stands alone and shows from far, and not in a row of others.
fn is_large(kind: BuildingKind) -> bool {
    use BuildingKind::{Mosque, MosqueGate, OldMosque};
    matches!(kind, Mosque | MosqueGate | OldMosque)
}

/// The most triangles that its light copy takes, and its boxes.
pub(crate) fn most_from_afar(kind: BuildingKind) -> Option<[usize; 2]> {
    models(kind).map(|_| if is_large(kind) { [3_000, 120] } else { [900, 48] })
}

/// From how far each of its copies shows. Two rows of shops face each other in the lanes, so a light
/// level shows their light copies for a short way only, and never a whole one.
pub(crate) fn reach(kind: BuildingKind, level: Level) -> Option<Reach> {
    models(kind)?;
    Some(match (level, is_large(kind)) {
        (Level::Least, true) => Reach { whole: 0.1, middle: 80.0 },
        (Level::Light, true) => Reach { whole: 0.2, middle: 95.0 },
        (Level::Medium, true) => Reach { whole: 45.0, middle: 220.0 },
        (Level::Strong, true) => Reach { whole: 90.0, middle: 440.0 },
        (Level::Full, true) => Reach { whole: 160.0, middle: 880.0 },
        (Level::Least, false) => Reach { whole: 0.1, middle: 28.0 },
        (Level::Light, false) => Reach { whole: 0.2, middle: 38.0 },
        (Level::Medium, false) => Reach { whole: 22.0, middle: 110.0 },
        (Level::Strong, false) => Reach { whole: 50.0, middle: 250.0 },
        (Level::Full, false) => Reach { whole: 90.0, middle: 500.0 },
    })
}

/// The floors that people walk on.
pub(crate) fn floor(kind: BuildingKind) -> &'static [Slab] {
    match kind {
        BuildingKind::MosqueWash => &const { [slab((-3.15, 3.15), (-3.15, 3.15), 0.22)] },
        BuildingKind::OldMosque => &const { [slab((-4.05, 4.7), (-6.45, 6.3), 0.36)] },
        BuildingKind::SoyaGrill => &const { [slab((-3.35, 3.3), (-2.2, 1.95), 0.14)] },
        BuildingKind::Butcher => &const { [slab((-2.45, 2.4), (-2.5, 2.4), 0.23)] },
        BuildingKind::Tailor => &const { [slab((-2.8, 2.8), (-2.7, 2.6), 0.25)] },
        BuildingKind::Embroiderer => &const { [slab((-1.9, 1.9), (-1.85, 2.1), 0.3)] },
        BuildingKind::LaneHouse => &const { [slab((-2.9, 2.9), (-3.15, 3.45), 0.2)] },
        BuildingKind::PassageHouse => {
            &const { [slab((-4.35, -0.1), (-3.0, 3.0), 0.19), slab((2.0, 4.4), (-3.0, 3.0), 0.19)] }
        }
        BuildingKind::BalconyHouse => &const { [slab((-2.95, 3.0), (-3.5, 3.33), 0.2)] },
        _ => &[],
    }
}

const OCHRE: Color = Color::srgb_u8(0xb9, 0x7c, 0x47);
const BRICK_RED: Color = Color::srgb_u8(0x93, 0x43, 0x2c);
const GREEN: Color = Color::srgb_u8(0x3c, 0x7a, 0x5c);
const PALE: Color = Color::srgb_u8(0xb3, 0xa9, 0x96);
const ROSE: Color = Color::srgb_u8(0xb0, 0x8d, 0x76);
const WASHED_GREEN: Color = Color::srgb_u8(0x9c, 0xa8, 0x8b);
const BLUE: Color = Color::srgb_u8(0x4c, 0x71, 0x9c);
const PLANKS: Color = Color::srgb_u8(0x33, 0x63, 0x3d);
const EARTH: Color = Color::srgb_u8(0xa0, 0x6b, 0x42);
const SHEETS: Color = Color::srgb_u8(0x86, 0x70, 0x62);
const SHADE: Color = Color::srgb_u8(0x4f, 0x43, 0x38);

/// A box from one side to the other one, from its lowest to its highest point, and from its back to
/// its front.
fn part(
    (left, right): (f32, f32),
    (low, high): (f32, f32),
    (back, front): (f32, f32),
    color: Color,
) -> (Vec3, Vec3, Option<Color>) {
    let middle = Vec3::new(left.midpoint(right), low.midpoint(high), back.midpoint(front));
    (middle, Vec3::new(right - left, high - low, front - back), Some(color))
}

/// Its largest walls and roofs. They lie behind those of the model, for both show at once near the
/// edge of a part of the map.
pub(crate) fn frame(kind: BuildingKind) -> Vec<(Vec3, Vec3, Option<Color>)> {
    // The square around this place, this far to each side.
    let square = |(x, z): (f32, f32), half: f32, high: (f32, f32), color: Color| {
        part((x - half, x + half), high, (z - half, z + half), color)
    };
    match kind {
        BuildingKind::Mosque => {
            let (dome, tower, small): ((f32, f32), (f32, f32), (f32, f32)) =
                ((0.3, -1.0), (-15.3, 6.8), (16.0, -8.3));
            vec![
                part((-10.2, 10.8), (0.3, 4.1), (-10.2, 4.9), PALE),
                part((-10.2, 10.8), (4.1, 8.2), (-10.2, 4.9), OCHRE),
                part((-12.6, 13.2), (8.2, 8.7), (-10.4, 6.4), GREEN),
                part((-3.0, 3.6), (5.0, 10.4), (5.0, 8.6), BRICK_RED),
                square(dome, 3.8, (8.7, 11.2), OCHRE),
                square(dome, 3.6, (11.2, 14.6), GREEN),
                square(dome, 2.2, (14.6, 16.4), GREEN),
                square(tower, 1.3, (0.3, 18.0), OCHRE),
                square(tower, 0.8, (18.0, 21.0), OCHRE),
                square(small, 1.0, (0.3, 14.5), OCHRE),
            ]
        }
        BuildingKind::MosqueGate => {
            let mut all = vec![
                part((-6.4, 6.4), (4.2, 5.2), (-0.2, 0.4), BRICK_RED),
                part((-3.0, 3.0), (5.2, 6.4), (-0.2, 0.4), BRICK_RED),
            ];
            for side in [-1.0f32, 1.0] {
                let across = |near: f32, far: f32| {
                    ((side * near).min(side * far), (side * near).max(side * far))
                };
                all.extend([
                    part(across(2.9, 3.6), (0.0, 4.2), (-0.2, 0.4), BRICK_RED),
                    part(across(6.7, 10.8), (0.0, 2.7), (-1.5, 1.1), BRICK_RED),
                    part(across(6.7, 10.9), (2.7, 3.0), (-1.7, 1.3), GREEN),
                ]);
            }
            all
        }
        BuildingKind::MosqueWash => vec![
            part((-2.5, 2.5), (2.5, 3.3), (-2.5, 2.5), OCHRE),
            part((-2.8, 2.8), (3.5, 4.1), (-2.8, 2.8), GREEN),
            square((-2.6, -2.6), 0.2, (0.0, 2.5), OCHRE),
            square((2.6, 2.6), 0.2, (0.0, 2.5), OCHRE),
            square((-2.6, 2.6), 0.2, (0.0, 2.5), OCHRE),
            square((2.6, -2.6), 0.2, (0.0, 2.5), OCHRE),
        ],
        BuildingKind::OldMosque => vec![
            part((-3.6, 4.1), (0.2, 4.4), (-6.0, 2.0), PALE),
            square((3.2, 4.7), 1.1, (0.2, 8.4), PALE),
            square((3.3, 4.8), 0.6, (8.4, 10.0), PALE),
            square((3.3, 4.8), 0.4, (10.0, 11.4), GREEN),
        ],
        BuildingKind::SoyaGrill => vec![
            part((-3.4, 3.4), (2.3, 2.5), (-2.2, 2.2), SHEETS),
            part((-3.0, 3.0), (0.2, 2.0), (-2.05, -1.95), SHADE),
            part((-2.7, 0.3), (0.1, 0.7), (0.8, 1.4), BRICK_RED),
        ],
        BuildingKind::Butcher => vec![
            part((-2.2, 2.2), (0.1, 3.0), (-2.3, -0.9), ROSE),
            part((-2.0, 2.0), (0.2, 0.9), (0.4, 1.0), PALE),
            part((-2.5, 2.5), (3.0, 3.1), (-2.4, 2.2), SHEETS),
        ],
        BuildingKind::Tailor => vec![
            part((-2.6, 2.6), (0.1, 3.0), (-2.5, -1.1), BLUE),
            part((-2.6, 2.6), (2.6, 3.0), (-1.1, 1.1), BLUE),
            part((-2.9, 2.9), (3.0, 3.1), (-2.6, 2.4), SHEETS),
        ],
        BuildingKind::Embroiderer => vec![
            part((-1.8, 1.8), (0.3, 2.6), (-1.8, -0.8), PLANKS),
            part((-2.1, 2.1), (2.6, 2.7), (-1.9, 1.7), SHEETS),
        ],
        BuildingKind::LaneHouse => vec![
            part((-2.7, 2.7), (0.1, 2.6), (-3.0, 2.7), EARTH),
            part((-2.9, 2.9), (2.6, 3.0), (-2.4, 2.2), SHEETS),
            part((-2.9, 2.9), (3.0, 3.4), (-1.2, 1.0), SHEETS),
        ],
        BuildingKind::PassageHouse => vec![
            part((-4.2, -0.3), (0.1, 2.9), (-2.8, 2.6), OCHRE),
            part((2.2, 4.2), (0.1, 2.9), (-2.8, 2.6), ROSE),
            part((-4.4, 4.4), (2.9, 3.3), (-2.2, 2.0), SHEETS),
            part((-4.4, 4.4), (3.3, 3.8), (-1.0, 0.8), SHEETS),
        ],
        BuildingKind::BalconyHouse => vec![
            part((-2.7, 1.8), (0.1, 5.6), (-3.2, 2.4), WASHED_GREEN),
            part((-2.7, 1.8), (2.95, 3.1), (2.4, 3.4), SHADE),
            part((-2.8, 2.0), (5.6, 5.8), (-3.4, 2.8), SHEETS),
        ],
        _ => Vec::new(),
    }
}
