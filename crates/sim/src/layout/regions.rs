//! The maps outside the large town. Each one has its own file, so that several people can build at
//! the same time. `docs/reference/town-plan.md` says who has what.

use super::{Field, Point, Standing, drawn, lane};
use crate::{
    map::{
        Area, Days, Hill, Land, Life, Lot, Map, Place, SpeedBump, Street, Zone, end_in_tracks,
        join_the_towns,
    },
    region::{Gate, Region, RegionKind, RoadVillage},
    shortcut,
    water::{River, Waters},
};

mod first_road;
mod forest_village;
mod lake_town;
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
    pub(super) land: Option<Land>,
    /// Its rivers. Roads that cross them get a bridge.
    pub(super) rivers: Vec<River>,
}

/// The map of this region.
pub(crate) fn map(region: Region, seed: u32) -> Map {
    let mut plan = match region {
        Region::LargeTown => super::large_town::plan(),
        Region::FirstRoad => first_road::plan(),
        Region::MountainTown => mountain_town::plan(),
        Region::SecondRoad => second_road::plan(),
        Region::MarketTown => market_town::plan(),
        Region::ForestVillage => forest_village::plan(seed),
        Region::SlopeTown => slope_town::plan(),
        Region::LakeTown => lake_town::plan(),
    };
    let ground: Vec<Area> = plan.zones.iter().map(|zone| zone.area).chain(plan.open).collect();
    super::bridge_ends::meet_beside_the_bridges(&mut plan.lanes, &plan.rivers);
    let mut streets = super::numbered(plan.lanes);
    // Everyone who asks for the quality of a road expects the main ones first.
    streets.sort_by_key(|street| !street.main);
    end_in_tracks(&mut streets, &plan.gates);
    join_the_towns(&mut streets, &plan.gates);
    let waters = match region {
        Region::ForestVillage => forest_village::waters(&streets),
        Region::LakeTown => lake_town::waters(&streets),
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
        land: plan.land,
        days: Days::default(),
        sees: Default::default(),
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
    if region == Region::LakeTown {
        // Each house over the water stands on planks of its own.
        map.waters = map.waters.clone().with_yards(&map.buildings());
    }
    map
}

/// What the file of this map puts at one spot each. The large town has its quarters
/// for that, and in the forest nothing has such a spot.
pub(super) fn standing(region: Region) -> &'static [Standing] {
    match region {
        Region::LargeTown | Region::ForestVillage => &[],
        Region::LakeTown => &lake_town::STANDING,
        Region::FirstRoad => &first_road::STANDING,
        Region::MountainTown => &mountain_town::STANDING,
        Region::SecondRoad => &second_road::STANDING,
        Region::MarketTown => &market_town::STANDING,
        Region::SlopeTown => &slope_town::STANDING,
    }
}

/// The villages along this road, in the order of the way.
pub(crate) fn villages(region: Region) -> &'static [RoadVillage] {
    match region {
        Region::FirstRoad => &first_road::NAMED,
        Region::SecondRoad => &second_road::NAMED,
        _ => &[],
    }
}

/// The middle of each group of houses that stands alone in the forest.
pub(crate) fn hamlets(region: Region) -> &'static [Point] {
    if region == Region::ForestVillage { &forest_village::HAMLETS } else { &[] }
}

