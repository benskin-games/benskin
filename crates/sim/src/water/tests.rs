//! The water of the large town, and ground that is cut along water.

use super::*;
use crate::{clutter, map::Map, relief::Relief, spots::Places, waiting::WaitingPlaces};

mod lake;

/// The town that the game shows.
fn town() -> Map {
    Map::first(21)
}

/// The middle of the river every few metres, off its two ends.
fn along(river: &River) -> impl Iterator<Item = Point> {
    let points = river.points();
    points[1..points.len() - 1].iter().copied()
}

/// Straight down a square: a river 10 m wide, and beside it a square that is dry.
fn one_river() -> Waters {
    let river = River::through(&[(0.0, -50.0), (0.0, 50.0)], 5.0, 3.0, 3.0);
    Waters::new(vec![river], &[])
}

#[test]
fn a_river_is_deep_in_the_middle_and_dry_beside_its_bank() {
    let waters = one_river();
    assert_eq!(waters.depth(0.0, 0.0), 3.0);
    let reach = waters.rivers[0].reach();
    for side in [-1.0, 1.0] {
        let (shallow, bank) = (waters.depth(side * 3.9, 0.0), waters.bed(side * 7.0, 0.0));
        assert!((0.0..1.5).contains(&shallow), "{shallow}");
        assert!((LEVEL..0.0).contains(&bank), "{bank}");
        assert_eq!(waters.bed(side * (reach + 0.1), 0.0), 0.0);
    }
}

#[test]
fn a_river_opens_before_the_sea() {
    let line = [(0.0, 0.0), (0.0, 200.0), (0.0, 600.0)];
    let river = River::with_mouth(&line, (5.0, 3.0, 3.0), (23.0, 300.0));
    let wide: Vec<f32> = river.edges().iter().map(|it| it.0 + it.1).collect();
    assert!(wide[..wide.len() / 3].iter().all(|it| *it < 14.0), "{wide:?}");
    assert!(wide[wide.len() - 1] > 36.0, "{wide:?}");
}

#[test]
fn a_river_is_fast_in_the_middle_and_on_the_outside_of_a_bend() {
    // It turns to the left, so its outside is on the right.
    let line = [(0.0, 0.0), (0.0, 80.0), (40.0, 150.0), (120.0, 170.0)];
    let waters = Waters::new(vec![River::through(&line, 5.0, 3.0, 3.0)], &[]);
    let speeds = |x: f32, z: f32| {
        let reach = waters.reach_at(x, z).expect("a river");
        let ahead = reach.at(x, z).ahead;
        [-3.0, 0.0, 3.0].map(|aside| reach.at(x - ahead.1 * aside, z + ahead.0 * aside).speed())
    };
    let [left, middle, right] = speeds(0.0, 20.0);
    assert!(middle > 0.95 && left < 0.9 && right < 0.9, "{left}, {middle}, {right}");
    let points = waters.rivers[0].points();
    let (x, z) = points[points.len() / 2];
    let [left, _, right] = speeds(x, z);
    assert!(right > left + 0.1, "{left}, {right}");
}

#[test]
fn a_shallow_river_is_wild_and_a_deep_one_is_calm() {
    let mut rivers = town().waters.rivers;
    rivers.sort_by(|one, other| one.depth.total_cmp(&other.depth));
    let wild: Vec<f32> = rivers.iter().map(River::wild).collect();
    assert!(wild.is_sorted_by(|one, next| one > next), "{wild:?}");
    assert!(wild[0] > 0.9 && wild[wild.len() - 1] < 0.1, "{wild:?}");
}

#[test]
fn the_brook_meets_the_large_river_once() {
    let waters = town().waters;
    let [meeting] = waters.meetings()[..] else { panic!("{:?}", waters.meetings()) };
    let large = waters.rivers.iter().max_by(|one, other| one.depth.total_cmp(&other.depth));
    let large = large.expect("a river");
    assert!(large.course.distance(meeting.at.0, meeting.at.1) == 0.0, "{meeting:?}");
    // The large river flows to the south, and the brook comes from the east.
    assert!(!meeting.is_on_the_right && meeting.along > 300.0, "{meeting:?}");
}

