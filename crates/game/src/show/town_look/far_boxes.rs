//! The plain boxes that show a thing from far when its model has many gaps.

use benskin_sim::map::BuildingKind;
use bevy::prelude::*;

use super::{Look, campus, cattle, hill, hospital, port, quarry, scrap, statues, village};
use crate::{goods_look, landmark_look, ministry_look, mosque_look, vehicle_look, village_look};

impl Look {
    /// The boxes that stand in for its largest parts from far: their middles, their sizes, and
    /// their colours when they have not that of the model. A frame that a rider sees through needs
    /// them, for its floors would float without posts. So does a vehicle, whose body is one part.
    pub(crate) fn frame(self) -> Vec<(Vec3, Vec3, Option<Color>)> {
        match self {
            Self::Building(BuildingKind::Unfinished, 0) => unfinished(),
            Self::Building(
                kind @ (BuildingKind::RiderMonument | BuildingKind::DrumMonument),
                _,
            ) => statues::boxes(kind),
            Self::Building(BuildingKind::PowerStation, _) => power_station(),
            Self::Building(BuildingKind::Faculty, _) => campus::faculty(),
            Self::Building(BuildingKind::CampusGate, _) => campus::gate(),
            Self::Building(BuildingKind::Scrapyard, _) => scrapyard(),
            Self::Building(kind, _) if landmark_look::models(kind).is_some() => {
                landmark_look::frame(kind)
            }
            _ if self.is_spread_goods() => goods_look::frame(&self.parts()),
            Self::Building(BuildingKind::HillHouse, edition) => hill::house(edition),
            Self::Building(BuildingKind::HillMast, _) => hill::mast(),
            Self::Building(BuildingKind::HillShed, _) => hill::market_shed(),
            Self::Vehicle(kind) => vehicle_look::frame(kind),
            Self::Building(kind, _) if cattle::most_from_afar(kind).is_some() => {
                cattle::frame(kind)
            }
            Self::Building(kind, _) if kind.is_of_a_quarry() => quarry::frame(kind),
            Self::Building(kind, _) if hospital::models(kind).is_some() => hospital::frame(kind),
            Self::Building(..) if scrap::models(self).is_some() => scrap::frame(self),
            Self::Building(..) | Self::Quay(_) if port::models(self).is_some() => port::frame(self),
            Self::Building(BuildingKind::EarthHouse | BuildingKind::OpenHut, _) => {
                village_look::frame(self)
            }
            Self::Building(kind, _) if mosque_look::models(kind).is_some() => {
                mosque_look::frame(kind)
            }
            Self::Building(kind, edition) if village::models(self).is_none() => {
                ministry_look::frame(kind, edition)
            }
            _ => village::frame(self),
        }
    }
}

/// The floors, the posts, the walls and the tank of an unfinished house.
fn unfinished() -> Vec<(Vec3, Vec3, Option<Color>)> {
    // They lie inside the parts of the model, at the same places.
    let floors = [3.3, 6.5, 9.7].map(|y| (Vec3::new(0.0, y, 0.0), Vec3::new(10.9, 0.18, 8.8)));
    let posts = [(-4.8, 3.65), (-4.8, -3.95), (4.8, 3.65), (4.8, -3.95)]
        .map(|(x, z)| (Vec3::new(x, 4.9, z), Vec3::new(0.3, 9.6, 0.3)));
    let walls = (Vec3::new(0.0, 1.6, -3.82), Vec3::new(9.1, 2.7, 0.1));
    let tank = (Vec3::new(-0.7, 11.0, -2.35), Vec3::new(3.3, 2.3, 2.3));
    floors
        .into_iter()
        .chain(posts)
        .chain([walls, tank])
        .map(|(at, size)| (at, size, None))
        .collect()
}

/// The fence, the hut, the gate and the sign of the scrapyard. Those of the fence lie between the two
/// sides of its sheets, so that nobody in the yard sees them.
fn scrapyard() -> Vec<(Vec3, Vec3, Option<Color>)> {
    const SHEETS: Color = Color::srgb_u8(0x75, 0x52, 0x40);
    const HUT: Color = Color::srgb_u8(0x4f, 0x5c, 0x58);
    const IRON: Color = Color::srgb_u8(0x6b, 0x42, 0x30);
    const SIGN: Color = Color::srgb_u8(0xcf, 0xc4, 0xab);
    const THIN: f32 = 0.008;
    let fence =
        |x, z, wide, deep| (Vec3::new(x, 0.93, z), Vec3::new(wide, 1.74, deep), Some(SHEETS));
    let post = |x| (Vec3::new(x, 1.42, 3.457), Vec3::new(0.09, 2.8, 0.09), Some(IRON));
    vec![
        fence(0.0, -3.557, 8.96, THIN),
        fence(-4.514, -0.043, THIN, 6.88),
        fence(4.514, -0.043, THIN, 6.88),
        fence(-3.56, 3.471, 1.84, THIN),
        fence(3.56, 3.471, 1.84, THIN),
        (Vec3::new(-2.82, 1.16, -2.293), Vec3::new(2.04, 2.04, 1.54), Some(HUT)),
        post(-2.62),
        post(2.62),
        (Vec3::new(0.0, 2.8, 3.457), Vec3::new(5.3, 0.08, 0.06), Some(IRON)),
        (Vec3::new(0.0, 3.17, 3.457), Vec3::new(2.2, 0.5, 0.02), Some(SIGN)),
    ]
}

/// The hall under its roof, the office, and the two towers of pipes that one knows it by from far.
fn power_station() -> Vec<(Vec3, Vec3, Option<Color>)> {
    const SHEETS: Color = Color::srgb_u8(0xa1, 0xaa, 0xae);
    const ROOF: Color = Color::srgb_u8(0x97, 0x9f, 0xa2);
    const CREAM: Color = Color::srgb_u8(0xe7, 0xdc, 0xc6);
    const PIPES: Color = Color::srgb_u8(0x6d, 0x2a, 0x1c);
    // They lie inside the parts of the model, at the same places.
    let tower = |x| (Vec3::new(x, 14.0, 6.2), Vec3::new(1.5, 27.6, 1.5), Some(PIPES));
    vec![
        (Vec3::new(0.0, 4.1, -4.1), Vec3::new(25.8, 7.8, 10.4), Some(SHEETS)),
        (Vec3::new(0.0, 8.6, -4.1), Vec3::new(25.8, 1.2, 8.0), Some(ROOF)),
        (Vec3::new(0.0, 10.2, -4.1), Vec3::new(20.8, 1.6, 1.3), Some(ROOF)),
        (Vec3::new(0.0, 1.7, 7.3), Vec3::new(6.0, 3.1, 3.6), Some(CREAM)),
        tower(-6.4),
        tower(6.4),
    ]
}
