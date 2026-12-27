//! The towns whose ground is a land: ridges, and valleys with brooks.

use super::*;

/// Every map that has one.
fn lands() -> impl Iterator<Item = Map> {
    Region::ALL.into_iter().map(|it| Map::of(it, 21)).filter(|map| map.land.is_some())
}

/// The two heights of each short part of a line on the map, and how long that part is.
fn climbs(map: &Map, from: (f32, f32), to: (f32, f32)) -> Vec<(f32, f32, f32)> {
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
    for map in lands() {
        for street in &map.streets {
            for (from, to, length) in climbs(&map, street.from, street.to) {
                let steep = (to - from).abs() / length;
                assert!(steep < Hill::STEEPEST, "{steep} on {:?}", street.from);
            }
        }
    }
}

#[test]
fn houses_stand_in_the_valleys_and_up_on_the_ridges() {
    for map in lands() {
        let ups = map.buildings().into_iter().map(|it| it.area.middle());
        let mut ups: Vec<f32> = ups.map(|(x, z)| map.lifts(x, z)).collect();
        ups.sort_by(f32::total_cmp);
        let (low, high) = (ups[ups.len() / 20], ups[ups.len() * 19 / 20]);
        // The town at the sea lies low.
        let least = if map.region == Region::LargeTown { 5.0 } else { 30.0 };
        assert!(high - low > least, "from {low} to {high} m");
    }
}

#[test]
fn every_brook_runs_down_and_none_of_its_water_leans() {
    for map in lands() {
        // Black Ground is one slope with three ravines, and the town at the sea has its three rivers.
        let is_with_three = matches!(map.region, Region::SlopeTown | Region::LargeTown);
        let least = if is_with_three { 3 } else { 5 };
        assert!(map.waters.rivers.len() >= least);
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
}

#[test]
fn no_two_bridges_cross_each_other() {
    let mut crossed = Vec::new();
    for map in lands() {
        let bridges = &map.waters.bridges;
        for (number, one) in bridges.iter().enumerate() {
            for other in &bridges[number + 1..] {
                if one.area().overlaps(other.area()) {
                    crossed.push((map.region, *one, *other));
                }
            }
        }
    }
    assert!(crossed.is_empty(), "{crossed:#?}");
}
