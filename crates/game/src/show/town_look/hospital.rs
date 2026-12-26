//! The models of the hospital and of the schools. A texture gives their colours, so their light
//! copies look worn too.

use benskin_sim::{map::BuildingKind, quality::Level};
use bevy::prelude::*;

use super::Reach;

/// The most triangles of a light copy, and of the boxes that stand in from far.
pub(super) const MOST: [usize; 2] = [3_000, 84];

/// The model and its light copy.
pub(super) fn models(kind: BuildingKind) -> Option<[&'static str; 2]> {
    Some(match kind {
        BuildingKind::Hospital => ["building-hospital", "building-hospital-light"],
        BuildingKind::Emergency => {
            ["building-hospital-emergency", "building-hospital-emergency-simple"]
        }
        BuildingKind::Ward => ["building-hospital-ward", "building-hospital-ward-simple"],
        BuildingKind::Walkway => ["building-hospital-walkway", "building-hospital-walkway-simple"],
        BuildingKind::HospitalGate => ["building-hospital-gate", "building-hospital-gate-simple"],
        BuildingKind::Pharmacy => ["building-pharmacy", "building-pharmacy-simple"],
        BuildingKind::Lycee => ["building-lycee", "building-lycee-light"],
        BuildingKind::Classrooms => ["building-classrooms", "building-classrooms-simple"],
        BuildingKind::LyceeGate => ["building-lycee-gate", "building-lycee-gate-simple"],
        BuildingKind::FlagMast => ["prop-flag-mast", "prop-flag-mast-simple"],
        BuildingKind::SchoolBell => ["prop-school-bell", "prop-school-bell-simple"],
        BuildingKind::Stretcher => ["prop-stretcher", "prop-stretcher-simple"],
        _ => return None,
    })
}

/// From how far each look shows. The light copy keeps the texture, so a light level never needs more.
pub(super) fn reach(kind: BuildingKind, level: Level) -> Reach {
    use BuildingKind::{Classrooms, FlagMast, Pharmacy, SchoolBell, Stretcher, Walkway, Ward};
    let is_small = matches!(kind, FlagMast | SchoolBell | Stretcher);
    // A light level shows many triangles on the street of the hospital. These are low, and mostly
    // behind something else.
    let is_low = is_small || matches!(kind, Ward | Walkway | Pharmacy | Classrooms);
    let (whole, middle) = match level {
        Level::Least => (0.1, if is_low { 26.0 } else { 45.0 }),
        Level::Light => (0.2, if is_low { 30.0 } else { 50.0 }),
        Level::Medium if is_small => (25.0, 110.0),
        Level::Medium => (40.0, 180.0),
        Level::Strong if is_small => (60.0, 250.0),
        Level::Strong => (110.0, 440.0),
        Level::Full if is_small => (120.0, 500.0),
        Level::Full => (250.0, 880.0),
    };
    Reach { whole, middle }
}

/// The walls and the roofs, as boxes inside those of the model. They are always there, so each one
/// stays behind what the model shows: a gallery is open, and its box ends at the wall behind it.
pub(super) fn frame(kind: BuildingKind) -> Vec<(Vec3, Vec3, Option<Color>)> {
    const WALL: Color = Color::srgb_u8(0x94, 0x93, 0x8c);
    const SHADE: Color = Color::srgb_u8(0x66, 0x68, 0x66);
    const ROOF: Color = Color::srgb_u8(0x8a, 0x70, 0x64);
    const OCHRE: Color = Color::srgb_u8(0x8c, 0x74, 0x5a);
    const TIN: Color = Color::srgb_u8(0x78, 0x5e, 0x4a);
    const BLUE: Color = Color::srgb_u8(0x3c, 0x5a, 0x78);
    const YELLOW: Color = Color::srgb_u8(0xb4, 0x96, 0x46);
    // Between two corners: `x`, up, and `z`.
    let part = |low: [f32; 3], high: [f32; 3], color| {
        let (low, high) = (Vec3::from(low), Vec3::from(high));
        ((low + high) / 2.0, high - low, Some(color))
    };
    match kind {
        BuildingKind::Hospital => {
            // The back wall of the galleries, and the edge of each floor in front of it.
            let mut parts = vec![part([-18.9, 0.0, -7.3], [18.9, 14.3, 1.8], SHADE)];
            parts.extend(
                [(3.7, 4.6), (7.1, 8.0), (10.5, 11.4), (13.9, 14.35)]
                    .map(|(low, high)| part([-18.9, low, 1.5], [18.9, high, 3.7], WALL)),
            );
            // The tower, and the canopy.
            parts.push(part([-3.8, 0.0, 1.0], [3.8, 17.9, 4.25], WALL));
            parts.push(part([-4.6, 3.6, 4.4], [4.6, 3.85, 9.8], BLUE));
            parts
        }
        BuildingKind::Emergency => vec![
            part([-8.9, 0.0, -7.7], [8.9, 4.2, 0.5], WALL),
            part([-6.3, 3.8, 0.5], [6.3, 4.1, 8.0], WALL),
        ],
        BuildingKind::Ward => vec![
            part([-10.9, 0.0, -5.2], [10.9, 3.1, 3.1], WALL),
            part([-8.85, 3.1, -1.95], [8.85, 5.4, 1.75], ROOF),
        ],
        BuildingKind::Walkway => vec![part([-2.2, 2.6, -1.1], [2.2, 2.78, 1.1], ROOF)],
        BuildingKind::HospitalGate => vec![
            part([-5.0, 5.2, -0.25], [5.0, 6.5, 0.25], BLUE),
            part([7.1, 0.0, -1.3], [9.9, 2.9, 1.2], WALL),
            // The two posts, and the wall on both sides.
            part([-4.55, 0.0, -0.35], [-3.85, 5.2, 0.45], WALL),
            part([3.85, 0.0, -0.35], [4.55, 5.2, 0.45], WALL),
            part([-14.2, 0.0, -0.04], [-4.5, 2.2, 0.13], WALL),
            part([9.8, 0.0, -0.04], [14.2, 2.2, 0.13], WALL),
        ],
        BuildingKind::Pharmacy => vec![part([-4.5, 0.0, -4.6], [4.5, 3.8, 3.0], WALL)],
        BuildingKind::Lycee => vec![
            part([-19.4, 0.0, -5.3], [16.4, 7.4, 3.1], OCHRE),
            part([-18.6, 7.4, -2.9], [18.0, 8.7, 2.0], TIN),
        ],
        BuildingKind::Classrooms => vec![
            part([-12.5, 0.0, -4.4], [12.5, 3.1, 2.7], OCHRE),
            part([-12.5, 3.1, -1.4], [12.5, 3.78, 1.25], TIN),
        ],
        BuildingKind::LyceeGate => {
            let pencil = |x: f32| part([x - 0.35, 0.0, -1.3], [x + 0.35, 6.0, -0.6], YELLOW);
            let wall = |from: f32, to: f32| part([from, 0.0, -1.04], [to, 2.2, -0.88], OCHRE);
            vec![pencil(-3.1), pencil(3.1), wall(-11.0, -3.4), wall(3.4, 11.0)]
        }
        BuildingKind::FlagMast => {
            vec![part([-0.04, 0.4, -0.04], [0.04, 7.4, 0.04], WALL)]
        }
        BuildingKind::SchoolBell => vec![part([-0.4, 1.2, -0.05], [0.4, 1.9, 0.05], SHADE)],
        BuildingKind::Stretcher => vec![part([-0.9, 0.5, -0.25], [0.9, 0.8, 0.25], WALL)],
        _ => Vec::new(),
    }
}
