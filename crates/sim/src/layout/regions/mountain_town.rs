//! The mountain town, Nkongsamba: cooler and greener, below a mountain, with the old railway station
//! where the line from the coast ended.
//!
//! The national road comes from the coast in the south, bends around the town in the west and leaves
//! it in the north. The good road through the town meets the main street at the crossroads of Lele,
//! passes the cathedral on its hill, and ends in the northern quarter. The central market lies south
//! of Lele, the station west of it, and above the station the plateau of Poola with the houses of the
//! old administration. The quarters in the south-east have numbers and no names, and a round church.
//!
//! `scripts/town/nkongsamba.py` draws the streets, and `data/towns/nkongsamba.toml` has them.

use std::sync::LazyLock;

use super::{Area, Field, Gate, Plan, Point, Region, Standing, Zone, drawn, ground_beside};
use crate::{
    map::{self, BuildingKind, BumpKind, Land, Layout, Place, PlaceKind, SpeedBump},
    soil::Soil,
};

/// Every street of the town.
const STREETS: &str = include_str!("../../../../../data/towns/nkongsamba.toml");

/// Its ridges and valleys, and the brooks in them.
const LAND: &str = include_str!("../../../../../data/relief/mountain-town.toml");
static GROUND: LazyLock<Option<Land>> = LazyLock::new(|| Land::drawn(LAND).ok());

/// What people built at one spot each.
pub(super) const STANDING: [Standing; 15] = {
    use BuildingKind::{
        Cathedral, CoveredMarket, Goal, GoodsShed, LeleMonument, MarketGate, OldWagon, ParadeStand,
        RailwayStation, RailwayStatue, RoundChurch, TownHall,
    };
    const NORTH: Point = (0.0, -1.0);
    const SOUTH: Point = (0.0, 1.0);
    [
        standing(RailwayStation, (-115.0, -63.0), SOUTH),
        // Across the street, and away from the crossroads: its light copy has 3,000 triangles.
        standing(RailwayStatue, (-162.0, -33.5), NORTH),
        // Trucks brought the coffee to this side, and trains took it on the other one.
        standing(GoodsShed, (-86.0, -64.0), SOUTH),
        standing(GoodsShed, (-144.0, -64.0), SOUTH),
        standing(OldWagon, (-129.0, -92.0), SOUTH),
        standing(OldWagon, (-107.0, -92.0), SOUTH),
        // The gate, and the hall beside it.
        standing(MarketGate, (43.0, 105.5), SOUTH),
        standing(CoveredMarket, (68.0, 104.0), SOUTH),
        // On the corner, where every rider sees it.
        standing(LeleMonument, (-14.0, 9.0), SOUTH),
        standing(ParadeStand, (49.0, 3.0), SOUTH),
        // Over the good road, at the first bend after Lele.
        standing(TownHall, (-90.6, 78.2), (0.71, 0.70)),
        // On the top of its hill, so that one sees the bell tower from far.
        standing(Cathedral, (211.0, -195.0), (-1.0, 0.0)),
        standing(RoundChurch, (393.0, 97.0), (0.225, -0.974)),
        // The football pitch, where the children of the northern quarter play.
        standing(Goal, (165.0, -675.0), SOUTH),
        standing(Goal, (165.0, -615.0), NORTH),
    ]
};

const fn standing(kind: BuildingKind, at: Point, towards: Point) -> Standing {
    Standing { kind, at, towards }
}

/// What people planted in rows.
pub(super) const FIELDS: [Field; 0] = [];

/// Where the main street meets the good road.
const LELE: Point = (0.0, 20.0);
/// Where the national road comes from the coast, and where it leaves for the high grassland.
const COAST: Point = (-265.0, 960.0);
const GRASSLAND: Point = (-90.0, -790.0);

pub(super) fn plan() -> Plan {
    // Without its streets no test of the maps passes, so a broken file never leaves this computer.
    let lanes = drawn::town(STREETS).map(|town| town.lanes).unwrap_or_default();
    let ends = || lanes.iter().flatten().flat_map(|it| [(it.from, it.to), (it.to, it.from)]);
    let gate = |at, to| {
        let next = ends().find_map(|(one, other)| (one == at).then_some(other));
        next.map(|next| Gate::new(at, next, to))
    };
    let gates = [gate(COAST, Region::FirstRoad), gate(GRASSLAND, Region::SecondRoad)];
    let zones = zones();
    let bump = |z| SpeedBump { kind: BumpKind::Laid, at: (0.0, z), ahead: (0.0, 1.0) };
    Plan {
        open: ground_beside(&lanes, 40.0, &zones.map(|zone| zone.area)),
        zones: zones.to_vec(),
        // The central market.
        places: vec![Place { kind: PlaceKind::SmallMarket, at: MARKET }],
        lit: vec![LELE, MARKET, (0.0, -62.0), (0.0, 180.0)],
        // Before the crossroads, on both sides.
        bumps: vec![bump(-22.0), bump(56.0)],
        gates: gates.into_iter().flatten().collect(),
        lanes,
        kiosk: Some((16.0, 66.0)),
        workshop: Some((-16.0, -24.0)),
        hills: Vec::new(),
        land: GROUND.clone(),
        rivers: map::brooks(LAND).unwrap_or_default(),
    }
}

