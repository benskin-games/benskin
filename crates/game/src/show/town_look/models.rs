//! Which models each thing in the town is made of.

use std::f32::consts::{FRAC_PI_2, PI};

use benskin_sim::map::{BuildingKind, CHAIR};
use bevy::prelude::*;

use super::{Look, Part, clutter, objects::object};
use crate::{
    parts,
    view::{CHARCOAL, RIPE_PLANTAIN},
};

/// Bare blocks, grey with dust.
const CONCRETE: Color = Color::srgb_u8(0x8c, 0x86, 0x7a);
/// How high the top of a plastic table is, in metres.
const TABLE_TOP: f32 = 0.72;

pub(super) fn model(name: &'static str) -> Part {
    Part::Model(name, Transform::IDENTITY)
}

/// A model that stands at `x`, `z`, turned by an angle in radians.
pub(super) fn at(name: &'static str, x: f32, z: f32, turn: f32) -> Part {
    let place = Transform::from_xyz(x, 0.0, z).with_rotation(Quat::from_rotation_y(turn));
    Part::Model(name, place)
}

/// A table with a chair on two sides.
fn table(x: f32, chair: &'static str) -> [Part; 3] {
    let (right, back) = CHAIR;
    [
        at("prop-plastic-table", x, 0.0, 0.0),
        at(chair, x - right, back, FRAC_PI_2),
        at(chair, x + right, -back, -FRAC_PI_2),
    ]
}

