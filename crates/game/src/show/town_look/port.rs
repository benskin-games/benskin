//! What the things of the port look like: their files, the picture that they all wear, and how far each
//! of their looks shows.

use benskin_sim::{map::BuildingKind, quality::Level};
use bevy::prelude::*;

use super::{Look, QuayLook, Reach};

mod blocks;

use blocks::Block;

/// The files of its model, if it belongs to the port: the whole one and its light copy.
pub(super) fn models(look: Look) -> Option<[&'static str; 2]> {
    let (kind, edition) = match look {
        Look::Building(kind, edition) => (kind, edition),
        Look::Quay(QuayLook::Wall) => {
            return Some(["building-quay-wall", "building-quay-wall-simple"]);
        }
        Look::Quay(QuayLook::Ship) => {
            return Some(["building-cargo-ship", "building-cargo-ship-simple"]);
        }
        _ => return None,
    };
    Some(match (kind, edition) {
        (BuildingKind::QuayCrane, _) => ["building-quay-crane", "building-quay-crane-simple"],
        (BuildingKind::YardCrane, _) => ["building-yard-crane", "building-yard-crane-simple"],
        (BuildingKind::Containers, 0) => {
            ["building-container-stack", "building-container-stack-simple"]
        }
        (BuildingKind::Containers, _) => {
            ["building-container-stack-2", "building-container-stack-2-simple"]
        }
        (BuildingKind::OpenContainer, _) => {
            ["building-open-container", "building-open-container-simple"]
        }
        (BuildingKind::Logs, _) => ["building-log-pile", "building-log-pile-simple"],
        (BuildingKind::CustomsHouse, _) => {
            ["building-customs-house", "building-customs-house-simple"]
        }
        (BuildingKind::PortGate, _) => ["building-port-gate", "building-port-gate-simple"],
        (BuildingKind::PortGoods, _) => ["building-port-goods", "building-port-goods-simple"],
        (BuildingKind::DockerBar, _) => ["building-docker-bar", "building-docker-bar-simple"],
        (BuildingKind::BeachTerrace, _) => {
            ["building-beach-terrace", "building-beach-terrace-simple"]
        }
        (BuildingKind::PortTruck, 0) => ["prop-port-truck", "prop-port-truck-simple"],
        (BuildingKind::PortTruck, _) => ["prop-port-truck-2", "prop-port-truck-2-simple"],
        (BuildingKind::ContainerLifter, _) => {
            ["prop-container-lifter", "prop-container-lifter-simple"]
        }
        (BuildingKind::Forklift, _) => ["prop-forklift", "prop-forklift-simple"],
        _ => return None,
    })
}

/// Whether its far look shows by itself and not in the mesh of its part of the map. That mesh is
/// always there, and in something open a rider would see it.
pub(super) fn stands_alone(look: Look) -> bool {
    use BuildingKind::{BeachTerrace, DockerBar, OpenContainer, PortGate};
    matches!(look, Look::Building(PortGate | DockerBar | BeachTerrace | OpenContainer, _))
}

/// The most triangles that its light copy takes, and its boxes.
pub(super) fn most_from_afar(look: Look) -> [usize; 2] {
    let light = match look {
        Look::Building(BuildingKind::OpenContainer | BuildingKind::BeachTerrace, _) => 1_800,
        Look::Quay(QuayLook::Ship) => 1_900,
        // Its sign and its flag are a part of it.
        Look::Building(BuildingKind::CustomsHouse, _) => 1_600,
        Look::Building(BuildingKind::QuayCrane, _) => 1_500,
        Look::Quay(QuayLook::Wall) => 1_100,
        Look::Building(BuildingKind::YardCrane | BuildingKind::PortGate, _) => 1_200,
        Look::Building(BuildingKind::PortTruck, _) => 1_000,
        _ => 850,
    };
    // Each box has twelve.
    [light, 12 * blocks(look).len()]
}

