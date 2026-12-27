use std::collections::VecDeque;

use super::*;
use crate::{
    checkpoint::OUT_OF_THE_WAY,
    map::{Life, STRIP},
    tariffs::Tariffs,
};

const SEED: u32 = 21;

fn count(spots: &[Spot], street: &Street) -> usize {
    let (x, z) = street.ahead();
    let follows = |(from_x, from_z): (f32, f32)| (from_x * x + from_z * z).abs() > 0.99;
    let is_on = |spot: &&Spot| street.passes(spot.at) && follows(spot.from);
    spots.iter().filter(is_on).count()
}

/// Short lanes are not worth it: see [`COSTS_TIME`].
#[test]
fn most_long_good_roads_have_places_for_a_check_in_both_directions() {
    let places = Places::of(&Map::first(SEED));
    let is_good = |it: &Lane| {
        let good = it.parts().iter().filter(|part| part.quality > 0.5);
        good.map(Street::length).sum::<f32>() > 400.0
    };
    let good: Vec<_> = (0..).zip(&places.lanes).filter(|it| is_good(it.1)).collect();
    assert!(good.len() >= 5, "{} long good roads", good.len());
    let has_places = |&&(number, lane): &&(usize, &Lane)| {
        [-1.0, 1.0].into_iter().all(|towards| {
            let spots = places.spots.iter().zip(&places.lines);
            let on_it = spots.filter(|(spot, line)| {
                line.lane == number && lane.towards(line.along, spot.from) == towards
            });
            on_it.count() >= 3
        })
    };
    let found = good.iter().filter(has_places).count();
    // On some, the way around is too long or too short.
    assert!(found * 2 >= good.len(), "{found} of {} long good roads", good.len());
}

#[test]
fn a_second_officer_can_wait_on_most_ways_around() {
    let map = Map::first(SEED);
    let places = Places::of(&map);
    let turned: Vec<_> = places.spots.iter().filter(|spot| spot.around.is_some()).collect();
    let watched = turned.iter().filter(|spot| !places.around(spot).is_empty()).count();
    println!("{watched} of {} spots, {} ways", turned.len(), places.around.len());
    assert!(watched * 10 >= turned.len() * 9, "{watched} of {}", turned.len());
}

#[test]
fn a_second_officer_never_stands_between_the_two_crossings_of_the_check() {
    let places = Places::of(&Map::first(SEED));
    for spot in &places.spots {
        for second in places.around(spot) {
            let (before, aside) = spot.seen_from(second.at.0, second.at.1);
            assert!(aside.abs() > 1.0 || before.abs() > 12.0, "{second:?} beside {spot:?}");
        }
    }
}

#[test]
fn the_old_main_street_still_has_places() {
    let map = Map::first(SEED);
    let spots = Places::of(&map).spots;
    let found: usize =
        map.streets.iter().filter(|it| it.main).map(|street| count(&spots, street)).sum();
    assert!(found > 30, "{found}");
}

#[test]
fn the_officers_never_watch_a_crossing() {
    let map = Map::first(SEED);
    for spot in Places::of(&map).spots {
        for (x, z) in map.crossings() {
            let (before, aside) = spot.seen_from(x, z);
            let is_watched = (0.0..=WATCHED).contains(&before) && aside.abs() < HALF_WIDTH;
            assert!(!is_watched, "{spot:?} watches {x}, {z}");
        }
    }
}

/// Beside a road through open land, the ground goes on further than the officers look.
#[test]
fn the_open_land_is_wide_enough_to_ride_around_a_check() {
    const { assert!(STRIP > OUT_OF_THE_WAY + 5.0 && TOO_CLOSE.end < LAST_TURN) };
}

#[test]
fn a_check_only_appears_far_ahead_on_the_same_street() {
    let spot = Spot {
        at: (0.0, -200.0),
        from: (0.0, 1.0),
        side: 1.0,
        road: 0.5,
        around: None,
        on_planks: false,
    };
    assert!(spot.is_ahead_of((1.0, -50.0), (0.0, -1.0)));
    assert!(!spot.is_ahead_of((1.0, -100.0), (0.0, -1.0)), "in sight");
    assert!(!spot.is_ahead_of((1.0, -50.0), (0.0, 1.0)), "behind the driver");
    assert!(!spot.is_ahead_of((120.0, -50.0), (0.0, -1.0)), "in another street");
}

