//! The streets, their ground and their quality.

use super::super::street::SETBACK;
use super::*;
use crate::{hazard::Source, runaway::Bounds};

#[test]
fn no_two_streets_have_the_same_name() {
    let map = Map::first(1);
    let names: Vec<_> = map.streets.iter().filter_map(|street| street.name).collect();
    let different: std::collections::BTreeSet<_> = names.iter().collect();
    assert_eq!(different.len(), names.len());
}

#[test]
fn a_neighbourhood_is_about_400_m_wide_and_the_road_out_500_m_or_longer() {
    let map = map();
    let (width, depth) = map.ground[0].size();
    assert!((350.0..=450.0).contains(&width) && (350.0..=450.0).contains(&depth));
    let next = map.places.iter().find(|it| it.kind == PlaceKind::BusStation).unwrap();
    assert!(map.ground[0].distance(next.at.0, next.at.1) >= 500.0);
}

#[test]
fn the_police_check_is_on_the_good_road_out_of_the_neighbourhood() {
    let map = map();
    let police = map.places.iter().find(|it| it.kind == PlaceKind::PoliceCheck).unwrap();
    assert!(!map.ground[0].contains(police.at.0, police.at.1));
    assert!(map.quality(police.at.0, police.at.1) > 0.9);
}

#[test]
fn the_neighbourhood_has_a_good_street_and_a_bad_one() {
    let map = map();
    assert!(map.quality(60.0, -150.0) > 0.9);
    assert!(map.quality(60.0, 90.0) < 0.1);
    assert_eq!(map.quality(0.0, 0.0), WORN);
}

#[test]
fn the_quality_never_changes_with_a_step() {
    let map = map();
    for street in &map.streets {
        let steps = (street.length() / 0.1) as u16;
        for across in [-6.0, -2.0, 0.0, 3.0, 5.5] {
            let mut last = None;
            for step in 0..=steps {
                let (x, z) = street.point(f32::from(step) / 10.0, across);
                let quality = map.quality(x, z);
                assert!((0.0..=1.0).contains(&quality), "{quality} at {x}, {z}");
                let change = (quality - last.unwrap_or(quality)).abs();
                assert!(change < 0.06, "{change} over 10 cm at {x}, {z}");
                last = Some(quality);
            }
        }
    }
}

#[test]
fn every_stop_is_reached_from_every_other_and_two_ways_lead_to_the_crossroads() {
    let map = map();
    let reached = |closed: Option<((f32, f32), (f32, f32))>| {
        let mut seen = vec![(0.0, 90.0)];
        let mut at = 0;
        while let Some(&stop) = seen.get(at) {
            for next in map.next_stops(stop) {
                let blocked = closed == Some((stop, next)) || closed == Some((next, stop));
                if !blocked && !seen.contains(&next) {
                    seen.push(next);
                }
            }
            at += 1;
        }
        seen
    };
    assert_eq!(reached(None).len(), map.stops().len());
    // Without any one part of the main street, the crossroads are still in reach.
    for (from, to) in [(90.0, -30.0), (-30.0, -70.0), (-70.0, -150.0)] {
        let closed = ((0.0, from), (0.0, to));
        assert!(map.next_stops(closed.0).contains(&closed.1), "{closed:?} is not a street");
        assert!(reached(Some(closed)).contains(&(0.0, -150.0)), "without {closed:?}");
    }
}

#[test]
fn two_ways_lead_to_each_neighbourhood() {
    let map = map();
    // The roads that join them, by a place in the middle of each.
    let roads: Vec<_> = map
        .streets
        .iter()
        .filter(|street| street.life == Life::OpenRoad)
        .map(|street| street.lane)
        .collect();
    for closed in roads {
        let streets = map.streets.iter().filter(|street| street.lane != closed || street.main);
        let without = Map { streets: streets.copied().collect(), ..map.clone() };
        let stops = without.stops();
        let mut seen = vec![(0.0, -150.0)];
        let mut at = 0;
        while let Some(&stop) = seen.get(at) {
            let next = without.next_of(&stops, stop);
            let new: Vec<_> = next.into_iter().filter(|it| !seen.contains(it)).collect();
            seen.extend(new);
            at += 1;
        }
        assert_eq!(seen.len(), stops.len(), "without the road {closed}");
    }
}

#[test]
fn the_outline_goes_all_around_the_ground() {
    let map = map();
    let outline = map.outline();
    for &((x0, z0), (x1, z1)) in &outline {
        let (x, z) = ((x0 + x1) / 2.0, (z0 + z1) / 2.0);
        let around = [(0.5, 0.0), (-0.5, 0.0), (0.0, 0.5), (0.0, -0.5)];
        let ground = around.iter().filter(|(dx, dz)| map.has_ground(x + dx, z + dz)).count();
        assert_eq!(ground, 3, "{x}, {z} is not on the border");
    }
    let length: f32 =
        outline.iter().map(|(from, to)| (to.0 - from.0).abs() + (to.1 - from.1).abs()).sum();
    // Around the whole town, and around the open country inside the ring of roads.
    assert_eq!(length, 12_480.0);
}

