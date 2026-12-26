use super::*;
use crate::{map::Life, riding::TOP_SPEED};

/// The bike with its driver, and one client, in kilograms.
const BIKE: f32 = 185.0;
const CLIENT: f32 = 65.0;
const HEIGHT: f32 = 7.6;
/// How wide a bike is, in metres: it goes through any larger gap.
const BIKE_WIDTH: f32 = 0.6;

/// A map with one street, which goes along `x`.
fn one_street(main: bool) -> Map {
    let street = Street::new((0.0, 0.0), (200.0, 0.0), 0.5, Life::Homes);
    let street = if main { street.main() } else { street };
    Map { streets: vec![street], ..Map::first(21) }
}

fn fall(side: f32, push: f32, taken: &[Lot]) -> Option<Fall> {
    Fall::after(&one_street(false), (100.0, side * 6.6), HEIGHT, (push, 0.0), taken)
}

/// How far a point is from the line between two others.
fn distance([(x, z), (to_x, to_z)]: [(f32, f32); 2], at: (f32, f32)) -> f32 {
    let (dx, dz) = (to_x - x, to_z - z);
    let share = ((at.0 - x) * dx + (at.1 - z) * dz) / (dx * dx + dz * dz).max(1e-6);
    let share = share.clamp(0.0, 1.0);
    (at.0 - x - share * dx).hypot(at.1 - z - share * dz)
}

#[test]
fn only_a_fast_bike_breaks_a_pole_and_a_loaded_one_sooner() {
    assert!(!breaks(BIKE, 0.6 * TOP_SPEED));
    assert!(breaks(BIKE, 0.7 * TOP_SPEED) && breaks(BIKE, -0.7 * TOP_SPEED));
    assert!(breaks(BIKE + 2.0 * CLIENT, 0.45 * TOP_SPEED));
    assert!(!breaks(BIKE + 2.0 * CLIENT, 0.3 * TOP_SPEED), "a careful driver breaks nothing");
}

#[test]
fn the_top_falls_on_the_road_and_the_way_the_bike_went() {
    for side in [-1.0, 1.0] {
        for push in [-1.0, 1.0] {
            let (x, z) = fall(side, push, &[]).unwrap().top();
            assert!(z.abs() < HALF_WIDTH, "{z}");
            assert!((x - 100.0) * push > 1.0, "{x}");
        }
    }
}

#[test]
fn nobody_rides_past_on_the_whole_width_of_the_street() {
    for main in [false, true] {
        let map = one_street(main);
        let edge = map.streets[0].setback();
        for side in [-1.0, 1.0] {
            let fall = Fall::after(&map, (100.0, side * 6.6), HEIGHT, (1.0, 0.0), &[]).unwrap();
            let [near, far] = fall.cables().unwrap();
            let closed = [near, [fall.foot, fall.top()], far];
            // Whatever line a bike takes along the street, it meets one of the three.
            for step in 0..=20_u8 {
                let across = edge * (f32::from(step) / 10.0 - 1.0);
                let nearest = (0..400_u16)
                    .map(|it| (90.0 + f32::from(it) * 0.05, across))
                    .flat_map(|at| closed.map(|line| distance(line, at)))
                    .fold(f32::MAX, f32::min);
                assert!(nearest < BIKE_WIDTH / 2.0, "a gap of {nearest} at {across}");
            }
        }
    }
}

#[test]
fn it_never_falls_on_what_stands_there() {
    let free = fall(1.0, 1.0, &[]).unwrap();
    let car = Lot::around(free.lies().middle(), (2.2, 0.9), (1.0, 0.0));
    let beside = fall(1.0, 1.0, &[car]).unwrap();
    assert!(!beside.lies().overlaps(car));
    assert!(beside.cables().is_some());
}

#[test]
fn it_holds_when_there_is_no_room_at_all() {
    let wall = Lot::around((100.0, 4.0), (30.0, 1.0), (1.0, 0.0));
    assert_eq!(fall(1.0, 1.0, &[wall]), None);
}

#[test]
fn far_from_a_road_it_falls_where_it_is_pushed_and_closes_nothing() {
    let map = one_street(false);
    let fall = Fall::after(&map, (100.0, 40.0), HEIGHT, (0.0, 3.0), &[]).unwrap();
    assert_eq!((fall.towards, fall.cables()), ((0.0, 1.0), None));
}

#[test]
fn it_starts_slowly_and_lies_after_a_second_or_two() {
    let tilts: Vec<_> = (0..30_u8).map(|it| tilt(HEIGHT, f32::from(it) / 10.0)).collect();
    assert!(tilts.is_sorted());
    assert!(tilts[1] - tilts[0] < tilts[10] - tilts[9]);
    assert!(tilts[8] < std::f32::consts::FRAC_PI_2);
    assert_eq!(tilts[20], std::f32::consts::FRAC_PI_2);
}

#[test]
fn the_company_puts_it_up_after_some_nights() {
    let mut down = Some(Down::default());
    for night in 1..=NIGHTS {
        assert!(down.is_some(), "it stands before night {night}");
        down = down.and_then(Down::sleep);
    }
    assert_eq!(down, None);
}

#[test]
fn a_damaged_number_never_closes_a_road_for_longer() {
    assert_eq!(Down::left(u8::MAX), Some(Down::default()));
    assert_eq!(Down::left(0), None);
    let one = Down::default().sleep().unwrap();
    assert_eq!(Down::left(one.nights()), Some(one));
}

#[test]
fn paying_costs_money_once_and_the_way_around_only_time() {
    let tariffs = Tariffs::shipped().unwrap();
    let [pay, around] = [Answer::Pay, Answer::GoAround].map(|it| resolve(it, &tariffs));
    assert_eq!((pay.paid, around.paid), (tariffs.poles.repair, 0));
    assert!(pay.delay < around.delay, "whoever pays is through sooner");
    assert!(!pay.robbed && !around.robbed);
}