#[test]
fn the_side_of_the_officer_is_seen_from_the_driver() {
    for from in [(0.0, 1.0), (0.0, -1.0), (1.0, 0.0), (-1.0, 0.0)] {
        let spot =
            Spot { at: (3.0, 4.0), from, side: 1.0, road: 0.5, around: None, on_planks: false };
        // The right hand of someone who looks at the line.
        let right = (from.1, -from.0);
        let at = (3.0 + 30.0 * from.0 + 5.0 * right.0, 4.0 + 30.0 * from.1 + 5.0 * right.1);
        assert_eq!(spot.seen_from(at.0, at.1), (30.0, 5.0));
    }
}

/// `data/tariffs.toml` says how long a detour is for the simulated days. The map decides it.
#[test]
fn the_way_around_takes_about_as_long_as_the_simulated_days_say() {
    let map = Map::first(SEED);
    let ways = Ways::of(&map);
    let places = Places::of(&map);
    let mut known: Vec<((usize, Turns), f32)> = Vec::new();
    let mut detours = Vec::new();
    for (spot, line) in places.spots.iter().zip(&places.lines) {
        // Through open land, a driver rides around the check itself.
        if spot.around.is_none() {
            continue;
        }
        let towards = places.lanes[line.lane].towards(line.along, spot.from);
        let nearest = |side: f32| {
            let on_it = ways.before(*line, towards).filter(|it| it.0 * side > 0.0);
            on_it.min_by(|one, other| one.0.abs().total_cmp(&other.0.abs())).unwrap().1
        };
        let way = (line.lane, (nearest(1.0), nearest(-1.0)));
        let found = known.iter().find(|it| it.0 == way).map(|it| it.1);
        let costs = found.unwrap_or_else(|| {
            let costs = ways.around_lane(way.0, way.1).unwrap().costs;
            known.push((way, costs));
            costs
        });
        detours.push(costs);
    }
    assert!(detours.iter().all(|it| *it > 10.0), "a way around that costs nothing");
    let average = detours.iter().sum::<f32>() / detours.len() as f32;
    let told = Tariffs::shipped().unwrap().time.detour as f32;
    println!("a way around takes {average} s more");
    assert!((average - told).abs() < 8.0, "{average} s on the map, {told} s in the tariffs");
}

/// Three long lanes, each of short parts that turn a little at each bend, and two streets that join
/// them. The lane in the middle, number 0, goes on after both.
fn bent() -> Map {
    let bend = |at: i16, z: f32| (f32::from(at) * 20.0, z + 20.0 * (f32::from(at) * 0.3).sin());
    let lane = |ends: Range<i16>, z| ends.map(|at| bend(at, z)).collect::<Vec<_>>();
    let across = |at| [-200.0, 0.0, 200.0].map(|z| bend(at, z)).to_vec();
    let lanes =
        [lane(-12..33, 0.0), lane(0..21, -200.0), lane(0..21, 200.0), across(0), across(20)];
    let parts = (0..).zip(lanes).flat_map(|(number, points)| {
        let mut before = 0.0;
        let parts = points.windows(2).map(|two| {
            let part = Street::new(two[0], two[1], 0.8, Life::Homes).part_of(number, before);
            before += part.length();
            part
        });
        parts.collect::<Vec<_>>()
    });
    let empty = Map {
        region: Region::FirstRoad,
        places: Vec::new(),
        shortcuts: Vec::new(),
        ..Map::first(SEED)
    };
    Map { streets: parts.collect(), ..empty }
}

#[test]
fn a_lane_of_many_bends_has_places_in_both_directions() {
    let places = Places::of(&bent());
    let on_it = || places.spots.iter().zip(&places.lines).filter(|it| it.1.lane == 0);
    for sign in [-1.0, 1.0] {
        let found = on_it().filter(|(spot, _)| spot.from.0 * sign > 0.0).count();
        assert!(found >= 10, "{found} from {sign}");
    }
}

#[test]
fn the_colleague_stands_beside_the_same_lane_and_looks_along_it() {
    let places = Places::of(&bent());
    assert!(!places.spots.is_empty());
    for (spot, line) in places.spots.iter().zip(&places.lines) {
        let (at, from) = places.colleague(spot).unwrap();
        let lane = &places.lanes[line.lane];
        let beside = lane.parts().iter().filter(|part| {
            let place = part.locate(at.0, at.1);
            let follows = part.ahead().0 * from.0 + part.ahead().1 * from.1;
            (place.across.abs() - COLLEAGUE_BESIDE).abs() < 0.01 && follows.abs() > 0.999
        });
        let away = beside.map(|part| part.before + part.locate(at.0, at.1).along - line.along);
        assert!(away.map(f32::abs).any(|away| (away - WARNED).abs() < 0.01), "{spot:?}");
    }
}

