use std::sync::Arc;

use super::*;
use crate::{
    clutter::clutter,
    map::{HALF_WIDTH, Lot, Map, Street},
    region::Gate,
    riding::TOP_SPEED,
    slip::DRY,
    water::Bridge,
};
use fastrand::Rng;

const STEP: f32 = 1.0 / 64.0;

/// Drives towards something that stands `gap` in front, for some seconds. Returns the way left.
fn drives_up_to(mut gap: f32, seconds: u16) -> (f32, Driver) {
    let mut driver = Driver::on_the_way(1.0);
    for _ in 0..seconds * 64 {
        gap -=
            driver.drive(1.0, DRY, [InFront { gap, speed: 0.0, is_expected: false }], STEP) * STEP;
    }
    (gap, driver)
}

#[test]
fn cars_drive_on_the_right_of_every_large_road() {
    let map = Map::first(21);
    let lanes = lanes(&map);
    assert!(lanes.len() >= 4, "{lanes:?}");
    assert!(lanes[0].is_on_the_main_street(-60.0) && lanes[1].is_on_the_main_street(-60.0));
    for (lane, x) in lanes.iter().zip([-LINE, LINE]) {
        let at = lane.at(-60.0);
        assert!((at.0 - x).hypot(at.1 + 60.0) < 0.01, "{at:?}");
    }
    for lane in &lanes {
        for along in (-2_000..2_000_i16).map(f32::from).filter(|it| lane.goes_on(*it)) {
            let ((x, z), (ahead_x, ahead_z)) = (lane.at(along), lane.ahead(along));
            // The middle of the road is on the left. In a bend, it is not exactly there.
            let (x, z) = (x + ahead_z * LINE, z - ahead_x * LINE);
            let far = |it: &Street| (it.locate(x, z).across.abs()).max(it.locate(x, z).beyond);
            let far = map.streets.iter().map(far).fold(f32::MAX, f32::min);
            // In a sharp bend, a car takes the corner a little shorter than the road.
            let most = if lane.next_bend(along) == Some(0.0) { 2.0 } else { 1.0 };
            assert!(far < most, "{far} m from the middle of the road at {x}, {z}");
        }
    }
}

#[test]
fn a_large_road_goes_on_where_it_bends_and_where_its_quarter_changes() {
    let map = Map::first(21);
    let at = |along: f32, lane: &Lane| lane.locate(lane.at(along)).0;
    for lane in lanes(&map) {
        // The place of a point of the lane is the one that it was asked for.
        let places = (-2_000..2_000_i16).step_by(7).map(f32::from);
        for along in places.filter(|it| lane.goes_on(*it)) {
            assert!((at(along, &lane) - along).abs() < 0.1, "{along} of {lane:?}");
        }
    }
}

#[test]
fn half_of_the_road_is_free_beside_every_car() {
    for kind in DRIVES {
        let (_, width, _) = kind.size();
        assert!(LINE - width / 2.0 > 0.9, "{kind:?} is over the middle");
        assert!(LINE + width / 2.0 < HALF_WIDTH, "{kind:?} is beside the road");
    }
}

#[test]
fn a_car_is_slower_than_a_bike() {
    assert!(pace(0.0) > 3.0 && pace(1.0) < TOP_SPEED * 0.6);
}

#[test]
fn a_car_stops_before_what_stands_in_front_of_it() {
    let (left, driver) = drives_up_to(25.0, 20);
    assert!((WAITS_AT - 0.1..WAITS_AT + 0.5).contains(&left), "{left}");
    assert!(driver.speed() < 0.1);
}

#[test]
fn a_car_stops_for_someone_twelve_metres_away_and_hits_whoever_cuts_in_at_four() {
    let (left, _) = drives_up_to(12.0, 5);
    assert!(left > 0.5, "{left}");
    let (mut gap, mut driver) = (4.0, Driver::on_the_way(1.0));
    while gap > 0.0 {
        gap -=
            driver.drive(1.0, DRY, [InFront { gap, speed: 0.0, is_expected: false }], STEP) * STEP;
        assert!(driver.speed() > 2.0, "it stops {gap} m before them");
    }
}

#[test]
fn a_car_leaves_room_in_front_of_it_and_passes_who_waits_beside_it() {
    for who in [Who::Zebu, Who::Child] {
        assert!(stops_for(who, 5.0, 0.8).is_some(), "{who:?}");
        assert_eq!(stops_for(who, 5.0, 1.2), None, "{who:?}");
        assert_eq!(stops_for(who, -0.3, 0.4), None, "{who:?} waits beside the car");
        assert!(stops_for(who, -0.3, 0.0).is_some(), "{who:?} is under the front of the car");
    }
}

#[test]
fn a_car_goes_on_once_the_way_is_free() {
    let (_, mut driver) = drives_up_to(10.0, 10);
    for _ in 0..64 * 5 {
        driver.drive(1.0, DRY, [], STEP);
    }
    assert_eq!(driver.speed(), pace(1.0));
}

