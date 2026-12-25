//! The village in the forest: groups of houses about one minute of riding apart. Only paths join
//! them, one metre wide, and wooden bridges lead over the rivers. All the rest is forest, so the
//! map is one large area, and a rider can leave the path anywhere.

use fastrand::Rng;

use super::{Area, Life, Plan, Point, Region, Street, Zone, lane};
use crate::{
    layout::{aside, dot, length, minus},
    map::Layout,
    region::Gate,
    river::{Bridge, River, Rivers},
    soil::Soil,
};

/// The whole forest.
const FOREST: Area = Area { low: (-970.0, -980.0), high: (970.0, 980.0) };
/// The yard in the middle of each group of houses.
const HAMLETS: [Point; 20] = [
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
/// The river, from the west down to the south.
const RIVER: [Point; 18] = [
    (-985.0, -610.0),
    (-760.0, -585.0),
    (-520.0, -620.0),
    (-290.0, -640.0),
    (-60.0, -600.0),
    (140.0, -620.0),
    (260.0, -520.0),
    (300.0, -400.0),
    (270.0, -240.0),
    (215.0, -110.0),
    (235.0, 30.0),
    (300.0, 170.0),
    (380.0, 250.0),
    (400.0, 420.0),
    (340.0, 600.0),
    (210.0, 740.0),
    (180.0, 880.0),
    (190.0, 985.0),
];
/// A smaller one that flows into it from the east.
const STREAM: [Point; 5] =
    [(985.0, 250.0), (780.0, 235.0), (600.0, 270.0), (480.0, 250.0), (380.0, 250.0)];
/// Half the width of the beds of the two.
const BEDS: (f32, f32) = (5.0, 2.5);

/// The group where the path to the other towns starts, and the end of that path.
const WAY_OUT: (usize, Point) = (18, (-60.0, 965.0));

/// How far the houses of a group stand along each of its paths.
const YARD: f32 = 44.0;
/// Distance between two bends of a path in the forest, about.
const BENDS_EVERY: f32 = 52.0;
/// How far a bend lies beside the straight way, at most.
const BENDS_BY: f32 = 22.0;
/// How far a path goes straight on, before a bridge and after it.
const BEFORE_A_BRIDGE: f32 = 10.0;
/// The state of the paths: nobody repairs them, but nothing heavy uses them.
const QUALITY: f32 = 0.35;

pub(super) fn plan(seed: u32) -> Plan {
    let mut rng = Rng::with_seed(u64::from(seed) ^ 0xf0e5);
    let rivers = rivers();
    let mut lanes = Vec::new();
    for ends in PATHS.map(|(from, to)| (HAMLETS[from], HAMLETS[to])) {
        lanes.push(path(ends, &rivers.rivers, &mut rng));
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
    }
}

/// The rivers, and a bridge wherever a path needs one.
pub(super) fn rivers() -> Rivers {
    let (wide, narrow) = BEDS;
    let rivers = vec![
        River { points: RIVER.to_vec(), half_width: wide },
        River { points: STREAM.to_vec(), half_width: narrow },
    ];
    let bridges = PATHS.iter().filter_map(|&(from, to)| over(&rivers, HAMLETS[from], HAMLETS[to]));
    let bridges = bridges.collect();
    Rivers { rivers, bridges }
}

/// The bridge on the way between two groups. No way crosses more than one river.
fn over(rivers: &[River], from: Point, to: Point) -> Option<Bridge> {
    rivers.iter().find_map(|river| river.crossed_by(from, to))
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
    if let Some(bridge) = over(rivers, from, to) {
        let [near, far] = bridge.ends();
        let straight = bridge.half_length + BEFORE_A_BRIDGE;
        let (before, after) = (bridge.point(-straight), bridge.point(straight));
        points.extend(winding(leaves, before, rng));
        points.extend([before, near, far, after]);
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

#[cfg(test)]
mod tests;