#[test]
fn two_rivers_flow_into_the_sea() {
    let waters = town().waters;
    let mouths = waters.mouths();
    assert_eq!(mouths.len(), 2, "{mouths:?}");
    for Mouth { at: (x, z), half_width } in mouths {
        assert!((0.0..15.0).contains(&waters.out_at_sea(x, z)), "{x}, {z}");
        assert!(half_width > 0.5, "{half_width} m");
    }
}

#[test]
fn what_floats_does_not_jump_between_two_parts_of_a_river() {
    for river in town().waters.rivers {
        let points = river.points().to_vec();
        let waters = Waters::new(vec![river], &[]);
        for ends in points.windows(2) {
            let (x, z) = ends[1];
            let along = |share: f32| {
                let (x, z) = (x + (x - ends[0].0) * share, z + (z - ends[0].1) * share);
                waters.reach_at(x, z).map_or(0.0, |it| it.at(x, z).along)
            };
            assert!((along(0.01) - along(-0.01)).abs() < 0.5, "a jump at {x}, {z}");
        }
    }
}

#[test]
fn a_map_without_water_is_dry() {
    let waters = Waters::default();
    assert!(waters.is_empty());
    assert_eq!(waters.bed(3.0, 4.0), 0.0);
    assert!(!waters.is_near(3.0, 4.0, 1000.0));
}

#[test]
fn the_town_has_a_wide_deep_river_a_shallow_one_and_a_narrow_deep_one() {
    let rivers = town().waters.rivers;
    let sizes: Vec<_> =
        rivers.iter().map(|river| (river.half_width * 2.0, river.is_shallow())).collect();
    assert_eq!(sizes, [(10.0, false), (2.0, true), (2.0, false)]);
}

#[test]
fn the_brook_joins_the_large_river_and_the_two_deep_ones_end_in_the_sea() {
    let waters = town().waters;
    let mouth = |river: &River| *river.points().last().expect("a river has points");
    let [large, brook, narrow] = &waters.rivers[..] else { panic!("the town has three rivers") };
    let (x, z) = mouth(brook);
    assert!(large.course.distance(x, z) == 0.0, "the brook ends at {x}, {z}");
    for river in [large, narrow] {
        let (x, z) = mouth(river);
        let sea = waters.sea.as_ref().expect("the town has a sea");
        assert!(sea.height(x, z) < LEVEL, "a river ends on the beach at {x}, {z}");
    }
}

#[test]
fn all_along_a_river_the_water_is_as_deep_as_promised() {
    let waters = town().waters;
    for river in &waters.rivers {
        for (x, z) in along(river) {
            assert!(waters.depth(x, z) >= river.depth - 1e-3, "{x}, {z}");
        }
    }
}

#[test]
fn no_river_leaves_the_ground_before_the_sea() {
    let map = town();
    for river in &map.waters.rivers {
        let has_banks = |(x, z): Point| {
            [-river.reach(), river.reach()].iter().all(|aside| map.has_ground(x + aside, z))
        };
        for (x, z) in along(river).skip_while(|&at| !has_banks(at)) {
            assert!(has_banks((x, z)), "{x}, {z}");
        }
    }
}

#[test]
fn a_rider_can_go_down_the_bank_of_the_brook_and_up_again() {
    let waters = town().waters;
    let brook = &waters.rivers[1];
    let heights = &brook.course.heights;
    for aways in &brook.course.aways {
        for (away, height) in aways.windows(2).zip(heights.windows(2)) {
            let slope = (height[1] - height[0]).abs() / (away[1] - away[0]);
            assert!(slope < 0.65, "a slope of {slope}");
        }
    }
}

#[test]
fn no_river_has_an_even_edge() {
    for river in town().waters.rivers {
        let edges = river.edges();
        for side in [|it: &(f32, f32)| it.0, |it: &(f32, f32)| it.1] {
            let wide = edges.iter().map(side);
            let least = wide.clone().fold(f32::MAX, f32::min);
            let most = wide.fold(0.0, f32::max);
            assert!(most > 1.3 * least, "from {least} m to {most} m");
        }
    }
}

