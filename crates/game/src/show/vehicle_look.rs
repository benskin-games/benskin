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

/// The file with all its small parts, for who stands beside it. It shows the same texture too.
pub(crate) fn fine_model(kind: VehicleKind) -> &'static str {
    match kind {
        VehicleKind::Taxi => "prop-taxi-fine",
        VehicleKind::Car => "prop-car-fine",
        VehicleKind::Suv => "prop-suv-fine",
        VehicleKind::Minibus => "prop-minibus-fine",
        VehicleKind::Truck => "prop-truck-fine",
        VehicleKind::Bus => "prop-bus-fine",
        VehicleKind::Hatchback => "prop-hatchback-fine",
        VehicleKind::Pickup => "prop-pickup-fine",
        VehicleKind::StationWagon => "prop-station-wagon-fine",
        VehicleKind::Tricycle => "prop-tricycle-fine",
        VehicleKind::DumpTruck => "prop-dump-truck-fine",
        VehicleKind::Tanker => "prop-tanker-fine",
    }
}

/// The most triangles that its light copy takes, and its boxes.
pub(crate) fn most_from_afar(kind: VehicleKind) -> [usize; 2] {
    match kind {
        VehicleKind::Truck => [1_000, 30],
        VehicleKind::Tanker | VehicleKind::DumpTruck => [800, 30],
        VehicleKind::Tricycle => [460, 30],
        VehicleKind::Bus => [670, 20],
        VehicleKind::StationWagon => [870, 20],
        VehicleKind::Minibus => [650, 20],
        VehicleKind::Taxi
        | VehicleKind::Car
        | VehicleKind::Suv
        | VehicleKind::Hatchback
        | VehicleKind::Pickup => [785, 20],
    }
}

/// The body of a vehicle and its cabin, or its load. They lie inside the parts of the model.
pub(crate) fn frame(kind: VehicleKind) -> Vec<(Vec3, Vec3, Option<Color>)> {
    const YELLOW: Color = Color::srgb_u8(0xe5, 0xb6, 0x37);
    const GREY: Color = Color::srgb_u8(0x93, 0x98, 0x99);
    const BLACK: Color = Color::srgb_u8(0x37, 0x37, 0x3b);
    const PALE: Color = Color::srgb_u8(0xea, 0xde, 0xc8);
    const BEIGE: Color = Color::srgb_u8(0x81, 0x86, 0x79);
    const COVER: Color = Color::srgb_u8(0x80, 0x86, 0x79);
    const GLASS: Color = Color::srgb_u8(0x45, 0x55, 0x60);
    const RED: Color = Color::srgb_u8(0xc5, 0x40, 0x33);
    const BLUE: Color = Color::srgb_u8(0x3d, 0x67, 0xa3);
    const IVORY: Color = Color::srgb_u8(0xeb, 0xdf, 0xc9);
    const RUST: Color = Color::srgb_u8(0xc6, 0x3b, 0x2f);
    const ORANGE: Color = Color::srgb_u8(0xdd, 0x9a, 0x2e);
    const SKIP: Color = Color::srgb_u8(0x7c, 0x80, 0x84);
    // From its rear to its front, half its width, and from its lowest to its highest point.
    let part = |(rear, front): (f32, f32), half: f32, (low, high): (f32, f32), color| {
        let middle = Vec3::new(0.0, low.midpoint(high), rear.midpoint(front));
        (middle, Vec3::new(2.0 * half, high - low, front - rear), Some(color))
    };
    match kind {
        VehicleKind::Taxi => vec![
            part((-1.95, 1.9), 0.72, (0.28, 0.72), YELLOW),
            part((-1.15, 0.3), 0.55, (0.72, 1.18), GLASS),
        ],
        VehicleKind::Car => vec![
            part((-1.95, 1.9), 0.72, (0.28, 0.72), GREY),
            part((-1.15, 0.3), 0.55, (0.72, 1.18), GLASS),
        ],
        VehicleKind::Suv => vec![
            part((-2.0, 2.05), 0.7, (0.42, 0.98), BLACK),
            part((-1.9, 0.5), 0.64, (0.98, 1.48), GLASS),
        ],
        VehicleKind::Minibus => vec![
            part((-1.95, 1.9), 0.74, (0.32, 1.1), PALE),
            part((-1.95, 1.4), 0.68, (1.1, 1.72), PALE),
        ],
        VehicleKind::Truck => vec![
            part((0.9, 2.9), 0.45, (0.87, 1.36), BEIGE),
            part((0.9, 1.6), 0.8, (0.87, 2.06), BEIGE),
            part((-3.3, 0.4), 1.05, (0.92, 2.8), COVER),
        ],
        VehicleKind::Bus => vec![
            part((-5.0, 4.95), 1.05, (0.7, 1.7), PALE),
            part((-5.0, 4.8), 1.05, (1.7, 3.2), GLASS),
        ],
        VehicleKind::Hatchback => vec![
            part((-1.6, 1.55), 0.7, (0.28, 0.74), RED),
            part((-1.4, 0.25), 0.6, (0.74, 1.22), GLASS),
        ],
        VehicleKind::Pickup => vec![
            part((-2.3, 2.1), 0.72, (0.56, 1.02), BLUE),
            part((-0.4, 0.45), 0.55, (1.02, 1.56), GLASS),
        ],
        VehicleKind::StationWagon => vec![
            part((-2.1, 2.05), 0.72, (0.34, 0.8), IVORY),
            part((-1.85, 0.4), 0.62, (0.8, 1.26), GLASS),
        ],
        // The bike in front of its load is too thin to show from far.
        VehicleKind::Tricycle => vec![part((-1.6, -0.1), 0.58, (0.64, 0.7), RUST)],
        VehicleKind::DumpTruck => vec![
            part((1.6, 3.15), 0.95, (0.88, 2.5), ORANGE),
            part((-3.1, 0.9), 1.2, (1.15, 2.0), SKIP),
        ],
        VehicleKind::Tanker => vec![
            part((2.35, 3.8), 0.95, (0.85, 2.25), PALE),
            part((-3.7, 1.8), 0.8, (1.2, 2.45), PALE),
        ],
    }
}
