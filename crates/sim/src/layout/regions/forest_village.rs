//! The village in the forest: groups of houses about one minute of riding apart. Only paths join
//! them, one metre wide, and wooden bridges lead over the rivers. All the rest is forest, so the
//! map is one large area, and a rider can leave the path anywhere. The groups stand on ridges and in the
//! valleys between them.

use std::sync::LazyLock;

use fastrand::Rng;

use super::{Area, Life, Plan, Point, Region, Street, Zone, lane};
use crate::{
    map::{self, Land, Layout},
    region::Gate,
    soil::Soil,
    water::{River, Waters},
};

/// The whole forest.
const FOREST: Area = Area { low: (-970.0, -980.0), high: (970.0, 980.0) };
/// The yard in the middle of each group of houses.
pub(super) const HAMLETS: [Point; 20] = [
    (-620.0, -800.0),
    (-170.0, -840.0),
    (330.0, -790.0),
    (800.0, -820.0),
    (-830.0, -380.0),
    (-400.0, -430.0),
    (60.0, -410.0),
    (520.0, -360.0),
    (870.0, -420.0),
    (-480.0, 10.0),
    (0.0, 0.0),
    (440.0, 60.0),
    (860.0, 20.0),
    (-790.0, 420.0),
    (-310.0, 450.0),
    (170.0, 440.0),
    (620.0, 480.0),
    (-560.0, 850.0),
    (-60.0, 860.0),
    (420.0, 850.0),
];
/// Which groups a path joins, by their place in the list. Two ways lead to each of them.
const PATHS: [(usize, usize); 30] = [
    (0, 1),
    (1, 2),
    (2, 3),
    (0, 4),
    (1, 5),
    (2, 7),
    (3, 8),
    (4, 5),
    (5, 6),
    (6, 7),
    (7, 8),
    (5, 9),
    (6, 10),
    (7, 11),
    (8, 12),
    (9, 10),
    (10, 11),
    (11, 12),
    (9, 13),
    (9, 14),
    (10, 15),
    (11, 16),
    (13, 14),
    (14, 15),
    (15, 16),
    (13, 17),
    (14, 18),
    (17, 18),
    (18, 19),
    (16, 19),
];
/// Its ridges and valleys, the great river and its brooks. A bike gets through the brooks.
const LAND: &str = include_str!("../../../../../data/relief/forest-village.toml");
static GROUND: LazyLock<Option<Land>> = LazyLock::new(|| Land::drawn(LAND).ok());

/// The group where the path to the other towns starts, and the end of that path.
const WAY_OUT: (usize, Point) = (18, (-60.0, 965.0));

/// How far the houses of a group stand along each of its paths.
const YARD: f32 = 44.0;
/// Distance between two bends of a path in the forest, about.
const BENDS_EVERY: f32 = 52.0;
/// How far a bend lies beside the straight way, at most.
const BENDS_BY: f32 = 22.0;
/// How far a path goes straight on, on both sides of the middle of a river.
const BESIDE_A_RIVER: f32 = 19.2;
/// The state of the paths: nobody repairs them, but nothing heavy uses them.
const QUALITY: f32 = 0.35;

pub(super) fn plan(seed: u32) -> Plan {
    let mut rng = Rng::with_seed(u64::from(seed) ^ 0xf0e5);
    let rivers = rivers();
    let mut lanes = Vec::new();
    for ends in PATHS.map(|(from, to)| (HAMLETS[from], HAMLETS[to])) {
        lanes.push(path(ends, &rivers, &mut rng));
    }
    let (from, end) = WAY_OUT;
    let out = [HAMLETS[from], towards(HAMLETS[from], end, YARD), end];
    lanes.push(vec![piece(out[0], out[1], Life::Hamlet), piece(out[1], out[2], Life::Forest)]);
    Plan {
        zones: vec![Zone { area: FOREST, layout: Layout::Winding, soil: Soil::RedClay }],
        open: Vec::new(),
        places: Vec::new(),
        lanes,
        lit: Vec::new(),
        bumps: Vec::new(),
        gates: vec![Gate::new(end, out[1], Region::FirstRoad)],
        kiosk: None,
        workshop: None,
        hills: Vec::new(),
        land: GROUND.clone(),
        rivers: Vec::new(),
    }
}