#[test]
fn a_river_bends_gently() {
    for river in town().waters.rivers {
        for three in river.points().windows(3) {
            let ways = [(three[0], three[1]), (three[1], three[2])]
                .map(|(from, to)| (to.1 - from.1).atan2(to.0 - from.0));
            let turn = (ways[1] - ways[0]).sin().asin().abs();
            let long = course::length(three[0], three[2]) / 2.0;
            assert!(turn == 0.0 || long / turn > 35.0, "a bend of {} m", long / turn);
        }
    }
}

#[test]
fn every_street_crosses_the_water_on_a_bridge() {
    let map = town();
    for street in &map.streets {
        let steps = street.length() as u16;
        for step in 0..=steps {
            let (x, z) = street.point(f32::from(step), 0.0);
            let is_dry = map.waters.bed(x, z) == 0.0 || map.waters.bridge_at(x, z).is_some();
            assert!(is_dry, "{x}, {z}");
        }
    }
}

#[test]
fn bridges_are_of_wood_of_paving_stones_and_of_tar() {
    let bridges = town().waters.bridges;
    for kind in BridgeKind::ALL {
        let count = bridges.iter().filter(|it| it.kind == kind).count();
        assert!(count >= 3, "{count} bridges of {kind:?}");
    }
}

#[test]
fn every_bridge_of_the_town_has_a_length_with_a_model() {
    for bridge in town().waters.bridges {
        assert!(Bridge::HALF_LENGTHS.contains(&bridge.half_length), "{bridge:?}");
    }
}

#[test]
fn a_river_is_narrow_where_a_street_crosses_it() {
    for river in town().waters.rivers {
        let bridges = town().waters.bridges;
        for bridge in bridges.iter().filter(|it| river.course.distance(it.at.0, it.at.1) == 0.0) {
            let at_the_bridge = river.reach_near(bridge.at, 14.0);
            assert!(at_the_bridge < river.half_width + 1.21 * river.bank, "{at_the_bridge} m");
        }
    }
}

#[test]
fn no_street_turns_off_on_a_bridge() {
    let map = town();
    for (x, z) in map.stops() {
        assert!(map.waters.bridge_at(x, z).is_none(), "{x}, {z}");
    }
}

#[test]
fn a_bridge_ends_on_level_ground() {
    let waters = town().waters;
    for bridge in &waters.bridges {
        for (along, across) in [(1.0, 1.0), (1.0, -1.0), (-1.0, 1.0), (-1.0, -1.0)] {
            let (x, z) = bridge.point(along * bridge.half_length, across * bridge.half_width);
            assert_eq!(waters.bed(x, z), 0.0, "{x}, {z}");
        }
    }
}

#[test]
fn who_stands_on_a_bridge_is_over_the_water() {
    let map = town();
    let ground = Relief::of(&map);
    for bridge in &map.waters.bridges {
        assert_eq!(ground.height(bridge.at.0, bridge.at.1), Bridge::HEIGHT);
        assert!(map.waters.depth(bridge.at.0, bridge.at.1) > 0.3);
    }
}

#[test]
fn a_street_is_level_where_a_bridge_starts() {
    let map = town();
    let ground = Relief::of(&map);
    for bridge in &map.waters.bridges {
        for end in [-1.0, 1.0] {
            let (x, z) = bridge.point(end * (bridge.half_length + 0.1), 0.0);
            assert!(ground.height(x, z).abs() < 0.02, "{} at {x}, {z}", ground.height(x, z));
        }
    }
}

/// Twice the size of a cell seen from above, less than 0 when it is turned over.
fn size(cell: &Cell) -> f64 {
    let at = |it: &[f32; 3]| (f64::from(it[0]), f64::from(it[2]));
    let first = at(&cell.corners[0]);
    let triangles = cell.corners[1..].windows(2).map(|ends| {
        let (one, other) = (at(&ends[0]), at(&ends[1]));
        (one.1 - first.1) * (other.0 - first.0) - (one.0 - first.0) * (other.1 - first.1)
    });
    triangles.sum::<f64>() / 2.0
}

