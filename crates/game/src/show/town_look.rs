//! Which models each thing of the town is made of, and from how far each of its looks shows.
//! `assets/models/SOURCES.txt` says where the models come from.

use std::f32::consts::FRAC_PI_2;

use benskin_sim::{
    clutter::Clutter,
    map::{BuildingKind, Crop, ObjectKind, VehicleKind},
    market::Pitch,
    quality::Platform,
};
use bevy::prelude::*;

use crate::{
    goods_look, lamps, landmark_look, ministry_look, parts, vehicle_look, village_look, wares,
};

mod bridges;
mod campus;
mod clutter;
mod dress;
mod floor;
mod glow;
mod hill;
mod light;
mod models;
mod objects;
mod statues;
mod trees;

pub use bridges::BridgeLook;
pub(crate) use dress::dress_of;
use models::unfinished;
pub use trees::Tree;

/// Everything that may stand in the town. The number tells apart those of one kind.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Look {
    /// A building, or goods as large as a box.
    Building(BuildingKind, u8),
    /// A tree, a pole or a sign.
    Object(ObjectKind),
    /// One of the kinds of trees.
    Tree(Tree),
    /// What people keep beside their house.
    Beside(Clutter),
    /// A vehicle that stands beside the road.
    Vehicle(VehicleKind),
    /// A part of a stall or of goods that a bike hit, by the name of its model.
    Ware(&'static str),
    /// A street lamp, without its light.
    Lamp,
    /// A bridge.
    Bridge(BridgeLook),
    /// Where the driver deposits money.
    Kiosk,
    /// Where the driver repairs the bike.
    Workshop,
}

