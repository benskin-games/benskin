//! The town on the lake: most of its people live over the water, in houses of boards on posts.
//!
//! No map of a real town is behind it. A tongue of firm land carries the only wide street, with the
//! market where it meets the road along the shore. Everything else hangs on boardwalks: large ones that lead
//! from quarter to quarter, and small ones between the houses. A bike can ride on all of them, and
//! nothing keeps it from falling into the water. `scripts/town/lake_town.py` draws the streets and the
//! shore.

use std::sync::LazyLock;

use super::{Area, Gate, Plan, Point, Region, Standing, Waters, Zone, ground_beside};
use crate::{
    layout::drawn::{self, Town},
    map::{BuildingKind, BumpKind, Layout, Place, PlaceKind, SpeedBump, Street},
    soil::Soil,
};

/// What `scripts/town/export.py` wrote for `scripts/town/lake_town.py`.
const STREETS: &str = include_str!("../../../../../data/towns/lake-town.toml");

/// The road from the market town, from outside.
const GATE: [Point; 2] = [(-170.0, -740.0), (-117.8, -654.7)];

/// The lake with all of its shore.
const LAKE: Area = Area { low: (-550.0, -240.0), high: (550.0, 620.0) };
/// The quarters on the shore, on both sides of the main street.
const SHORE: Area = Area { low: (-550.0, -360.0), high: (550.0, -240.0) };

/// The roofs of the market, behind the road along the shore.
pub(super) const STANDING: [Standing; 4] = {
    const fn roof(x: f32, z: f32) -> Standing {
        Standing { kind: BuildingKind::MarketShed, at: (x, z), towards: (0.0, 1.0) }
    }
    [roof(46.0, -250.5), roof(77.0, -250.0), roof(108.0, -247.0), roof(139.0, -243.0)]
};

/// The streets and the shore. A test checks that the file is valid.
static TOWN: LazyLock<Town> = LazyLock::new(|| drawn::town(STREETS).unwrap_or_default());
/// Finding the shore of the lake takes a moment, and all maps share it.
static WATER: LazyLock<Waters> = LazyLock::new(|| Waters::default().with_lake(&TOWN.lake));

pub(super) fn plan() -> Plan {
    let lanes = TOWN.lanes.clone();
    let zone = |area, soil| Zone { area, layout: Layout::Winding, soil };
    Plan {
        open: ground_beside(&lanes, 40.0, &[LAKE, SHORE]),
        zones: vec![zone(LAKE, Soil::ValleyClay), zone(SHORE, Soil::RedClay)],
        places: vec![Place { kind: PlaceKind::Market, at: (80.0, -236.7) }],
        lit: vec![(0.0, -240.0), (0.0, -60.0), (0.0, 40.0)],
        bumps: [-190.0, -90.0, 10.0]
            .map(|z| SpeedBump { kind: BumpKind::Laid, at: (0.0, z), ahead: (0.0, 1.0) })
            .to_vec(),
        gates: vec![Gate::new(GATE[0], GATE[1], Region::MarketTown)],
        lanes,
        kiosk: Some((16.0, -110.0)),
        workshop: Some((-16.0, -30.0)),
        hills: Vec::new(),
        land: None,
        rivers: Vec::new(),
    }
}

/// The lake, and a boardwalk wherever one of these streets leads over it.
pub(super) fn waters(streets: &[Street]) -> Waters {
    WATER.clone().with_boardwalks(streets)
}

#[cfg(test)]
mod tests;