#[test]
fn the_cells_of_a_square_cover_it_once() {
    let waters = town().waters;
    for square in waters.squares() {
        let cells = waters.cells(square);
        assert!(cells.iter().all(|cell| size(cell) > 0.0), "{square:?}");
        let sum: f64 = cells.iter().map(size).sum();
        assert!((sum - 400.0).abs() < 0.05, "{sum} m² in {square:?}");
    }
}

#[test]
fn the_cells_are_as_high_as_the_ground_that_one_asks_about() {
    let waters = town().waters;
    for square in waters.squares() {
        for cell in waters.cells(square) {
            let count = cell.corners.len() as f32;
            let middle: [f32; 3] =
                std::array::from_fn(|at| cell.corners.iter().map(|it| it[at]).sum::<f32>() / count);
            let asked = waters.bed(middle[0], middle[2]);
            assert!((asked - middle[1]).abs() < 0.12, "{asked} and {middle:?}");
        }
    }
}

#[test]
fn the_ground_is_level_at_the_border_of_what_the_water_cuts() {
    let map = town();
    let waters = &map.waters;
    for area in map.ground.iter().flat_map(Area::squares) {
        if !waters.squares().contains(&area) {
            let (x, z) = area.middle();
            for (across, along) in [(-9.9, 0.0), (9.9, 0.0), (0.0, -9.9), (0.0, 9.9), (0.0, 0.0)] {
                assert_eq!(waters.bed(x + across, z + along), 0.0, "{x}, {z}");
            }
        }
    }
}

#[test]
fn a_part_of_the_water_is_the_same_as_all_of_it() {
    let waters = town().waters;
    let area = Area { low: (-560.0, -240.0), high: (-440.0, -160.0) };
    let part = waters.within(&area);
    for step in 0..400_u16 {
        let at = (f32::from(step % 20), f32::from(step / 20));
        let (x, z) = (area.low.0 + at.0 * 6.0, area.low.1 + at.1 * 4.0);
        assert_eq!(part.bed(x, z), waters.bed(x, z), "{x}, {z}");
    }
}

#[test]
fn nothing_stands_in_the_water() {
    let map = town();
    let buildings = map.buildings();
    let is_dry = |(x, z): Point| map.waters.bed(x, z) == 0.0;
    for building in &buildings {
        assert!(map.waters.leaves(&building.area), "{:?}", building.area);
    }
    for object in map.objects() {
        assert!(is_dry(object.at), "{:?} at {:?}", object.kind, object.at);
    }
    for vehicle in map.vehicles() {
        assert!(map.waters.leaves(&vehicle.area), "{:?}", vehicle.area);
    }
    for lamp in map.lamps() {
        assert!(is_dry(lamp.at), "a lamp at {:?}", lamp.at);
    }
    for pit in map.pits(&[]) {
        assert!(!map.waters.is_near(pit.at.0, pit.at.1, 5.0), "a hole at {:?}", pit.at);
    }
    for kept in clutter::clutter(&map).into_iter().filter(|it| !it.kind.floats()) {
        assert!(kept.area.corners().into_iter().all(is_dry), "{:?}", kept.area);
    }
}

#[test]
fn nobody_waits_in_the_water_or_on_a_bridge() {
    let map = town();
    let places = WaitingPlaces::of(&map);
    let tries = map.waters.bridges.iter().flat_map(|bridge| (0..40).map(|turn| (bridge.at, turn)));
    for (driver, turn) in tries {
        if let Some((x, z)) = places.near(driver, 5, turn) {
            assert!(!map.waters.is_near(x, z, 0.4), "a client at {x}, {z}");
        }
    }
    for spot in &Places::of(&map).spots {
        assert!(!map.waters.is_near(spot.at.0, spot.at.1, 5.0), "a check at {:?}", spot.at);
    }
}