/// Something that a look is made of.
pub(crate) enum Part {
    /// A model by its file name, without `.glb`.
    Model(&'static str, Transform),
    /// A plain box: its middle, its size and its colour.
    Plain(Vec3, Vec3, Color),
}

/// A model that wears a texture, and where it stands in its look.
pub(crate) struct Worn {
    /// The whole one, and a light copy that shows the same texture.
    pub(crate) files: [&'static str; 2],
    pub(crate) place: Transform,
}

/// From how far each look shows, in metres.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Reach {
    /// Up to here, the whole model.
    pub(crate) whole: f32,
    /// Up to here, its main parts. Farther away, only the largest ones.
    pub(crate) middle: f32,
}

impl Look {
    /// The way through its door: how far each corner is to the right of the middle of the front, and
    /// how far behind the front, in metres. At the last corner nobody sees a person any more. Empty
    /// when nobody can go inside.
    pub(crate) fn door(self) -> &'static [(f32, f32)] {
        let Self::Building(kind, edition) = self else { return &[] };
        // Most doors are behind a veranda, and hide someone 2.5 m behind the front.
        match (kind, edition) {
            (BuildingKind::House, 0) => &[(0.6, 2.5)],
            (BuildingKind::House, 1) => &[(-0.4, 2.5)],
            (BuildingKind::House, 2) => &[(0.0, 2.5)],
            (BuildingKind::House, 3) => &[(-1.65, 2.5)],
            (BuildingKind::House, _) => &[(-1.95, 2.5)],
            // Through the gate and the yard, into the house.
            (BuildingKind::Villa, _) => &[(0.0, 6.5)],
            // Around the crate of fruit. The other shops sell over a counter, or a bench stands in
            // front of their door.
            (BuildingKind::Shop, 0) => &[(1.15, 1.08), (1.8, 1.08), (1.8, 2.5)],
            // Between the counter and the fridge.
            (BuildingKind::Bar, _) => &[(0.4, 4.2)],
            (BuildingKind::TwoStorey, 0) => &[(1.0, 2.5)],
            (BuildingKind::TwoStorey, 1) => &[(-0.85, 2.5)],
            (BuildingKind::TwoStorey, _) => &[(-1.6, 2.5)],
            (BuildingKind::TallBuilding | BuildingKind::Bank | BuildingKind::GlassOffice, _) => {
                &[(0.0, 2.5)]
            }
            // One of the two rooms in the middle: no tap and no washing in front of it.
            (BuildingKind::Rooms, 0) => &[(0.75, 2.6)],
            (BuildingKind::Rooms, _) => &[(1.21, 2.6)],
            // Behind the galleries.
            (BuildingKind::Faculty, _) => &[(3.92, 4.6)],
            (BuildingKind::LectureHall, 0) => &[(-0.6, 4.2)],
            (BuildingKind::LectureHall, _) => &[(0.0, 5.2)],
            (BuildingKind::StudentRooms, _) => &[(-1.4, 4.2)],
            (BuildingKind::MinistryTower, _) => &[(0.0, 5.0)],
            // The first one has high stairs, and nobody climbs them.
            (BuildingKind::MinistrySlab, 1..) => &[(0.0, 7.8)],
            // Through the gate and the yard.
            (BuildingKind::MinistryOffice, _) => &[(0.0, 10.4)],
            (BuildingKind::CouncilHall, _) => &[(0.0, 6.8)],
            (BuildingKind::EarthHouse, 0) => &[(-0.5, 2.5)],
            (BuildingKind::EarthHouse, _) => &[(0.78, 2.5)],
            // Under the arches.
            (BuildingKind::TradingHouse, _) => &[(0.0, 3.8)],
            (BuildingKind::HillHouse, _) => hill::door(edition),
            // Through the open gate, past the heap of scrap, into the hut at the back.
            (BuildingKind::Scrapyard, _) => &[(-0.9, 4.7), (-3.3, 5.3), (-3.3, 6.8)],
            // Through the doors below the glass.
            (BuildingKind::Cathedral, _) => &[(2.6, 9.0)],
            // Through the porch.
            (BuildingKind::RoundChurch, _) => &[(1.95, 7.2)],
            (BuildingKind::TownHall, _) => &[(0.0, 4.2)],
            // The middle one of its three ways in.
            (BuildingKind::CoveredMarket, _) => &[(-1.72, 3.2)],
            (
                BuildingKind::Shop
                | BuildingKind::Callbox
                | BuildingKind::Stall
                | BuildingKind::Kitchen
                | BuildingKind::Unfinished
                | BuildingKind::Goods
                | BuildingKind::Terrace
                | BuildingKind::Display
                | BuildingKind::PoliceHut
                | BuildingKind::Monument
                | BuildingKind::Veranda
                | BuildingKind::YardWall
                | BuildingKind::StiltHouse
                | BuildingKind::MarketHall
                | BuildingKind::StationGate
                | BuildingKind::WaterTower
                | BuildingKind::ChiefHall
                | BuildingKind::HillMast
                | BuildingKind::HillShed
                | BuildingKind::NoticeBoard
                | BuildingKind::CopyShop
                | BuildingKind::MushroomRoofs
                | BuildingKind::CampusGate
                | BuildingKind::MinistrySlab
                | BuildingKind::CarvedPoles
                | BuildingKind::RailwayStation
                | BuildingKind::GoodsShed
                | BuildingKind::MarketGate
                | BuildingKind::LeleMonument
                | BuildingKind::ParadeStand
                | BuildingKind::OldWagon
                | BuildingKind::StadiumStand
                | BuildingKind::StadiumTerrace
                | BuildingKind::StadiumGate
                | BuildingKind::StadiumWall
                | BuildingKind::Floodlight
                | BuildingKind::Goal
                | BuildingKind::MarketShed
                | BuildingKind::RiderMonument
                | BuildingKind::DrumMonument
                | BuildingKind::ZebuStatue
                | BuildingKind::CattlePen
                | BuildingKind::CattleShed
                | BuildingKind::CattleRamp
                | BuildingKind::CocoaDryer
                | BuildingKind::BananaShed
                | BuildingKind::FisherStatue
                | BuildingKind::RailwayStatue
                | BuildingKind::TraderStatue
                | BuildingKind::RunnerStatue
                | BuildingKind::OldBaobab
                | BuildingKind::KapokTree
                | BuildingKind::CocoaTree
                | BuildingKind::BananaTree
                | BuildingKind::OpenHut,
                _,
            ) => &[],
        }
    }

    /// How many looks each kind of building has.
    fn editions(kind: BuildingKind) -> u8 {
        match kind {
            BuildingKind::House => 5,
            BuildingKind::Goods => 7,
            BuildingKind::Villa | BuildingKind::Shop | BuildingKind::Display => 4,
            BuildingKind::TwoStorey | BuildingKind::Unfinished => 3,
            BuildingKind::HillHouse | BuildingKind::StadiumWall => 3,
            BuildingKind::Rooms | BuildingKind::TradingHouse | BuildingKind::StiltHouse => 2,
            BuildingKind::Terrace
            | BuildingKind::Stall
            | BuildingKind::LectureHall
            | BuildingKind::EarthHouse => 2,
            BuildingKind::MinistrySlab | BuildingKind::MinistryOffice => 2,
            _ => 1,
        }
    }

