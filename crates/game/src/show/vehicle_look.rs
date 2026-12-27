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
        VehicleKind::SandTricycle => ["prop-tricycle-sand", "prop-tricycle-sand-light"],
        VehicleKind::GoodsTricycle => ["prop-tricycle-goods", "prop-tricycle-goods-light"],
        VehicleKind::Keke => ["prop-keke", "prop-keke-light"],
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
        VehicleKind::SandTricycle => "prop-tricycle-sand-fine",
        VehicleKind::GoodsTricycle => "prop-tricycle-goods-fine",
        VehicleKind::Keke => "prop-keke-fine",
        VehicleKind::DumpTruck => "prop-dump-truck-fine",
        VehicleKind::Tanker => "prop-tanker-fine",
    }
}

/// The most triangles that its light copy takes, and its boxes.
pub(crate) fn most_from_afar(kind: VehicleKind) -> [usize; 2] {
    match kind {
        VehicleKind::Truck => [1_000, 36],
        VehicleKind::Tanker | VehicleKind::DumpTruck => [800, 24],
        VehicleKind::Tricycle | VehicleKind::SandTricycle => [550, 24],
        VehicleKind::GoodsTricycle => [910, 24],
        VehicleKind::Keke => [1_070, 36],
        VehicleKind::Bus => [670, 36],
        VehicleKind::StationWagon => [870, 36],
        VehicleKind::Minibus => [650, 36],
        VehicleKind::Taxi
        | VehicleKind::Car
        | VehicleKind::Suv
        | VehicleKind::Hatchback
        | VehicleKind::Pickup => [785, 36],
    }
}

/// The body of a vehicle and its cabin, or its load. They show up close too, so they lie inside the
/// model: the long one is narrow enough for the wheels, and the wide one lies between the axles.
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
    const SAND: Color = Color::srgb_u8(0xd9, 0xba, 0x86);
    const SKIP: Color = Color::srgb_u8(0x7c, 0x80, 0x84);
    // From its rear to its front, half its width, and from its lowest to its highest point.
    let part = |(rear, front): (f32, f32), half: f32, (low, high): (f32, f32), color| {
        let middle = Vec3::new(0.0, low.midpoint(high), rear.midpoint(front));
        (middle, Vec3::new(2.0 * half, high - low, front - rear), Some(color))
    };
    match kind {
        VehicleKind::Taxi => vec![
            part((-1.95, 1.75), 0.5, (0.3, 0.68), YELLOW),
            part((-0.9, 0.92), 0.76, (0.3, 0.76), YELLOW),
            part((-1.05, 0.25), 0.5, (0.76, 1.16), GLASS),
        ],
        VehicleKind::Car => vec![
            part((-1.95, 1.75), 0.5, (0.3, 0.68), GREY),
            part((-0.9, 0.92), 0.76, (0.3, 0.76), GREY),
            part((-1.05, 0.25), 0.5, (0.76, 1.16), GLASS),
        ],
        VehicleKind::Suv => vec![
            part((-2.0, 1.95), 0.52, (0.46, 0.94), BLACK),
            part((-0.75, 0.98), 0.78, (0.46, 0.96), BLACK),
            part((-1.85, 0.4), 0.6, (0.96, 1.46), GLASS),
        ],
        VehicleKind::Minibus => vec![
            part((-1.9, 1.75), 0.52, (0.36, 1.05), PALE),
            part((-0.8, 0.82), 0.74, (0.36, 1.05), PALE),
            part((-1.9, 1.15), 0.56, (1.1, 1.7), GLASS),
        ],
        VehicleKind::Truck => vec![
            part((0.9, 2.8), 0.36, (0.9, 1.3), BEIGE),
            part((0.95, 1.45), 0.66, (0.9, 1.98), BEIGE),
            part((-3.3, 0.35), 0.97, (1.04, 2.62), COVER),
        ],
        VehicleKind::Bus => vec![
            part((-4.85, 4.85), 0.95, (1.34, 1.6), PALE),
            part((-1.5, 2.25), 0.95, (0.78, 1.34), PALE),
            part((-4.85, 4.7), 0.95, (1.6, 3.1), GLASS),
        ],
        VehicleKind::Hatchback => vec![
            part((-1.55, 1.45), 0.5, (0.3, 0.7), RED),
            part((-0.84, 0.76), 0.71, (0.3, 0.7), RED),
            part((-1.3, 0.15), 0.54, (0.72, 1.18), GLASS),
        ],
        VehicleKind::Pickup => vec![
            part((-2.2, 2.0), 0.5, (0.58, 0.75), BLUE),
            part((-0.42, 1.85), 0.5, (0.75, 0.98), BLUE),
            part((-0.38, 0.38), 0.52, (0.98, 1.5), GLASS),
        ],
        VehicleKind::StationWagon => vec![
            part((-2.05, 1.85), 0.5, (0.36, 0.74), IVORY),
            part((-0.82, 1.16), 0.76, (0.36, 0.78), IVORY),
            part((-1.75, 0.3), 0.55, (0.78, 1.22), GLASS),
        ],
        // The bike in front of its load is too thin to show from far.
        VehicleKind::Tricycle => vec![part((-1.6, -0.1), 0.58, (0.64, 0.7), RUST)],
        VehicleKind::SandTricycle => vec![
            part((-1.6, -0.1), 0.58, (0.64, 0.7), BLUE),
            part((-1.3, -0.35), 0.3, (0.7, 1.05), SAND),
        ],
        VehicleKind::GoodsTricycle => vec![
            part((-1.6, -0.1), 0.58, (0.64, 0.7), BLUE),
            part((-1.0, -0.35), 0.3, (0.7, 1.05), PALE),
        ],
        VehicleKind::Keke => vec![
            // One sees through its doors, so nothing stands in for what is between them.
            part((-1.05, -0.62), 0.38, (0.43, 0.6), YELLOW),
            part((-1.1, -0.85), 0.45, (0.85, 1.45), BLACK),
            part((-1.0, 0.2), 0.45, (1.55, 1.65), BLACK),
        ],
        VehicleKind::DumpTruck => vec![
            part((1.65, 3.05), 0.9, (1.28, 2.44), ORANGE),
            part((-3.1, 0.85), 1.16, (1.29, 2.0), SKIP),
        ],
        VehicleKind::Tanker => vec![
            part((2.42, 3.7), 0.9, (1.13, 2.2), PALE),
            part((-3.65, 1.75), 0.78, (1.32, 2.4), PALE),
        ],
    }
}
