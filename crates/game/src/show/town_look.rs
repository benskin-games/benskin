//! Which models each thing of the town is made of, and from how far each of its looks shows.
//! `assets/models/SOURCES.txt` says where the models come from.

use benskin_sim::{
    clutter::Clutter,
    map::{BuildingKind, Crop, ObjectKind, VehicleKind},
    market::Pitch,
};
use bevy::prelude::*;

use crate::{goods_look, lamps, parts, wares};

mod bridges;
mod campus;
mod cattle;
mod clutter;
mod detailed;
mod door;
mod dress;
mod far_boxes;
mod floor;
mod glow;
mod hill;
mod hospital;
mod last_seen;
mod light;
mod models;
mod objects;
mod port;
mod quarry;
mod quays;
mod scrap;
mod statues;
mod tables;
mod trees;
mod village;
mod worn;

pub use bridges::BridgeLook;
pub(crate) use dress::{dress_of, iron_of};
pub(crate) use floor::slab;
pub use quays::QuayLook;
pub use trees::Tree;
pub(crate) use worn::Worn;

/// Everything that may stand in the town. The number tells apart those of one kind.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Look {
    /// A building, or goods as large as a box.
    Building(BuildingKind, u8),
    /// The same building with a detailed model. Only `Look::on` gives it, for the highest level.
    Detailed(BuildingKind, u8),
    /// A tree, a pole or a sign.
    Object(ObjectKind),
    /// A pole or a sign with a detailed model. Only `Look::on` gives it, for the highest level, and
    /// `wares.rs`: a cone that flies off keeps its look.
    ObjectInDetail(ObjectKind),
    /// One of the kinds of trees.
    Tree(Tree),
    /// What people keep beside their house.
    Beside(Clutter),
    /// The same things with a detailed model. Only `Look::on` gives it, for the highest level.
    BesideInDetail(Clutter),
    /// A vehicle that stands beside the road.
    Vehicle(VehicleKind),
    /// A part of a stall or of goods that a bike hit, by the name of its model.
    Ware(&'static str),
    /// A part of the terrace of a bar that a bike hit. On the highest level it keeps its detailed model.
    OffATerrace(&'static str),
    /// A street lamp, without its light.
    Lamp,
    /// A bridge.
    Bridge(BridgeLook),
    /// A part of a quay.
    Quay(QuayLook),
    /// The same part with a detailed model. Only `Look::on` gives it, for the highest level.
    QuayInDetail(QuayLook),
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

/// From how far each look shows, in metres.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Reach {
    /// Up to here, the whole model.
    pub(crate) whole: f32,
    /// Up to here, its main parts. Farther away, only the largest ones.
    pub(crate) middle: f32,
}

impl Look {
    /// How many looks each kind of building has.
    fn editions(kind: BuildingKind) -> u8 {
        match kind {
            BuildingKind::House => 5,
            BuildingKind::Goods => 7,
            BuildingKind::Villa | BuildingKind::Shop | BuildingKind::Display => 4,
            BuildingKind::TwoStorey | BuildingKind::Unfinished => 3,
            BuildingKind::HillHouse | BuildingKind::StadiumWall => 3,
            BuildingKind::Rooms | BuildingKind::TradingHouse | BuildingKind::StiltHouse => 2,
            BuildingKind::Terrace | BuildingKind::Stall | BuildingKind::EarthHouse => 2,
            BuildingKind::Containers | BuildingKind::PortTruck => 2,
            BuildingKind::LectureHall => 2,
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
            .chain(QuayLook::ALL.map(Self::Quay))
            .chain([Self::Lamp, Self::Kiosk, Self::Workshop])
    }

    /// Its size along `x`, up and along `z`. It shows as a plain box of this size when a model is
    /// missing.
    pub(crate) fn size(self) -> Vec3 {
        match self {
            Self::Building(kind, _) | Self::Detailed(kind, _) => {
                let (width, depth, height) = kind.size();
                Vec3::new(width, height, depth)
            }
            Self::Object(kind) | Self::ObjectInDetail(kind) => kind
                .trunk()
                .map_or(Vec3::ONE, |(half, _, height)| Vec3::new(2.0 * half, height, 0.3)),
            Self::Tree(tree) => Self::Object(tree.kind()).size(),
            Self::Beside(kind) | Self::BesideInDetail(kind) => {
                let (width, depth, height) = kind.size();
                Vec3::new(width, height, depth)
            }
            Self::Vehicle(kind) => {
                let (length, width, height) = kind.size();
                Vec3::new(width, height, length)
            }
            Self::Ware(part) | Self::OffATerrace(part) => wares::size_of(part),
            Self::Lamp => lamps::POLE,
            Self::Bridge(bridge) => bridge.size(),
            Self::Quay(part) | Self::QuayInDetail(part) => part.size(),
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
            || matches!(
                self,
                Self::Object(_)
                    | Self::ObjectInDetail(_)
                    | Self::Tree(_)
                    | Self::Beside(_)
                    | Self::BesideInDetail(_)
            )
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

    /// Whether its far look shows by itself, and not in the mesh of its part of the map. That mesh is
    /// always there, and a rider would see it in something open.
    pub(crate) fn stands_alone(self) -> bool {
        self.is_plant()
            || self.is_spread_goods()
            || matches!(self, Self::Building(BuildingKind::RepairShop, _))
            || scrap::models(self).is_some()
            || port::stands_alone(self.plain())
            || village::stands_alone(self)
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
}

#[cfg(test)]
mod tests;