    /// The look of this building.
    #[must_use]
    pub fn of(kind: BuildingKind, edition: u8) -> Self {
        Self::Building(kind, edition % Self::editions(kind))
    }

    /// Every look.
    pub fn all() -> impl Iterator<Item = Self> {
        let buildings = BuildingKind::ALL
            .into_iter()
            .flat_map(|kind| (0..Self::editions(kind)).map(move |it| Self::Building(kind, it)));
        buildings
            .chain(ObjectKind::ALL.map(Self::Object))
            .chain([Crop::Tea, Crop::Coffee].map(|it| Self::Object(ObjectKind::Crop(it))))
            .chain(Tree::ALL.into_iter().chain([Tree::Kapok]).map(Self::Tree))
            .chain(Clutter::ALL.map(Self::Beside))
            .chain(VehicleKind::ALL.map(Self::Vehicle))
            .chain(wares::PARTS.map(Self::Ware))
            .chain(BridgeLook::ALL.map(Self::Bridge))
            .chain([Self::Lamp, Self::Kiosk, Self::Workshop])
    }

    /// Its size along `x`, up and along `z`. It shows as a plain box of this size when a model is
    /// missing.
    pub(crate) fn size(self) -> Vec3 {
        match self {
            Self::Building(kind, _) => {
                let (width, depth, height) = kind.size();
                Vec3::new(width, height, depth)
            }
            Self::Object(kind) => kind
                .trunk()
                .map_or(Vec3::ONE, |(half, _, height)| Vec3::new(2.0 * half, height, 0.3)),
            Self::Tree(tree) => Self::Object(tree.kind()).size(),
            Self::Beside(kind) => {
                let (width, depth, height) = kind.size();
                Vec3::new(width, height, depth)
            }
            Self::Vehicle(kind) => {
                let (length, width, height) = kind.size();
                Vec3::new(width, height, length)
            }
            Self::Ware(part) => wares::size_of(part),
            Self::Lamp => lamps::POLE,
            Self::Bridge(bridge) => bridge.size(),
            Self::Kiosk => crate::purse::KIOSK_SIZE,
            Self::Workshop => parts::WORKSHOP_SIZE.zyx(),
        }
    }

    /// The size of the box that it fills on a stage: a tree is much wider than its trunk.
    #[must_use]
    pub fn stands_on(self) -> Vec3 {
        let size = self.size();
        if self.is_plant() { size.max(Vec3::new(size.y * 0.7, 1.2, size.y * 0.7)) } else { size }
    }

    /// Where the middle of its ground is, seen from its origin.
    #[must_use]
    pub fn middle_of_its_box(self) -> Vec3 {
        match self {
            Self::Kiosk | Self::Workshop => Vec3::NEG_Y * self.size().y / 2.0,
            _ => Vec3::ZERO,
        }
    }

    /// Whether it is goods, a tree, a pole or a sign: `town.rs` lets them appear later.
    pub(crate) fn is_small(self) -> bool {
        (self.size().y < 2.0 && !matches!(self, Self::Bridge(_)))
            || matches!(self, Self::Object(_) | Self::Tree(_) | Self::Beside(_))
    }

    /// Whether it is what a trader spreads out under a parasol.
    pub(crate) fn is_goods(self) -> bool {
        matches!(self, Self::Building(BuildingKind::Goods, _) | Self::Beside(Clutter::Market(_)))
    }

    /// Whether it is a place where people buy, with its goods.
    fn sells(self) -> bool {
        use BuildingKind::{Bar, Callbox, Kitchen, Shop, Stall};
        matches!(self, Self::Building(Shop | Bar | Callbox | Kitchen | Stall, _))
    }

    /// Whether it grows. From far, plants show one by one: they have too many triangles to be seen
    /// together with the houses behind the player.
    pub fn is_plant(self) -> bool {
        use ObjectKind::{BananaPlant, Bush, LargeTree, Palm, SmallTree};
        matches!(
            self,
            Self::Tree(_)
                | Self::Object(ObjectKind::Crop(_))
                | Self::Object(LargeTree | SmallTree | Palm | BananaPlant | Bush)
                | Self::Beside(Clutter::Bougainvillea)
        )
    }

