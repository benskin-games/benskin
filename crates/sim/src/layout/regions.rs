//! The maps outside the large town. Each one has its own file, so that several people can build at
//! the same time. `docs/reference/town-plan.md` says who has what.

use super::{Field, Point, Standing, drawn, lane};
use crate::{
    map::{Area, Hill, Life, Lot, Map, Place, SpeedBump, Street, Zone},
    region::{Gate, Region, RegionKind},
    shortcut,
    water::{River, Waters},
};

mod first_road;
mod forest_village;
mod market_town;
mod mountain_town;
mod second_road;
mod slope_town;

/// Everything that one file says about its map.
pub(super) struct Plan {
    /// Its neighbourhoods. A road has one zone too: it gives the ground its earth.
    pub(super) zones: Vec<Zone>,
    /// The ground outside of them. No two areas overlap.
    pub(super) open: Vec<Area>,
    pub(super) places: Vec<Place>,
    /// Its streets, lane by lane.
    pub(super) lanes: Vec<Vec<Street>>,
    /// The crossroads with street lamps.
    pub(super) lit: Vec<Point>,
    pub(super) bumps: Vec<SpeedBump>,
    pub(super) gates: Vec<Gate>,
    /// Where a driver deposits money: 16 m east of a street along `z`, which it looks at.
    pub(super) kiosk: Option<Point>,
    /// Where they repair the bike: 16 m west of such a street.
    pub(super) workshop: Option<Point>,
    pub(super) hills: Vec<Hill>,
    /// Its rivers. Roads that cross them get a bridge. No hill reaches one.
    pub(super) rivers: Vec<River>,
}

/// The map of this region.
pub(crate) fn map(region: Region, seed: u32) -> Map {
    let plan = match region {
        Region::LargeTown => super::large_town::plan(),
        Region::FirstRoad => first_road::plan(),
        Region::MountainTown => mountain_town::plan(),
        Region::SecondRoad => second_road::plan(),
        Region::MarketTown => market_town::plan(),
        Region::ForestVillage => forest_village::plan(seed),
        Region::SlopeTown => slope_town::plan(),
    };
    let ground: Vec<Area> = plan.zones.iter().map(|zone| zone.area).chain(plan.open).collect();
    let mut streets = super::numbered(plan.lanes);
    // Everyone who asks for the quality of a road expects the main ones first.
    streets.sort_by_key(|street| !street.main);
    let waters = match region {
        Region::ForestVillage => forest_village::waters(&streets),
        _ => Waters::new(plan.rivers, &[]).with_bridges(&streets, &[]),
    };
    let waters = waters.on(ground.iter().flat_map(Area::squares));
    let mut map = Map {
        region,
        seed,
        zones: plan.zones,
        ground,
        places: plan.places,
        streets,
        lit: plan.lit,
        bumps: plan.bumps,
        shortcuts: Vec::new(),
        waters,
        gates: plan.gates,
        kiosk: plan.kiosk,
        workshop: plan.workshop,
        hills: plan.hills,
    };
    if region == Region::LargeTown {
        // One piece, so that a house may stand where two parts of the town meet.
        map.ground = vec![super::large_town::GROUND];
        let squares = map.ground.iter().flat_map(Area::squares);
        map.waters = super::waters(&map.streets).on(squares);
    }
    // They go where the houses leave room. Nobody lives in rows along the open road, and around a
    // village a rider can go anywhere.
    if region.kind() == RegionKind::Town {
        map.shortcuts = shortcut::places::find(&map);
    }
    map
}

/// What the file of this map puts at one spot each. The large town has its quarters
/// for that, and in the forest nothing has such a spot.
pub(super) fn standing(region: Region) -> &'static [Standing] {
    match region {
        Region::LargeTown | Region::ForestVillage => &[],
        Region::FirstRoad => &first_road::STANDING,
        Region::MountainTown => &mountain_town::STANDING,
        Region::SecondRoad => &second_road::STANDING,
        Region::MarketTown => &market_town::STANDING,
        Region::SlopeTown => &slope_town::STANDING,
    }
}

/// The middle of each group of houses that stands alone in the forest.
pub(crate) fn hamlets(region: Region) -> &'static [Point] {
    if region == Region::ForestVillage { &forest_village::HAMLETS } else { &[] }
}

/// The fields that the file of this map has.
pub(super) fn fields(region: Region) -> &'static [Field] {
    match region {
        Region::LargeTown | Region::ForestVillage => &[],
        Region::FirstRoad => &first_road::FIELDS,
        Region::MountainTown => &mountain_town::FIELDS,
        Region::SecondRoad => &second_road::FIELDS,
        Region::MarketTown => &market_town::FIELDS,
        Region::SlopeTown => &slope_town::FIELDS,
    }
}

/// The width of a square of the ground, in metres. Its borders lie at 10 metres past a multiple of
/// it along `x`, and at a multiple of it along `z`: in the large town too.
const SQUARE: f32 = 20.0;

/// The ground up to `reach` metres from the middle of these streets, in whole squares, but for what
/// `taken` has already. The areas never overlap.
fn ground_beside(lanes: &[Vec<Street>], reach: f32, taken: &[Area]) -> Vec<Area> {
    let lots: Vec<Lot> =
        lanes.iter().flatten().map(|street| street.area(0.0).grown(reach)).collect();
    let corners = lots.iter().flat_map(Lot::corners);
    let (mut low, mut high) = ((f32::MAX, f32::MAX), (f32::MIN, f32::MIN));
    for (x, z) in corners {
        low = (low.0.min(x), low.1.min(z));
        high = (high.0.max(x), high.1.max(z));
    }
    let (first, last) = (((low.0 - 10.0) / SQUARE).floor() as i32, (high.0 / SQUARE).ceil() as i32);
    let (back, front) = ((low.1 / SQUARE).floor() as i32, (high.1 / SQUARE).ceil() as i32);
    let mut areas: Vec<Area> = Vec::new();
    for row in back..front {
        let z = row as f32 * SQUARE;
        let square = |column: i32| {
            let x = column as f32 * SQUARE + 10.0;
            Area { low: (x, z), high: (x + SQUARE, z + SQUARE) }
        };
        let is_taken = |it: &Area| taken.iter().any(|area| area.overlaps(it));
        let is_beside = |it: &Area| lots.iter().any(|lot| lot.overlaps(it)) || is_taken(it);
        // A gap of one square between two others leaves no room for the bank at the edge.
        let is_gap = |it: &Area| {
            let next = |x: f32, z: f32| {
                let moved = |at: Point| (at.0 + x * SQUARE, at.1 + z * SQUARE);
                is_beside(&Area { low: moved(it.low), high: moved(it.high) })
            };
            (next(-1.0, 0.0) && next(1.0, 0.0)) || (next(0.0, -1.0) && next(0.0, 1.0))
        };
        let is_ground = |it: &Area| !is_taken(it) && (is_beside(it) || is_gap(it));
        let mut parts: Vec<Area> = Vec::new();
        for next in (first..last).map(square).filter(is_ground) {
            match parts.last_mut() {
                Some(part) if part.high.0 == next.low.0 => part.high = next.high,
                _ => parts.push(next),
            }
        }
        for part in parts {
            // The same part of the row before: one area for both.
            let before = areas
                .iter_mut()
                .find(|it| it.high.1 == z && it.low.0 == part.low.0 && it.high.0 == part.high.0);
            match before {
                Some(before) => before.high.1 = part.high.1,
                None => areas.push(part),
            }
        }
    }
    areas
}

/// How far the ground goes on both sides of a road between two towns, in metres.
const BESIDE_A_ROAD: f32 = 40.0;