#[test]
fn a_car_follows_a_slower_one() {
    let mut driver = Driver::on_the_way(1.0);
    let mut gap = 20.0;
    for _ in 0..64 * 30 {
        gap += (3.0
            - driver.drive(1.0, DRY, [InFront { gap, speed: 3.0, is_expected: true }], STEP))
            * STEP;
    }
    assert!((driver.speed() - 3.0).abs() < 0.2 && gap > 1.9, "{gap}");
}

#[test]
fn a_car_of_the_axis_lets_the_main_street_go_first() {
    let comes = Crosses { before: 20.0, speed: 10.0 };
    assert!(gives_way(12.0, [comes]).is_some());
    for free in [
        Crosses { before: 60.0, speed: 10.0 },
        Crosses { before: -8.0, speed: 10.0 },
        Crosses { before: 3.0, speed: 0.0 },
    ] {
        assert_eq!(gives_way(12.0, [free]), None, "{free:?}");
    }
    assert_eq!(gives_way(2.0, [comes]), None, "it is already on the crossing");
}

#[test]
fn a_car_that_gives_way_stops_before_the_crossing() {
    let mut driver = Driver::on_the_way(1.0);
    let mut before = 30.0;
    for _ in 0..64 * 20 {
        let line = gives_way(before, [Crosses { before: 5.0, speed: 5.0 }]);
        before -= driver.drive(1.0, DRY, line, STEP) * STEP;
    }
    assert!(before > HALF_WIDTH + 1.0, "{before}");
}

#[test]
fn cars_appear_out_of_sight_and_apart() {
    let lanes = lanes(&Map::first(21));
    let mut rng = Rng::with_seed(3);
    for player in [(0.0, 0.0), (0.0, -150.0), (150.0, -150.0), (0.0, -700.0), (-120.0, 0.0)] {
        let other = (-LINE, player.1 - 150.0);
        let places: Vec<_> =
            (0..200).filter_map(|_| appears(&lanes, player, &[other], false, &mut rng)).collect();
        assert!(places.len() > 20, "{} places at {player:?}", places.len());
        for (lane, along) in places {
            let at = lanes[lane].at(along);
            let away = |from: (f32, f32)| (from.0 - at.0).hypot(from.1 - at.1);
            let is_opposite = lanes[lane].locate(other).1 > LINE;
            let apart = if is_opposite { APART_FROM_OPPOSITE } else { APART };
            assert!((away(player) - APPEARS).abs() < 0.1 && away(other) >= apart);
        }
    }
}

#[test]
fn a_car_that_cannot_go_on_goes_away_sooner() {
    let (_, stuck) = drives_up_to(5.0, 30);
    assert!(stuck.is_lost(100.0) && !stuck.is_lost(80.0));
    assert!(!Driver::on_the_way(1.0).is_lost(100.0));
}

#[test]
fn a_car_is_slower_on_wet_ground_and_still_stops_before_what_stands_in_front_of_it() {
    for grip in [0.4, 0.7] {
        let mut driver = Driver::on_the_way(1.0);
        (0..64 * 10).for_each(|_| {
            driver.drive(1.0, grip, [], STEP);
        });
        assert!((2.0..0.9 * pace(1.0)).contains(&driver.speed()), "{}", driver.speed());
        let mut gap = SEES;
        for _ in 0..64 * 30 {
            gap -= driver.drive(1.0, grip, [InFront { gap, speed: 0.0, is_expected: false }], STEP)
                * STEP;
        }
        assert!((WAITS_AT - 0.1..WAITS_AT + 0.5).contains(&gap), "{gap} at {grip}");
    }
}

#[test]
fn a_driver_who_hears_a_crash_slows_down_for_a_while() {
    let mut driver = Driver::on_the_way(1.0);
    let after = |driver: &mut Driver, seconds: u16| {
        (0..seconds * 64).for_each(|_| _ = driver.drive(1.0, DRY, [], STEP));
        driver.speed()
    };
    let calm = after(&mut driver, 5);
    driver.hears(4.0);
    assert!(after(&mut driver, 3) < 0.6 * calm);
    assert!(after(&mut driver, 8) > 0.95 * calm);
}

#[test]
fn a_street_fills_at_once_when_the_player_is_suddenly_there() {
    let (lanes, mut rng) = (lanes(&Map::first(21)), Rng::with_seed(4));
    let mut others: Vec<(f32, f32)> = Vec::new();
    for _ in 0..100 {
        if let Some((lane, along)) = appears(&lanes, (0.0, 0.0), &others, true, &mut rng) {
            others.push(lanes[lane].at(along));
        }
    }
    assert!(others.len() >= 12, "{}", others.len());
    let away = |it: &(f32, f32)| it.0.hypot(it.1);
    assert!(others.iter().all(|it| away(it) >= FILLS_FROM - 0.1 && away(it) <= APPEARS + 0.1));
}