fn rivers() -> Vec<River> {
    // The noise in their width goes by the metres of the country, as on the next map.
    map::brooks_in_the_country(LAND, Region::ForestVillage.laid()).unwrap_or_default()
}

/// The rivers, and a bridge wherever one of these paths crosses them.
pub(super) fn waters(streets: &[Street]) -> Waters {
    Waters::new(rivers(), &[]).with_bridges(streets, &[])
}

/// Where the straight way between two groups crosses a river first, and the direction straight
/// across the river there. No way crosses more than one river.
fn over(rivers: &[River], from: Point, to: Point) -> Option<(Point, Point)> {
    let way = minus(to, from);
    let mut parts = rivers.iter().flat_map(|river| river.points().windows(2));
    parts.find_map(|ends| {
        let (gap, flow) = (minus(ends[0], from), minus(ends[1], ends[0]));
        let turn = way.0 * flow.1 - way.1 * flow.0;
        let on_the_way = (gap.0 * flow.1 - gap.1 * flow.0) / turn;
        let on_the_river = (gap.0 * way.1 - gap.1 * way.0) / turn;
        let both = (0.0..1.0).contains(&on_the_way) && (0.0..1.0).contains(&on_the_river);
        let long = length(flow).copysign(turn);
        let at = (from.0 + way.0 * on_the_way, from.1 + way.1 * on_the_way);
        both.then_some((at, (flow.1 / long, -flow.0 / long)))
    })
}

fn piece(from: Point, to: Point, life: Life) -> Street {
    Street::new(from, to, QUALITY, life).path()
}

/// The place this far from one point on the way to another.
fn towards(from: Point, to: Point, metres: f32) -> Point {
    let way = minus(to, from);
    let share = metres / length(way);
    (from.0 + way.0 * share, from.1 + way.1 * share)
}

/// A path between the yards of two groups. It winds through the forest between their last houses.
fn path((from, to): (Point, Point), rivers: &[River], rng: &mut Rng) -> Vec<Street> {
    let (leaves, comes) = (towards(from, to, YARD), towards(to, from, YARD));
    let mut points = vec![leaves];
    if let Some(((x, z), ahead)) = over(rivers, from, to) {
        let place = |along: f32| (x + ahead.0 * along, z + ahead.1 * along);
        let (before, after) = (place(-BESIDE_A_RIVER), place(BESIDE_A_RIVER));
        points.extend(winding(leaves, before, rng));
        points.extend([before, after]);
        points.extend(winding(after, comes, rng));
    } else {
        points.extend(winding(leaves, comes, rng));
    }
    points.push(comes);
    let mut streets = vec![piece(from, leaves, Life::Hamlet)];
    streets.extend(lane(&points, QUALITY, Life::Forest).into_iter().map(Street::path));
    streets.push(piece(comes, to, Life::Hamlet));
    streets
}

/// The bends of a path between two places, without the two.
fn winding(from: Point, to: Point, rng: &mut Rng) -> Vec<Point> {
    let way = minus(to, from);
    let long = dot(way, way).sqrt();
    let parts = (long / BENDS_EVERY).round().max(1.0) as u16;
    let bends = (1..parts).map(|bend| {
        let share = f32::from(bend) / f32::from(parts);
        let by = aside(rng, BENDS_BY) / long;
        (from.0 + way.0 * share - way.1 * by, from.1 + way.1 * share + way.0 * by)
    });
    bends.collect()
}

fn minus(one: Point, other: Point) -> Point {
    (one.0 - other.0, one.1 - other.1)
}

fn dot(one: Point, other: Point) -> f32 {
    one.0 * other.0 + one.1 * other.1
}

fn length(of: Point) -> f32 {
    dot(of, of).sqrt()
}

/// A number between `-most` and `most`.
fn aside(rng: &mut Rng, most: f32) -> f32 {
    most * (2.0 * rng.f32() - 1.0)
}

#[cfg(test)]
mod tests;