#[test]
fn a_runner_stays_in_the_street_where_they_jumped_off() {
    let map = map();
    let main = Bounds { middle: (0.0, -280.0), half: (570.0, 12.0), ahead: (0.0, -1.0) };
    assert_eq!(map.open_street(3.0, 20.0), main);
    assert_eq!(map.open_street(-3.0, -700.0), main);
    let trade = Bounds { middle: (0.0, 90.0), half: (180.0, SETBACK), ahead: (1.0, 0.0) };
    assert_eq!(map.open_street(60.0, 93.0), trade);
}

#[test]
fn a_runner_in_a_lane_stays_between_its_houses() {
    let map = map();
    let stops = map.stops();
    for street in map.streets.iter().filter(|street| !street.main) {
        // Close to a crossing or a bend, the runner may be on the other street.
        let mut places =
            (1..20u8).map(|step| street.point(street.length() * f32::from(step) / 20.0, 1.0));
        let far = |at: &(f32, f32)| stops.iter().all(|it| apart(*it, *at) > 15.0);
        let Some((x, z)) = places.find(far) else { continue };
        let Bounds { middle, half, ahead } = map.open_street(x, z);
        assert_eq!((half.1, ahead), (SETBACK, street.ahead()));
        for end in [-half.0, half.0] {
            let end = (middle.0 + end * ahead.0, middle.1 + end * ahead.1);
            assert!(street.passes(end), "{end:?} is not on {street:?}");
        }
    }
}

#[test]
fn a_bad_street_has_many_more_holes_than_a_good_one() {
    let map = map();
    let pits = map.pits(&[]);
    let on = |z: f32| pits.iter().filter(|pit| (pit.at.1 - z).abs() < 3.0).count();
    assert!(on(90.0) >= 4 * on(-150.0).max(1), "{} and {}", on(90.0), on(-150.0));
}

#[test]
fn rain_fills_more_holes_than_never_dry_out() {
    let pits = map().pits(&[]);
    let with = |water| pits.iter().filter(|pit| pit.water == water).count();
    let (lasting, rain) = (with(Some(Source::Lasting)), with(Some(Source::Rain)));
    assert!(lasting > 0 && rain >= 2 * lasting, "{lasting} never dry out, rain fills {rain}");
    assert!(with(None) > 0, "no pothole");
}

#[test]
fn speed_bumps_lie_across_a_street_and_away_from_its_crossings() {
    let map = Map::first(1);
    for bump in &map.bumps {
        let (x, z) = bump.at;
        let street = map.streets.iter().find(|street| {
            let (ahead, along) = (street.ahead(), bump.ahead);
            (ahead.0 * along.0 + ahead.1 * along.1).abs() > 0.999 && street.passes((x, z))
        });
        let street = street.unwrap();
        for (crossing_x, crossing_z) in map.crossings() {
            let away = (x - crossing_x).hypot(z - crossing_z);
            assert!(away > HALF_WIDTH + 5.0, "a bump {away} m from a crossing, at {x}, {z}");
        }
        // Rubber blocks need a road that holds the bolts.
        assert!(bump.kind == BumpKind::Built || street.quality > 0.8, "at {x}, {z}");
    }
    for building in map.buildings() {
        let is_clear = map.bumps.iter().all(|it| !building.area.overlaps(it.area(0.5)));
        assert!(is_clear, "{building:?} on a speed bump");
    }
    let kinds: Vec<_> = map.bumps.iter().map(|bump| bump.kind).collect();
    assert!(kinds.contains(&BumpKind::Built) && kinds.contains(&BumpKind::Laid));
}
#[test]
fn every_market_is_on_a_street_and_away_from_the_others() {
    let map = map();
    let markets: Vec<_> = map.markets().collect();
    assert!(markets.len() >= 4, "{markets:?}");
    for (at, market) in markets.iter().enumerate() {
        assert!(map.streets.iter().any(|street| street.passes(market.at)), "{market:?}");
        let far = |other: &&Place| apart(other.at, market.at) > 300.0;
        assert!(markets[..at].iter().all(far), "{market:?} is close to another");
    }
}

#[test]
fn the_map_fits_into_one_picture_of_the_ground() {
    let map = map();
    let ends = |along: fn((f32, f32)) -> f32| {
        let low = map.ground.iter().map(|it| along(it.low)).fold(f32::MAX, f32::min);
        map.ground.iter().map(|it| along(it.high)).fold(f32::MIN, f32::max) - low
    };
    assert!(ends(|it| it.0) < 2_000.0 && ends(|it| it.1) < 2_000.0);
}

#[test]
fn two_ways_lead_to_the_toll() {
    let map = map();
    let toll = map.places.iter().find(|it| it.kind == PlaceKind::Toll).unwrap();
    assert_eq!(map.next_stops(toll.at).len(), 2);
}

#[test]
fn every_large_power_line_follows_streets_and_reaches_the_power_station() {
    let map = map();
    let mut reached = vec![map.power_lines()[0][0]];
    for line in map.power_lines() {
        assert!(reached.contains(&line[0]), "{line:?} has no source");
        for ends in line.windows(2) {
            for step in 0..=10_u8 {
                let share = f32::from(step) / 10.0;
                let mix = |from: f32, to: f32| from + (to - from) * share;
                let at = (mix(ends[0].0, ends[1].0), mix(ends[0].1, ends[1].1));
                assert!(map.streets.iter().any(|street| street.passes(at)), "{at:?}");
            }
        }
        reached.extend(line.iter());
    }
}
