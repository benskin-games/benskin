//! Which models each thing of the town is made of, and from how far each of its looks shows.
//! `assets/models/SOURCES.txt` says where the models come from.

use std::f32::consts::FRAC_PI_2;

use benskin_sim::{
    clutter::Clutter,
    map::{BuildingKind, Crop, ObjectKind, VehicleKind},
};
use bevy::prelude::*;

use crate::{lamps, ministry_look, parts, vehicle_look, village_look, wares};

mod bridges;
mod bulbs;
mod clutter;
mod dress;
mod far_boxes;
mod floor;
mod hill;
mod hospital;
mod light;
mod models;
mod objects;
mod port;
mod quarry;
mod scrap;
mod statues;
mod trees;

pub use bridges::BridgeLook;
pub(crate) use dress::dress_of;
use far_boxes::{scrapyard, unfinished};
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
            // Under the gallery, and through the open door.
            (BuildingKind::CustomsHouse, _) => &[(-1.5, 6.0)],
            // Between the tables, and beside the counter.
            (BuildingKind::DockerBar, _) => &[(1.05, 4.2)],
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
            // Under the canopy, and through the wide doors that stand open.
            (BuildingKind::Hospital, _) => &[(0.0, 9.0)],
            (BuildingKind::Emergency, _) => &[(-0.55, 10.0)],
            (BuildingKind::HillHouse, _) => hill::door(edition),
            // Through the open gate, past the heap of scrap, into the hut at the back.
            (BuildingKind::Scrapyard, _) => &[(-0.9, 4.7), (-3.3, 5.3), (-3.3, 6.8)],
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
                | BuildingKind::QuarryFace
                | BuildingKind::QuarryCorner
                | BuildingKind::StoneCrusher
                | BuildingKind::StoneScreen
                | BuildingKind::Conveyor
                | BuildingKind::Weighbridge
                | BuildingKind::StoneBreakers
                | BuildingKind::GravelHeap
                | BuildingKind::SandHeap
                | BuildingKind::Boulders
                | BuildingKind::Digger
                | BuildingKind::WheelLoader
                | BuildingKind::Ward
                | BuildingKind::Walkway
                | BuildingKind::HospitalGate
                | BuildingKind::Pharmacy
                | BuildingKind::Lycee
                | BuildingKind::Classrooms
                | BuildingKind::LyceeGate
                | BuildingKind::FlagMast
                | BuildingKind::SchoolBell
                | BuildingKind::Stretcher
                | BuildingKind::WreckCar
                | BuildingKind::WreckHatchback
                | BuildingKind::WreckMinibus
                | BuildingKind::WreckStack
                | BuildingKind::EngineRow
                | BuildingKind::PanelRack
                | BuildingKind::ScrapHeap
                | BuildingKind::ScrapFence
                | BuildingKind::ScrapGate
                | BuildingKind::PartsShop
                | BuildingKind::MechanicShed
                | BuildingKind::QuayCrane
                | BuildingKind::YardCrane
                | BuildingKind::Containers
                | BuildingKind::OpenContainer
                | BuildingKind::Logs
                | BuildingKind::PortGate
                | BuildingKind::PortGoods
                | BuildingKind::PortTruck
                | BuildingKind::ContainerLifter
                | BuildingKind::Forklift
                | BuildingKind::RiderMonument
                | BuildingKind::DrumMonument
                | BuildingKind::ZebuStatue
                | BuildingKind::CattlePen
                | BuildingKind::CattleShed
                | BuildingKind::CattleRamp
                | BuildingKind::CocoaDryer
                | BuildingKind::BananaShed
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
            BuildingKind::Terrace | BuildingKind::Stall | BuildingKind::EarthHouse => 2,
            BuildingKind::Containers | BuildingKind::PortTruck => 2,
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
            .chain([Self::Object(ObjectKind::Crop(Crop::Tea))])
            .chain(Tree::ALL.map(Self::Tree))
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

    /// Whether its far look shows by itself, and not in the mesh of its part of the map. That mesh is
    /// always there, and a rider would see it in something open.
    pub(crate) fn stands_alone(self) -> bool {
        self.is_plant() || scrap::models(self).is_some() || port::stands_alone(self)
    }

    /// The files of its model when a texture gives its colours, as for a vehicle or a ministry: the whole one, and
    /// a light copy that shows the same texture.
    pub(crate) fn textured(self) -> Option<[&'static str; 2]> {
        match self {
            Self::Vehicle(kind) => Some(vehicle_look::models(kind)),
            Self::Building(BuildingKind::Scrapyard, _) => {
                Some(["building-scrapyard", "building-scrapyard-simple"])
            }
            Self::Building(kind, edition) => quarry::models(kind)
                .or_else(|| hospital::models(kind))
                .or_else(|| port::models(self))
                .or_else(|| scrap::models(self))
                .or_else(|| ministry_look::models(kind, edition))
                .or_else(|| village_look::models(kind, edition)),
            _ => None,
        }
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
            Self::Building(BuildingKind::Unfinished, 0) => unfinished(),
            Self::Building(
                kind @ (BuildingKind::RiderMonument | BuildingKind::DrumMonument),
                _,
            ) => statues::boxes(kind),
            Self::Building(BuildingKind::Scrapyard, _) => scrapyard(),
            Self::Building(BuildingKind::HillHouse, edition) => hill::house(edition),
            Self::Building(BuildingKind::HillMast, _) => hill::mast(),
            Self::Building(BuildingKind::HillShed, _) => hill::market_shed(),
            Self::Vehicle(kind) => vehicle_look::frame(kind),
            Self::Building(kind, _) if kind.is_of_a_quarry() => quarry::frame(kind),
            Self::Building(kind, _) if hospital::models(kind).is_some() => hospital::frame(kind),
            Self::Building(..) if scrap::models(self).is_some() => scrap::frame(self),
            Self::Building(..) if port::models(self).is_some() => port::frame(self),
            Self::Building(BuildingKind::EarthHouse | BuildingKind::OpenHut, _) => {
                village_look::frame(self)
            }
            Self::Building(kind, edition) => ministry_look::frame(kind, edition),
            _ => Vec::new(),
        }
    }
}

#[cfg(test)]
mod tests;