    /// Whether it is made of goods that wear the picture of the market.
    pub(crate) fn is_spread_goods(self) -> bool {
        use Pitch::{Cane, Harvest, Leaves, Medicine, Orchard, Smoked};
        match self {
            Self::Beside(Clutter::Market(pitch)) => {
                matches!(pitch, Leaves | Smoked | Medicine | Orchard | Cane | Harvest)
            }
            Self::Ware(part) => goods_look::of(part).is_some(),
            _ => false,
        }
    }

    /// Its models when a texture gives their colours, as for a vehicle or a ministry. They all wear the
    /// same one. Empty for a look with plain colours.
    pub(crate) fn textured(self) -> Vec<Worn> {
        let files = match self {
            Self::Vehicle(kind) => Some(vehicle_look::models(kind)),
            Self::Building(BuildingKind::Scrapyard, _) => {
                Some(["building-scrapyard", "building-scrapyard-simple"])
            }
            Self::Building(kind, edition) => ministry_look::models(kind, edition)
                .or_else(|| village_look::models(kind, edition))
                .or_else(|| landmark_look::models(kind)),
            _ => None,
        };
        let mut worn: Vec<Worn> =
            files.into_iter().map(|files| Worn { files, place: self.turned() }).collect();
        if self.is_spread_goods() {
            worn.extend(self.parts().into_iter().filter_map(|part| match part {
                Part::Model(name, place) => {
                    Some(Worn { files: goods_look::of(name)?.files, place })
                }
                Part::Plain(..) => None,
            }));
        }
        if Platform::of_this_build() == Platform::Phone {
            for it in &mut worn {
                it.files = on_a_phone(it.files);
            }
        }
        worn
    }

    /// Whether a texture gives its colours.
    pub(crate) fn is_textured(self) -> bool {
        !self.textured().is_empty()
    }

    /// Where the files of `textured` stand, seen from the middle of its ground. The front of a vehicle is
    /// at `-x` in its file, and that of anything else at `+z`.
    pub(crate) fn turned(self) -> Transform {
        match self {
            Self::Vehicle(_) => Transform::from_rotation(Quat::from_rotation_y(FRAC_PI_2)),
            Self::Building(kind, edition) => {
                Transform::from_xyz(0.0, 0.0, ministry_look::ahead(kind, edition))
            }
            _ => Transform::IDENTITY,
        }
    }

    /// The boxes that stand in for its largest parts from far: their middles, their sizes, and
    /// their colours when they have not that of the model. A frame that a rider sees through needs
    /// them, for its floors would float without posts. So does a vehicle, whose body is one part.
    pub(crate) fn frame(self) -> Vec<(Vec3, Vec3, Option<Color>)> {
        match self {
            Self::Building(BuildingKind::Unfinished, 0) => {
                unfinished().into_iter().map(|(at, size)| (at, size, None)).collect()
            }
            Self::Building(
                kind @ (BuildingKind::RiderMonument | BuildingKind::DrumMonument),
                _,
            ) => statues::boxes(kind),
            Self::Building(BuildingKind::Faculty, _) => campus::faculty(),
            Self::Building(BuildingKind::CampusGate, _) => campus::gate(),
            Self::Building(BuildingKind::Scrapyard, _) => models::scrapyard(),
            Self::Building(kind, _) if landmark_look::models(kind).is_some() => {
                landmark_look::frame(kind)
            }
            _ if self.is_spread_goods() => goods_look::frame(&self.parts()),
            Self::Building(BuildingKind::HillHouse, edition) => hill::house(edition),
            Self::Building(BuildingKind::HillMast, _) => hill::mast(),
            Self::Building(BuildingKind::HillShed, _) => hill::market_shed(),
            Self::Vehicle(kind) => vehicle_look::frame(kind),
            Self::Building(BuildingKind::EarthHouse | BuildingKind::OpenHut, _) => {
                village_look::frame(self)
            }
            Self::Building(kind, edition) => ministry_look::frame(kind, edition),
            _ => Vec::new(),
        }
    }
}

/// What a phone shows of a model with a simple copy: only that copy. Its package leaves out the whole
/// model, so that it stays small.
fn on_a_phone([whole, light]: [&'static str; 2]) -> [&'static str; 2] {
    if light.ends_with("-simple") { [light; 2] } else { [whole, light] }
}

#[cfg(test)]
mod tests;