/// The tables of a bar, with these chairs.
fn tables(look: u8, chairs: [&'static str; 2]) -> impl Iterator<Item = Part> {
    let places = BuildingKind::Terrace.tables(look).iter();
    places.zip(chairs).flat_map(|(x, chair)| table(*x, chair))
}

/// A model on the plastic table at `x`, `z`.
pub(super) fn on_a_table(name: &'static str, x: f32, z: f32) -> Part {
    Part::Model(name, Transform::from_xyz(x, TABLE_TOP, z))
}

/// A house behind two pieces of this wall, with a gate between them.
fn behind_a_wall(house: &'static str, wall: &'static str) -> Vec<Part> {
    vec![
        at(house, 0.0, -1.1, 0.0),
        at(wall, -4.3, 5.9, 0.0),
        at("building-gate", 0.0, 5.9, 0.0),
        at(wall, 4.3, 5.9, 0.0),
    ]
}

/// The same, with the booth of a guard beside the gate. It takes half of one piece of the wall.
fn behind_a_guard(house: &'static str, wall: &'static str) -> Vec<Part> {
    let mut parts = behind_a_wall(house, wall);
    let half = Transform::from_xyz(5.26, 0.0, 5.9).with_scale(Vec3::new(0.54, 1.0, 1.0));
    parts[3] = Part::Model(wall, half);
    parts.push(at("building-guard-booth", 3.22, 5.2, 0.0));
    parts
}

impl Look {
    /// What it is made of. Its front looks towards `+z`.
    pub(crate) fn parts(self) -> Vec<Part> {
        match self {
            Self::Building(kind, edition) => building(kind, edition),
            Self::Object(kind) => object(kind),
            // `flora.rs` grows it.
            Self::Tree(_) => Vec::new(),
            Self::Beside(kind) => clutter::parts(kind),
            // `textured` names its model.
            Self::Vehicle(_) => Vec::new(),
            Self::Ware(part) => vec![model(part)],
            Self::Bridge(bridge) => vec![bridge.part()],
            // `lamp_post.rs` makes it.
            Self::Lamp => Vec::new(),
            Self::Kiosk => vec![
                model("building-kiosk"),
                Part::Plain(Vec3::new(0.0, 2.72, 0.9), Vec3::new(2.5, 0.62, 0.1), CHARCOAL),
                Part::Plain(Vec3::new(0.0, 2.72, 0.93), Vec3::new(2.3, 0.44, 0.1), RIPE_PLANTAIN),
            ],
            Self::Workshop => vec![at("building-repair-shop", 0.0, -parts::WORKSHOP_BEHIND, 0.0)],
        }
    }
}

/// A house on a hill. Blocks of concrete under its base of stones reach the ground where it falls away.
/// The stairs in front of the base are this much deeper than what is behind it, in metres.
fn on_blocks(house: &'static str, stairs: f32) -> Vec<Part> {
    let size = Vec3::new(7.3, 0.9, 5.9 - stairs / 2.0);
    let middle = Vec3::new(0.0, -size.y / 2.0, -stairs);
    vec![model(house), Part::Plain(middle, size, CONCRETE)]
}

/// The roof of a small market, with goods on its three front tables.
fn market_shed() -> Vec<Part> {
    /// How high the tables are, and how far they stand in front of the middle, in metres.
    const TABLES: (f32, f32) = (0.93, 1.62);
    let goods = [
        ("prop-goods-tomatoes", -3.2),
        ("prop-goods-peanuts", -2.4),
        ("prop-goods-greens", 0.0),
        ("prop-goods-avocados", 2.4),
        ("prop-goods-tomatoes", 3.2),
    ];
    let on = |(name, x)| Part::Model(name, Transform::from_xyz(x, TABLES.0, TABLES.1));
    [model("building-market-shed")].into_iter().chain(goods.map(on)).collect()
}

fn building(kind: BuildingKind, edition: u8) -> Vec<Part> {
    match (kind, edition) {
        (BuildingKind::House, 0) => vec![model("building-tin-house")],
        (BuildingKind::House, 1) => vec![model("building-plank-house")],
        (BuildingKind::House, 2) => vec![model("building-plank-house-2")],
        (BuildingKind::House, 3) => vec![model("building-earth-brick-house")],
        (BuildingKind::House, _) => vec![model("building-earth-brick-house-2")],
        (BuildingKind::Villa, 0) => behind_a_wall("building-villa", "building-wall"),
        (BuildingKind::Villa, 1) => behind_a_wall("building-brick-hipped-house", "building-wall"),
        (BuildingKind::Villa, 2) => {
            behind_a_wall("building-brick-hipped-house-2", "building-barbed-wall")
        }
        (BuildingKind::Villa, _) => behind_a_guard("building-villa", "building-barbed-wall"),
        (BuildingKind::Kitchen, _) => vec![model("building-eatery")],
        // The fronts of all four stand at the same distance from the road.
        (BuildingKind::Shop, 0) => vec![model("building-shop")],
        (BuildingKind::Shop, 1) => vec![at("building-shop-planks", 0.0, 0.65, 0.0)],
        (BuildingKind::Shop, 2) => vec![at("building-shop-container", 0.0, 1.14, 0.0)],
        (BuildingKind::Shop, _) => vec![at("building-shop-row", 0.0, 0.2, 0.0)],
        (BuildingKind::Bar, _) => vec![model("building-bar")],
        (BuildingKind::Callbox, _) => vec![model("building-callbox")],
        (BuildingKind::Stall, 0) => vec![model("building-stall-food")],
        (BuildingKind::Stall, _) => vec![model("building-stall-cloth")],
        (BuildingKind::Bank, _) => vec![model("building-bank")],
        (BuildingKind::TwoStorey, 0) => vec![model("building-two-storey")],
        (BuildingKind::TwoStorey, 1) => vec![model("building-balcony-house")],
        (BuildingKind::TwoStorey, _) => vec![model("building-balcony-house-2")],
        (BuildingKind::TallBuilding, _) => vec![model("building-flats")],
        (BuildingKind::Unfinished, 0) => vec![model("building-unfinished")],
        // People live on its ground floor.
        (BuildingKind::Unfinished, 1) => vec![model("building-half-finished-home")],
        (BuildingKind::Unfinished, _) => vec![model("building-half-finished-home-2")],
        (BuildingKind::Rooms, 0) => vec![model("building-room-row")],
        (BuildingKind::Rooms, _) => vec![model("building-room-row-2")],
        (BuildingKind::TradingHouse, 0) => vec![model("building-merchant-house")],
        (BuildingKind::TradingHouse, _) => vec![model("building-merchant-house-2")],
        (BuildingKind::GlassOffice, _) => vec![model("building-glass-office")],
        // `textured` names its model.
        (BuildingKind::Scrapyard, _) => Vec::new(),
        (BuildingKind::Monument, _) => vec![model("building-monument")],
        (BuildingKind::Veranda, _) => vec![model("building-veranda")],
        // Half as long as the wall of a villa.
        (BuildingKind::YardWall, _) => {
            let half = Transform::from_scale(Vec3::new(0.5, 1.0, 1.0));
            vec![Part::Model("building-wall", half)]
        }
        (BuildingKind::StiltHouse, 0) => vec![model("building-stilt-house")],
        (BuildingKind::StiltHouse, _) => vec![model("building-stilt-house-2")],
        (BuildingKind::MarketHall, _) => vec![model("building-market-hall")],
        (BuildingKind::StationGate, _) => vec![model("building-station-gate")],
        (BuildingKind::WaterTower, _) => vec![model("building-water-tower")],
        (BuildingKind::ChiefHall, _) => vec![model("building-chief-hall")],
        (BuildingKind::PowerStation, _) => vec![model("building-power-station")],
        (BuildingKind::TransformerYard, _) => vec![model("building-transformer-yard")],
        (BuildingKind::FuelTanks, _) => vec![model("building-fuel-tanks")],
        (BuildingKind::Warehouse, _) => vec![model("building-warehouse")],
        (BuildingKind::Depot, _) => vec![model("building-warehouse-2")],
        (BuildingKind::BottlingWorks, _) => vec![model("building-bottling-works")],
        (BuildingKind::Factory, _) => vec![model("building-factory")],
        (BuildingKind::HillHouse, 0) => on_blocks("building-hill-house", 0.32),
        (BuildingKind::HillHouse, 1) => on_blocks("building-hill-house-2", 0.0),
        (BuildingKind::HillHouse, _) => {
            // Between the last step and the terrace, the model has a gap as wide as a hand.
            let gap =
                Part::Plain(Vec3::new(3.56, 2.08, 2.74), Vec3::new(0.38, 0.06, 0.16), CONCRETE);
            on_blocks("building-hill-house-3", 0.25).into_iter().chain([gap]).collect()
        }
        (BuildingKind::HillMast, _) => vec![model("building-hill-mast")],
        (BuildingKind::HillShed, _) => market_shed(),
        (BuildingKind::Faculty, _) => vec![model("building-faculty")],
        (BuildingKind::LectureHall, 0) => vec![model("building-lecture-hall")],
        // A little larger, so that it fills the same ground.
        (BuildingKind::LectureHall, _) => {
            let larger = Transform::from_scale(Vec3::splat(1.1));
            vec![Part::Model("building-lecture-hall-2", larger)]
        }
        (BuildingKind::NoticeBoard, _) => vec![model("prop-notice-board")],
        (BuildingKind::StudentRooms, _) => vec![model("building-student-rooms")],
        (BuildingKind::CopyShop, _) => vec![model("building-copy-shop")],
        (BuildingKind::MushroomRoofs, _) => vec![model("building-mushroom-roofs")],
        (BuildingKind::CampusGate, _) => vec![model("building-campus-gate")],
        // `textured` names their models.
        (
            BuildingKind::MinistryTower
            | BuildingKind::MinistrySlab
            | BuildingKind::MinistryOffice
            | BuildingKind::CouncilHall
            | BuildingKind::CarvedPoles
            | BuildingKind::EarthHouse
            | BuildingKind::OpenHut
            | BuildingKind::FisherStatue
            | BuildingKind::RailwayStatue
            | BuildingKind::TraderStatue
            | BuildingKind::RunnerStatue
            | BuildingKind::OldBaobab
            | BuildingKind::KapokTree
            | BuildingKind::CocoaTree
            | BuildingKind::BananaTree,
            _,
        ) => Vec::new(),
        (BuildingKind::RailwayStation, _) => vec![model("building-station")],
        (BuildingKind::GoodsShed, _) => vec![model("building-goods-shed")],
        (BuildingKind::MarketGate, _) => vec![model("building-market-gate")],
        (BuildingKind::CoveredMarket, _) => vec![model("building-covered-market")],
        (BuildingKind::LeleMonument, _) => vec![model("building-lele-monument")],
        (BuildingKind::Cathedral, _) => vec![model("building-cathedral")],
        (BuildingKind::RoundChurch, _) => vec![model("building-round-church")],
        (BuildingKind::TownHall, _) => vec![model("building-town-hall")],
        (BuildingKind::ParadeStand, _) => vec![model("building-parade-stand")],
        (BuildingKind::OldWagon, _) => vec![model("building-old-wagon")],
        (BuildingKind::StadiumStand, _) => {
            // Its roof stands on posts behind the seats.
            let roof = Transform::from_xyz(0.0084, 0.0, 0.3593);
            vec![model("building-stadium-stand"), Part::Model("building-stadium-roof", roof)]
        }
        (BuildingKind::StadiumTerrace, _) => vec![model("building-stadium-terrace")],
        (BuildingKind::StadiumGate, _) => vec![model("building-stadium-gate")],
        (BuildingKind::StadiumWall, 0..2) => vec![model("building-stadium-wall")],
        (BuildingKind::StadiumWall, _) => vec![model("building-stadium-wall-2")],
        (BuildingKind::Floodlight, _) => vec![model("prop-floodlight")],
        (BuildingKind::Goal, _) => vec![model("prop-goal")],
        (BuildingKind::MarketShed, _) => vec![model("building-market-shed-2")],
        // `textured` names their models.
        (
            BuildingKind::QuarryFace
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
            | BuildingKind::Hospital
            | BuildingKind::Emergency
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
            | BuildingKind::CustomsHouse
            | BuildingKind::PortGate
            | BuildingKind::PortGoods
            | BuildingKind::DockerBar
            | BuildingKind::PortTruck
            | BuildingKind::ContainerLifter
            | BuildingKind::Forklift,
            _,
        ) => Vec::new(),
        (BuildingKind::RiderMonument, _) => vec![model("building-monument-rider")],
        (BuildingKind::DrumMonument, _) => vec![model("building-monument-drums")],
        (BuildingKind::ZebuStatue, _) => vec![model("building-zebu-statue")],
        (BuildingKind::CattlePen, _) => vec![model("building-cattle-pen")],
        (BuildingKind::CattleShed, _) => vec![model("building-cattle-shed")],
        (BuildingKind::CattleRamp, _) => vec![model("building-cattle-ramp")],
        (BuildingKind::CocoaDryer, _) => vec![model("building-cocoa-dryer")],
        (BuildingKind::BananaShed, _) => vec![model("building-banana-shed")],
        (BuildingKind::PoliceHut, _) => vec![model("building-police-hut")],
        (BuildingKind::Terrace, 0) => {
            let mut parts = vec![
                at("prop-parasol-red", -1.95, 0.0, 0.0),
                at("prop-bottle-crates", 2.1, -0.3, 0.0),
            ];
            parts.extend(tables(0, ["prop-chair-red"; 2]));
            parts
        }
        (BuildingKind::Terrace, _) => {
            let mut parts =
                vec![at("prop-parasol-green", 1.95, 0.0, 0.0), at("prop-grill", -2.2, 0.1, 0.0)];
            parts.extend(tables(1, ["prop-chair-blue", "prop-chair-white"]));
            parts
        }
        (BuildingKind::Display, 0) => vec![
            at("prop-tomato-table", -1.25, 0.0, 0.0),
            at("prop-basket-tomatoes", -0.2, 0.0, 0.0),
            at("prop-goods-peanuts", 0.7, 0.1, 0.0),
            at("prop-jerrycan", 1.6, 0.0, 0.2),
        ],
        (BuildingKind::Display, 1) => vec![
            at("prop-bottle-crates", -1.3, 0.0, 0.0),
            at("prop-jerrycan", -0.3, 0.0, 0.3),
            at("prop-crate-mangoes", 1.0, 0.0, 0.0),
            at("prop-basket-peppers", 1.7, 0.1, 1.0),
        ],
        (BuildingKind::Display, 2) => vec![
            at("prop-food-breakfast", -1.3, 0.0, 0.0),
            at("prop-food-water", -0.2, 0.1, 0.1),
            at("prop-food-beignet-stool", 0.8, 0.0, 0.0),
            at("prop-chair-red", 1.6, 0.0, -FRAC_PI_2),
        ],
        // What makes a bike run, and what makes its rider stop.
        (BuildingKind::Display, _) => vec![
            at("prop-fuel-bottles", -1.4, 0.0, 0.0),
            at("prop-goods-charcoal", -0.3, 0.0, 0.0),
            at("prop-food-palm-wine", 1.3, 0.0, 0.0),
        ],
        (BuildingKind::Goods, 0) => vec![
            at("prop-tomato-table", -2.1, 0.0, 0.0),
            at("prop-tomato-table", -0.4, 0.0, PI),
            at("prop-parasol-yellow", -1.25, -0.1, 0.0),
            at("prop-crate-oranges", 0.8, 0.2, 0.0),
            at("prop-basket-peppers", 1.6, 0.1, 0.0),
            at("prop-basket-tomatoes", 2.3, -0.1, 0.7),
        ],
        (BuildingKind::Goods, 1) => vec![
            at("building-stall-cloth", -1.3, 0.0, 0.0),
            at("prop-tomato-table", 1.5, 0.35, 0.0),
            at("prop-parasol-blue", 1.6, -0.15, 0.0),
            at("prop-basket-peppers", 2.6, 0.1, 0.0),
        ],
        (BuildingKind::Goods, 2) => vec![
            at("prop-crate-tomatoes", -2.4, 0.3, 0.0),
            at("prop-crate-mangoes", -1.7, 0.3, 0.1),
            at("prop-parasol-green", -1.7, -0.2, 0.0),
            at("prop-basket-peppers", -0.6, 0.2, 0.0),
            at("prop-plastic-table", 0.7, 0.0, 0.0),
            at("prop-chair-white", 0.8, -0.72, PI),
            at("prop-jerrycan", 1.9, 0.2, 0.4),
        ],
        (BuildingKind::Goods, 3) => vec![
            at("prop-grill", -1.9, 0.0, 0.0),
            at("prop-parasol-red", -0.6, 0.0, 0.0),
            at("prop-plastic-table", -0.6, 0.0, 0.0),
            at("prop-chair-blue", 0.2, 0.1, -FRAC_PI_2),
            at("prop-tomato-table", 1.9, 0.1, 0.0),
        ],
        // Fruit on the ground.
        (BuildingKind::Goods, 4) => vec![
            at("prop-goods-watermelons", -2.3, 0.1, 0.0),
            at("prop-goods-plantains", -1.3, 0.2, 0.2),
            at("prop-parasol-green", -0.7, -0.1, 0.0),
            at("prop-goods-pineapples", -0.1, 0.2, 0.0),
            at("prop-goods-avocados", 1.0, 0.1, 0.0),
            at("prop-goods-tomatoes", 2.1, 0.1, 0.0),
        ],
        // The evening food: soya, fish on the fire, beignets.
        (BuildingKind::Goods, 5) => vec![
            at("prop-food-soya", -2.2, 0.0, 0.0),
            at("prop-parasol-red", -1.1, -0.1, 0.0),
            at("prop-food-braise", -0.6, 0.3, 0.0),
            at("prop-food-pot", 0.4, 0.0, 0.0),
            at("prop-food-beignet-fire", 1.4, 0.1, 0.4),
            at("prop-chair-white", 2.4, 0.0, -FRAC_PI_2),
        ],
        // What goes into the pot at home.
        (BuildingKind::Goods, _) => vec![
            at("prop-goods-potatoes", -2.4, 0.1, 0.0),
            at("prop-goods-onions", -1.7, 0.0, 0.0),
            at("prop-goods-roots", -0.8, 0.2, 0.3),
            at("prop-plastic-table", 0.4, 0.0, 0.0),
            on_a_table("prop-goods-fish", 0.4, 0.0),
            at("prop-parasol-yellow", 1.1, -0.1, 0.0),
            at("prop-goods-greens", 2.4, 0.2, 0.0),
        ],
    }
}