/// From how far each of its looks shows. The light copy wears the same picture, so a light level
/// never needs more.
pub(super) fn reach(look: Look, level: Level) -> Reach {
    let is_low =
        matches!(look, Look::Building(BuildingKind::PortGoods | BuildingKind::Forklift, _));
    let is_high =
        matches!(look, Look::Building(BuildingKind::QuayCrane, _) | Look::Quay(QuayLook::Ship));
    // From farther away, a wave of the metal is thinner than a dot of the screen, and glitters.
    let has_waves = matches!(
        look,
        Look::Building(
            BuildingKind::Containers | BuildingKind::OpenContainer | BuildingKind::PortTruck,
            _
        )
    );
    let [whole, middle] = match level {
        // The crane and the ship show from everywhere, and without its slanted beams the crane
        // looks broken.
        Level::Least if is_high => [0.1, 70.0],
        Level::Light if is_high => [0.2, 90.0],
        Level::Medium if is_high => [40.0, 220.0],
        Level::Strong if is_high => [90.0, 440.0],
        Level::Full if is_high => [160.0, 880.0],
        Level::Least if is_low => [0.1, 25.0],
        Level::Light if is_low => [0.2, 35.0],
        Level::Medium if is_low => [15.0, 70.0],
        Level::Strong if is_low => [30.0, 140.0],
        Level::Full if is_low => [60.0, 250.0],
        Level::Least => [0.1, 25.0],
        Level::Light => [0.2, 30.0],
        Level::Medium if has_waves => [13.0, 130.0],
        Level::Strong if has_waves => [28.0, 250.0],
        Level::Full if has_waves => [50.0, 500.0],
        Level::Medium => [25.0, 130.0],
        Level::Strong => [50.0, 250.0],
        Level::Full => [90.0, 500.0],
    };
    Reach { whole, middle }
}

fn blocks(look: Look) -> &'static [Block] {
    let (kind, edition) = match look {
        Look::Building(kind, edition) => (kind, edition),
        Look::Quay(QuayLook::Wall) => return &blocks::QUAY_WALL,
        Look::Quay(QuayLook::Ship) => return &blocks::SHIP,
        _ => return &[],
    };
    match (kind, edition) {
        (BuildingKind::QuayCrane, _) => &blocks::QUAY_CRANE,
        (BuildingKind::YardCrane, _) => &blocks::YARD_CRANE,
        (BuildingKind::Containers, 0) => &blocks::LONG_CONTAINERS,
        (BuildingKind::Containers, _) => &blocks::SHORT_CONTAINERS,
        (BuildingKind::OpenContainer, _) => &blocks::OPEN_CONTAINER,
        (BuildingKind::Logs, _) => &blocks::LOGS,
        (BuildingKind::CustomsHouse, _) => &blocks::CUSTOMS,
        (BuildingKind::PortGate, _) => &blocks::GATE,
        (BuildingKind::PortGoods, _) => &blocks::GOODS,
        (BuildingKind::DockerBar, _) => &blocks::BAR,
        (BuildingKind::BeachTerrace, _) => &blocks::BEACH_TERRACE,
        (BuildingKind::PortTruck, 0) => &blocks::BLUE_TRUCK,
        (BuildingKind::PortTruck, _) => &blocks::RED_TRUCK,
        (BuildingKind::ContainerLifter, _) => &blocks::LIFTER,
        (BuildingKind::Forklift, _) => &blocks::FORKLIFT,
        _ => &[],
    }
}

/// The boxes that stand in for it from far.
pub(super) fn frame(look: Look) -> Vec<(Vec3, Vec3, Option<Color>)> {
    let part = |&(low, high, color): &Block| {
        let (low, high) = (Vec3::from(low), Vec3::from(high));
        let [_, red, green, blue] = color.to_be_bytes();
        (low.midpoint(high), high - low, Some(Color::srgb_u8(red, green, blue)))
    };
    blocks(look).iter().map(part).collect()
}