/// Every map of the game.
fn maps() -> impl Iterator<Item = Map> {
    crate::region::Region::ALL.into_iter().map(|region| Map::of(region, 21))
}

#[test]
fn a_car_always_has_a_way_on_at_the_end_of_its_road() {
    for map in maps() {
        let lanes = lanes(&map);
        for (number, lane) in lanes.iter().enumerate() {
            for seed in 0..3 {
                let mut rng = Rng::with_seed(seed);
                let mut lane = lane.clone();
                let mut places = (-4_000..4_000_i16).map(f32::from).filter(|it| lane.goes_on(*it));
                let first = if lane.towards > 0.0 { places.next() } else { places.next_back() };
                let mut along = first.unwrap();
                let (mut before, mut turned) = (lane.at(along), 0);
                for step in 0..12_000 {
                    // The longest roads are more than 5 km long.
                    if step > 5_000 && turned > 0 {
                        break;
                    }
                    if let Some(next) = turns(&lanes, &lane, along, &mut rng) {
                        lane = next;
                        turned += 1;
                    }
                    along = lane.locate(before).0 + lane.towards * 0.5;
                    let at = lane.at(along);
                    let place = format!("{:?}, lane {number}, seed {seed}, at {at:?}", map.region);
                    assert!(lane.goes_on(along), "it comes to an end: {place}");
                    let step = (at.0 - before.0).hypot(at.1 - before.1);
                    assert!((0.2..0.8).contains(&step), "a step of {step} m: {place}");
                    let off = |it: &Street| {
                        let spot = it.locate(at.0, at.1);
                        spot.across.abs().max(spot.beyond)
                    };
                    let off = map.streets.iter().map(off).fold(f32::MAX, f32::min);
                    assert!(off < HALF_WIDTH + 1.0, "{off} m from the middle: {place}");
                    before = at;
                }
                assert!(turned > 0, "{:?}, lane {number}, seed {seed}", map.region);
            }
        }
    }
}

/// A car waits for ever before a stall or the rail of a bridge that it cannot pass, and so does everybody
/// behind it.
#[test]
fn every_car_has_room_along_its_whole_way() {
    let widest = DRIVES.iter().map(|it| it.size().1 / 2.0).fold(0.0, f32::max);
    for map in maps() {
        let buildings = map.buildings().into_iter().map(|it| ("a building", it.area));
        let stalls = clutter(&map).into_iter().map(|it| ("things on the road", it.area));
        let rails = map.waters.bridges.iter().flat_map(Bridge::rails).map(|it| ("a rail", it));
        let solid: Vec<_> = buildings.chain(stalls).chain(rails).collect();
        for lane in lanes(&map) {
            for along in (-4_000..4_000_i16).map(f32::from).filter(|it| lane.goes_on(*it)) {
                let (at, ahead) = (lane.at(along), lane.ahead(along));
                let car = Lot::around(at, (0.5, widest + BESIDE), ahead);
                let near = solid.iter().filter(|(_, it)| it.distance(at.0, at.1) < 3.0);
                let hit = near.into_iter().find(|(_, it)| it.overlaps(car));
                assert!(hit.is_none(), "{:?}: {hit:?} at {at:?}", map.region);
            }
        }
    }
}

/// A car that turned around in the middle of the road looked as if it had come for that only.
#[test]
fn no_car_turns_around_where_the_player_can_see_it() {
    let maps: Vec<_> = maps().map(Arc::new).collect();
    for map in &maps {
        let map = Map::clone(map).beside(&maps);
        let lanes = lanes(&map);
        for (number, lane) in lanes.iter().enumerate() {
            let mut places = (-16_000..16_000_i16).map(|it| f32::from(it) / 2.0);
            let mut goes_on = |it: &f32| lane.goes_on(*it);
            let last = if lane.towards > 0.0 {
                places.rfind(&mut goes_on)
            } else {
                places.find(&mut goes_on)
            };
            let end = lane.at(last.unwrap());
            let away = |gate: &Gate| (gate.at.0 - end.0).hypot(gate.at.1 - end.1);
            // The game changes the map at a gate. So far behind it, the picture shows no car.
            if !map.shown().is_own(end) && map.gates.iter().all(|it| away(it) > SHOWS) {
                continue;
            }
            let along = last.unwrap() - lane.towards * 15.0;
            let comes = lane.ahead(last.unwrap());
            for seed in 0..10 {
                let next = turns(&lanes, lane, along, &mut Rng::with_seed(seed));
                let goes = next.map(|it| it.ahead(it.locate(end).0 + 25.0));
                let straight = goes.map(|goes| goes.0 * comes.0 + goes.1 * comes.1);
                let place = format!("{:?}, lane {number}, at {end:?}", map.region);
                assert!(straight.is_some_and(|it| it > -0.8), "{straight:?}: {place}");
            }
        }
    }
}