#[test]
fn a_driver_meets_a_check_behind_a_bend() {
    let places = Places::of(&bent());
    let is_met = |spot: &Spot, line: &OnLane, away: f32, way: f32| {
        let lane = &places.lanes[line.lane];
        let towards = lane.towards(line.along, spot.from);
        let (at, ahead) = lane.at(line.along + towards * away);
        let way = (-ahead.0 * towards * way, -ahead.1 * towards * way);
        places.ahead(at, way).contains(&spot)
    };
    for (spot, line) in places.spots.iter().zip(&places.lines).step_by(7) {
        assert!(is_met(spot, line, APPEARS.0 + 1.0, 1.0), "{spot:?}");
        assert!(!is_met(spot, line, APPEARS.0 + 1.0, -1.0), "{spot:?} behind the driver");
        assert!(!is_met(spot, line, APPEARS.0 - 5.0, 1.0), "{spot:?} in sight");
    }
}

/// For each stop, the one that follows on the fastest way to `goal`.
fn ways_to(goal: usize, ways: &Ways) -> Vec<Option<usize>> {
    let (mut seconds, mut follows) = (vec![f32::MAX; ways.next.len()], vec![None; ways.next.len()]);
    seconds[goal] = 0.0;
    let mut waiting = VecDeque::from([goal]);
    while let Some(here) = waiting.pop_front() {
        for &(there, leg) in &ways.next[here] {
            if seconds[here] + leg < seconds[there] {
                (seconds[there], follows[there]) = (seconds[here] + leg, Some(here));
                waiting.push_back(there);
            }
        }
    }
    follows
}

/// How many checks a driver meets on 10 km who takes the fastest way from one place to the next.
fn checks_met(region: Region) -> f32 {
    let map = Map::of(region, SEED);
    let (places, ways) = (Places::of(&map), Ways::of(&map));
    let mut luck = fastrand::Rng::with_seed(7);
    let (mut here, mut way_ridden, mut ridden, mut met) = (0, 0.0, 0.0, 0.0);
    while way_ridden < 300_000.0 {
        let follows = ways_to(luck.usize(..ways.stops.len()), &ways);
        while let Some(there) = follows[here] {
            let leg = Street::new(ways.stops[here], ways.stops[there], 1.0, Life::Homes);
            for step in 1..=(leg.length() / 10.0) as u16 {
                ridden += 10.0;
                if ridden < places.apart {
                    continue;
                }
                let at = leg.point(f32::from(step) * 10.0, 0.0);
                if let Some(spot) = luck.choice(places.ahead(at, leg.ahead())) {
                    ridden = 0.0;
                    met += crate::checkpoint::chance_on(spot.road);
                }
            }
            way_ridden += leg.length();
            here = there;
        }
    }
    met * 10_000.0 / way_ridden
}

/// A person chose this number: more bends and longer streets bring no more checks.
#[test]
fn a_driver_meets_about_six_checks_on_ten_kilometres_of_every_map() {
    let met = Region::ALL.map(|region| (region, checks_met(region)));
    println!("{met:?}");
    for (region, checks) in met {
        // Few officers walk into the forest.
        if region == Region::ForestVillage {
            assert!(checks < 6.0, "{checks}");
            continue;
        }
        assert!((5.0..=7.0).contains(&checks), "{region:?}: {checks}");
    }
}

#[test]
fn thieves_on_a_boardwalk_and_whoever_passes_them_are_on_planks() {
    let map = Map::of(Region::LakeTown, SEED);
    let places = Places::of(&map);
    let (planks, land): (Vec<&Spot>, Vec<&Spot>) = places.spots.iter().partition(|it| it.on_planks);
    println!("{} places on the planks, {} on land", planks.len(), land.len());
    assert!(planks.len() > 100 && !land.is_empty());
    for spot in planks {
        // The thieves, their bike, and the way past them: every step stands on planks.
        for step in 0..=20_u8 {
            let away =
                f32::from(step) * (LENGTH.0 + PLANKS_BEHIND - 0.2) / 20.0 - PLANKS_BEHIND + 0.1;
            for aside in [-1.8, -1.0, 0.0, ON_PLANKS, ON_PLANKS + 0.4] {
                let (x, z) = spot.ground((away, away), (aside, aside)).middle();
                assert!(map.waters.has_a_deck_at(x, z), "{away}, {aside}: {spot:?}");
            }
        }
        assert!(places.colleague(spot).is_none() && places.around(spot).is_empty(), "{spot:?}");
    }
}