/// The fields that the file of this map has.
pub(super) fn fields(region: Region) -> &'static [Field] {
    match region {
        Region::LargeTown | Region::ForestVillage | Region::LakeTown => &[],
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
/// `taken` has already. What lies between the streets on all sides is ground too. The areas never
/// overlap.
fn ground_beside(lanes: &[Vec<Street>], reach: f32, taken: &[Area]) -> Vec<Area> {
    let lots: Vec<Lot> =
        lanes.iter().flatten().map(|street| street.area(0.0).grown(reach)).collect();
    let corners = lots.iter().flat_map(Lot::corners);
    let (mut low, mut high) = ((f32::MAX, f32::MAX), (f32::MIN, f32::MIN));
    for (x, z) in corners {
        low = (low.0.min(x), low.1.min(z));
        high = (high.0.max(x), high.1.max(z));
    }
    // One more square on each side, so that the land around the ground is in one piece.
    let (first, last) =
        (((low.0 - 10.0) / SQUARE).floor() as i32 - 1, (high.0 / SQUARE).ceil() as i32 + 1);
    let (back, front) = ((low.1 / SQUARE).floor() as i32 - 1, (high.1 / SQUARE).ceil() as i32 + 1);
    let square = |column: i32, row: i32| {
        let (x, z) = (column as f32 * SQUARE + 10.0, row as f32 * SQUARE);
        Area { low: (x, z), high: (x + SQUARE, z + SQUARE) }
    };
    let columns = (last - first) as usize;
    let number =
        |column: i32, row: i32| (row - back) as usize * columns + (column - first) as usize;
    let mut kinds = vec![Square::Outside; columns * (front - back) as usize];
    for row in back..front {
        for column in first..last {
            if taken.iter().any(|area| area.overlaps(&square(column, row))) {
                kinds[number(column, row)] = Square::Taken;
            }
        }
    }
    for lot in &lots {
        let ends = |along: fn(Point) -> f32| {
            let ends = lot.corners().map(along);
            (
                ends.iter().copied().fold(f32::MAX, f32::min),
                ends.into_iter().fold(f32::MIN, f32::max),
            )
        };
        let ((left, right), (top, bottom)) = (ends(|it| it.0), ends(|it| it.1));
        for row in (top / SQUARE).floor() as i32..(bottom / SQUARE).ceil() as i32 {
            for column in
                ((left - 10.0) / SQUARE).floor() as i32..((right - 10.0) / SQUARE).ceil() as i32
            {
                let kind = &mut kinds[number(column, row)];
                if *kind == Square::Outside && lot.overlaps(square(column, row)) {
                    *kind = Square::Ground;
                }
            }
        }
    }
    fill_the_gaps(&mut kinds, columns);
    fill_the_holes(&mut kinds, columns);
    let mut areas: Vec<Area> = Vec::new();
    for row in back..front {
        let z = row as f32 * SQUARE;
        let is_ground = |column: &i32| kinds[number(*column, row)] == Square::Ground;
        let mut parts: Vec<Area> = Vec::new();
        for next in (first..last).filter(is_ground).map(|column| square(column, row)) {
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

/// What a square of the land around a map is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Square {
    Outside,
    Ground,
    /// Another area has it.
    Taken,
}

/// Makes ground of a gap of one square between two others: it leaves no room for the bank at the edge.
fn fill_the_gaps(kinds: &mut [Square], columns: usize) {
    let before = kinds.to_vec();
    let is_beside = |at: usize| before.get(at).is_some_and(|it| *it != Square::Outside);
    for at in columns..kinds.len().saturating_sub(columns) {
        let is_gap = (is_beside(at - 1) && is_beside(at + 1))
            || (is_beside(at - columns) && is_beside(at + columns));
        if kinds[at] == Square::Outside && is_gap {
            kinds[at] = Square::Ground;
        }
    }
}

/// Makes ground of every square that has no way out between the others. `columns` squares are in a row,
/// and the first and the last row and column lie outside.
fn fill_the_holes(kinds: &mut [Square], columns: usize) {
    let mut is_out = vec![false; kinds.len()];
    let mut next = vec![0];
    while let Some(at) = next.pop() {
        if kinds[at] != Square::Outside || std::mem::replace(&mut is_out[at], true) {
            continue;
        }
        let column = at % columns;
        next.extend((column > 0).then(|| at - 1));
        next.extend((column + 1 < columns).then_some(at + 1));
        next.extend(at.checked_sub(columns));
        next.extend((at + columns < kinds.len()).then_some(at + columns));
    }
    for (kind, is_out) in kinds.iter_mut().zip(is_out) {
        if *kind == Square::Outside && !is_out {
            *kind = Square::Ground;
        }
    }
}

/// How far the ground goes on both sides of a road between two towns, in metres.
const BESIDE_A_ROAD: f32 = 40.0;