/// On the street of the traders, before the gate of the central market.
const MARKET: Point = (62.0, 120.6);

/// The neighbourhoods. A house stands in one of them as a whole, so they are large, and together they
/// have nearly every street.
///
/// The town stands on the black earth of the volcano. Rain washed it off the hills and the slopes in the
/// west, and water stands in the south.
fn zones() -> [Zone; 16] {
    let zone = |low, high, layout, soil| Zone { area: Area { low, high }, layout, soil };
    [
        // Lele, the market and the quarter of the station.
        zone((-370.0, -120.0), (90.0, 140.0), Layout::Mixed, Soil::Volcanic),
        zone((90.0, 20.0), (190.0, 140.0), Layout::Mixed, Soil::Volcanic),
        // The plateau.
        zone((-370.0, -300.0), (90.0, -120.0), Layout::Winding, Soil::RedClay),
        // The cathedral, and the houses around it.
        zone((90.0, -300.0), (270.0, 20.0), Layout::Winding, Soil::RedClay),
        zone((270.0, -340.0), (350.0, -160.0), Layout::Winding, Soil::RedClay),
        // The quarters with numbers.
        zone((190.0, 20.0), (570.0, 460.0), Layout::Mixed, Soil::Volcanic),
        // The north.
        zone((-290.0, -740.0), (170.0, -300.0), Layout::Winding, Soil::Volcanic),
        zone((170.0, -800.0), (390.0, -380.0), Layout::Winding, Soil::Volcanic),
        // The slopes in the west, and the stores beside the national road.
        zone((-610.0, -620.0), (-290.0, -300.0), Layout::Winding, Soil::RedClay),
        zone((-510.0, -300.0), (-370.0, -180.0), Layout::Winding, Soil::RedClay),
        zone((-510.0, -120.0), (-370.0, 140.0), Layout::Mixed, Soil::Volcanic),
        zone((-510.0, 140.0), (-270.0, 500.0), Layout::Mixed, Soil::Volcanic),
        // The low ground in the south.
        zone((-270.0, 140.0), (190.0, 580.0), Layout::Winding, Soil::ValleyClay),
        zone((190.0, 460.0), (510.0, 640.0), Layout::Winding, Soil::ValleyClay),
        zone((-230.0, 580.0), (-10.0, 820.0), Layout::Winding, Soil::ValleyClay),
        zone((-10.0, 580.0), (190.0, 660.0), Layout::Winding, Soil::ValleyClay),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        destination::Destinations,
        map::{Building, Hill, Life, Lot, Map, Street},
    };

    /// The two heights of each short part of a line on the map, and how long that part is.
    fn climbs(map: &Map, from: Point, to: Point) -> Vec<(f32, f32, f32)> {
        let length = (to.0 - from.0).hypot(to.1 - from.1);
        let steps = (length / 5.0).ceil().max(1.0);
        let up = |step: u16| {
            let share = f32::from(step) / steps;
            map.lifts(from.0 + (to.0 - from.0) * share, from.1 + (to.1 - from.1) * share)
        };
        (0..steps as u16).map(|step| (up(step), up(step + 1), length / steps)).collect()
    }

    #[test]
    fn a_tired_engine_climbs_every_street() {
        let map = Map::of(Region::MountainTown, 21);
        for street in &map.streets {
            for (from, to, length) in climbs(&map, street.from, street.to) {
                let steep = (to - from).abs() / length;
                assert!(steep < Hill::STEEPEST, "{steep} on {:?}", street.from);
            }
        }
    }

    #[test]
    fn houses_stand_in_the_valleys_and_up_on_the_ridges() {
        let map = Map::of(Region::MountainTown, 21);
        let ups = map.buildings().into_iter().map(|it| it.area.middle());
        let mut ups: Vec<f32> = ups.map(|(x, z)| map.lifts(x, z)).collect();
        ups.sort_by(f32::total_cmp);
        let (low, high) = (ups[ups.len() / 20], ups[ups.len() * 19 / 20]);
        assert!(high - low > 30.0, "from {low} to {high} m");
    }

    #[test]
    fn every_brook_runs_down_and_none_of_its_water_leans() {
        let map = Map::of(Region::MountainTown, 21);
        assert_eq!(map.waters.rivers.len(), 5);
        for river in &map.waters.rivers {
            for ends in river.points().windows(2) {
                for (from, to, _) in climbs(&map, ends[0], ends[1]) {
                    assert!(to < from + 0.02, "the water climbs from {from} to {to} m at {ends:?}");
                }
                let [(x, z), (to_x, to_z)] = [ends[0], ends[1]];
                let length = (to_x - x).hypot(to_z - z);
                let aside = |away: f32| {
                    map.lifts(x - (to_z - z) / length * away, z + (to_x - x) / length * away)
                };
                let leans = (aside(2.0) - aside(-2.0)).abs() / 4.0;
                assert!(leans < 0.08, "it leans by {leans} at {ends:?}");
            }
        }
    }

    #[test]
    fn the_file_of_the_streets_is_whole() {
        assert!(drawn::town(STREETS).is_ok_and(|town| town.lanes.len() > 200));
        assert_eq!(plan().gates.len(), 2);
    }

    #[test]
    fn the_market_and_every_lamp_are_on_a_street() {
        let Plan { lanes, lit, .. } = plan();
        for (x, z) in lit {
            let near = |it: &Street| {
                let place = it.locate(x, z);
                place.across.abs() < 1.0 && place.beyond < 1.0
            };
            assert!(lanes.iter().flatten().any(near), "{x}, {z}");
        }
    }

    #[test]
    fn houses_stand_everywhere_in_the_town() {
        let map = Map::of(Region::MountainTown, 21);
        let buildings = map.buildings();
        // Nobody lives beside the open roads out of the town.
        for street in map.streets.iter().filter(|it| it.life != Life::OpenRoad) {
            let (x, z) = street.place(1.0, street.length() / 2.0, 0.0);
            let near = |it: &Building| it.area.distance(x, z) < 30.0;
            assert!(buildings.iter().any(near), "nobody lives near {x}, {z}");
        }
    }

    #[test]
    fn everything_that_stands_there_has_ground_under_it() {
        let map = Map::of(Region::MountainTown, 21);
        for Standing { kind, at, towards } in STANDING {
            let (width, depth, _) = kind.size();
            let half = (width / 2.0, depth / 2.0);
            let lot = Lot::around(at, half, (towards.1, -towards.0));
            for (x, z) in lot.corners() {
                assert!(map.has_ground(x, z), "{kind:?}: {x}, {z}");
            }
        }
        // The whole pitch between the two goals too.
        for (x, z) in (-675..=-615).step_by(5).flat_map(|z| [145, 165, 185].map(|x| (x, z))) {
            assert!(map.has_ground(x as f32, z as f32), "{x}, {z}");
        }
    }

    #[test]
    fn no_tree_or_high_grass_grows_on_the_pitch() {
        let map = Map::of(Region::MountainTown, 21);
        let grove = crate::grove::Groves::of(&map);
        let around = Area { low: (147.0, -675.0), high: (183.0, -615.0) };
        let on_it = |it: &crate::grove::Plant| around.contains(it.at.0, it.at.1);
        assert!(!grove.trees(&around).iter().any(on_it), "a tree");
        assert!(!grove.low_plants(&around).iter().any(on_it), "high grass");
    }

    #[test]
    fn nobody_builds_before_the_doors_of_the_churches() {
        let buildings = Map::of(Region::MountainTown, 21).buildings();
        let is_a_church =
            |it: &&Standing| matches!(it.kind, BuildingKind::Cathedral | BuildingKind::RoundChurch);
        for church in STANDING.iter().filter(is_a_church) {
            let (_, depth, _) = church.kind.size();
            for step in 2..=14_u8 {
                let ahead = depth / 2.0 + f32::from(step);
                let x = church.at.0 + church.towards.0 * ahead;
                let z = church.at.1 + church.towards.1 * ahead;
                let near = buildings.iter().find(|it| it.area.distance(x, z) < 2.0);
                assert!(near.is_none_or(|it| it.kind == church.kind), "{near:?}");
            }
        }
    }

    #[test]
    fn a_ride_through_the_town_takes_more_than_a_minute() {
        // A careful driver rides about 10 metres each second.
        let map = Map::of(Region::MountainTown, 21);
        let metres = Destinations::of(&map).metres((-335.0, -150.0), (480.0, 650.0));
        assert!(metres > 900.0, "{metres} m from the plateau to the last quarter");
    }

    #[test]
    fn two_ways_lead_to_every_quarter() {
        let map = Map::of(Region::MountainTown, 21);
        for zone in zones() {
            let is_inside = |(x, z): Point| zone.area.grown(-1.0).contains(x, z);
            let ways = map.streets.iter().filter(|it| is_inside(it.from) != is_inside(it.to));
            assert!(ways.count() >= 2, "{:?}", zone.area);
        }
    }
}
