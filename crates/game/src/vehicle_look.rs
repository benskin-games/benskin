//! What each vehicle beside the roads looks like: its files, and the boxes that stand in for it
//! from far.

use benskin_sim::map::VehicleKind;
use bevy::prelude::*;

/// The files of its model: the whole one, and a light copy that shows the same texture.
pub(crate) fn models(kind: VehicleKind) -> [&'static str; 2] {
    match kind {
        VehicleKind::Taxi => ["prop-taxi", "prop-taxi-light"],
        VehicleKind::Car => ["prop-car", "prop-car-light"],
        VehicleKind::Suv => ["prop-suv", "prop-suv-light"],
        VehicleKind::Minibus => ["prop-minibus", "prop-minibus-light"],
        VehicleKind::Truck => ["prop-truck", "prop-truck-light"],
        VehicleKind::Bus => ["prop-bus", "prop-bus-light"],
        VehicleKind::Hatchback => ["prop-hatchback", "prop-hatchback-light"],
        VehicleKind::Pickup => ["prop-pickup", "prop-pickup-light"],
        VehicleKind::StationWagon => ["prop-station-wagon", "prop-station-wagon-light"],
        VehicleKind::Tricycle => ["prop-tricycle", "prop-tricycle-light"],
        VehicleKind::DumpTruck => ["prop-dump-truck", "prop-dump-truck-light"],
        VehicleKind::Tanker => ["prop-tanker", "prop-tanker-light"],
    }
}

/// The most triangles that its light copy takes, and its boxes.
pub(crate) fn most_from_afar(kind: VehicleKind) -> [usize; 2] {
    match kind {
        VehicleKind::Truck => [800, 30],
        VehicleKind::Tanker => [720, 30],
        VehicleKind::Tricycle | VehicleKind::DumpTruck => [700, 30],
        VehicleKind::Bus => [650, 20],
        VehicleKind::Pickup | VehicleKind::StationWagon => [600, 20],
        VehicleKind::Taxi
        | VehicleKind::Car
        | VehicleKind::Suv
        | VehicleKind::Minibus
        | VehicleKind::Hatchback => [500, 20],
    }
}

/// The body of a vehicle and its cabin, or its load. They lie inside the parts of the model.
pub(crate) fn frame(kind: VehicleKind) -> Vec<(Vec3, Vec3, Option<Color>)> {
    const YELLOW: Color = Color::srgb_u8(0xe9, 0xae, 0x1e);
    const GREY: Color = Color::srgb_u8(0x8d, 0x90, 0x88);
    const BLACK: Color = Color::srgb_u8(0x2b, 0x2d, 0x33);
    const PALE: Color = Color::srgb_u8(0xd8, 0xcd, 0xb6);
    const BEIGE: Color = Color::srgb_u8(0x8f, 0x84, 0x70);
    const COVER: Color = Color::srgb_u8(0x7e, 0x85, 0x78);
    const GLASS: Color = Color::srgb_u8(0x45, 0x55, 0x60);
    const RED: Color = Color::srgb_u8(0xa9, 0x39, 0x2d);
    const BLUE: Color = Color::srgb_u8(0x38, 0x52, 0x73);
    const IVORY: Color = Color::srgb_u8(0xce, 0xb7, 0x99);
    const RUST: Color = Color::srgb_u8(0x8e, 0x29, 0x1c);
    const ORANGE: Color = Color::srgb_u8(0xeb, 0xa6, 0x42);
    const SKIP: Color = Color::srgb_u8(0x8b, 0x8c, 0x8c);
    // From its rear to its front, half its width, and from its lowest to its highest point.
    let part = |(rear, front): (f32, f32), half: f32, (low, high): (f32, f32), color| {
        let middle = Vec3::new(0.0, low.midpoint(high), rear.midpoint(front));
        (middle, Vec3::new(2.0 * half, high - low, front - rear), Some(color))
    };
    match kind {
        VehicleKind::Taxi => vec![
            part((-1.95, 1.8), 0.66, (0.28, 0.67), YELLOW),
            part((-1.15, 0.3), 0.52, (0.67, 1.1), GLASS),
        ],
        VehicleKind::Car => vec![
            part((-1.95, 1.8), 0.7, (0.28, 0.76), GREY),
            part((-1.15, 0.3), 0.55, (0.76, 1.18), GLASS),
        ],
        VehicleKind::Suv => vec![
            part((-1.95, 1.9), 0.75, (0.35, 1.03), BLACK),
            part((-1.9, 0.5), 0.64, (1.03, 1.44), GLASS),
        ],
        VehicleKind::Minibus => vec![
            part((-2.1, 1.95), 0.85, (0.42, 1.25), PALE),
            part((-2.05, 1.4), 0.75, (1.25, 1.88), PALE),
        ],
        VehicleKind::Truck => vec![
            part((-3.2, 2.9), 0.44, (0.65, 1.15), BEIGE),
            part((0.9, 1.6), 0.82, (0.8, 2.25), BEIGE),
            part((-3.3, 0.45), 1.05, (1.15, 2.76), COVER),
        ],
        VehicleKind::Bus => vec![
            part((-5.0, 5.0), 1.1, (0.7, 1.7), PALE),
            part((-5.0, 4.8), 1.05, (1.7, 3.2), GLASS),
        ],
        VehicleKind::Hatchback => vec![
            part((-1.7, 1.6), 0.74, (0.28, 0.88), RED),
            part((-1.45, 0.25), 0.6, (0.88, 1.24), GLASS),
        ],
        VehicleKind::Pickup => vec![
            part((-2.3, 2.1), 0.84, (0.6, 1.18), BLUE),
            part((-0.1, 0.65), 0.74, (1.18, 1.68), GLASS),
        ],
        VehicleKind::StationWagon => vec![
            part((-2.1, 2.05), 0.8, (0.3, 0.9), IVORY),
            part((-2.0, 0.5), 0.66, (0.9, 1.3), GLASS),
        ],
        // The bike in front of its load is too thin to show from far.
        VehicleKind::Tricycle => vec![
            part((-1.55, -0.3), 0.58, (0.6, 1.05), RUST),
            part((-0.3, 1.2), 0.1, (0.35, 0.85), BLACK),
        ],
        VehicleKind::DumpTruck => vec![
            part((-3.2, 3.0), 0.55, (0.65, 1.3), BLACK),
            part((1.6, 2.9), 1.1, (1.2, 2.8), ORANGE),
            part((-3.2, 0.8), 1.25, (1.6, 2.6), SKIP),
        ],
        VehicleKind::Tanker => vec![
            part((-3.4, 3.7), 0.5, (0.6, 1.4), BLACK),
            part((2.3, 3.6), 1.05, (0.8, 2.65), PALE),
            part((-3.7, 1.9), 1.0, (1.4, 2.6), PALE),
        ],
    }
}
