use super::*;
use crate::map::Map;

/// Rides along the first river at 10 m per second, from one place to another.
fn ride(trip: &mut Trip, bond: &mut Bond, from: f32, to: f32) -> u32 {
    let steps = (to - from).abs() as u32;
    let way = (to - from).signum();
    (0..=steps)
        .map(|step| {
            let along = from + way * step as f32;
            trip.follow(Some(Beside { river: 0, along, is_on_the_right: true }), 0.1, bond)
        })
        .sum()
}

fn after_trips(count: u32, metres: f32) -> Bond {
    let mut bond = Bond::default();
    for _ in 0..count {
        ride(&mut Trip::default(), &mut bond, 0.0, metres);
    }
    bond
}

/// How likely the fish is at least once on a trip of this length.
fn on_a_trip(bond: &Bond, metres: f32) -> f32 {
    1.0 - (1.0 - bond.chance()).powf(metres / STRETCH)
}

#[test]
fn the_further_and_the_more_often_the_likelier() {
    let chances = [
        Bond::default(),
        after_trips(1, 500.0),
        after_trips(1, 2_000.0),
        after_trips(4, 2_000.0),
        after_trips(20, 2_000.0),
    ]
    .map(|bond| bond.chance());
    assert!(chances.windows(2).all(|pair| pair[0] < pair[1]), "{chances:?}");
    // As often, but further each time, and as far, but more often.
    assert!(after_trips(4, 1_000.0).chance() < after_trips(4, 2_000.0).chance());
    assert!(after_trips(2, 2_000.0).chance() < after_trips(4, 1_000.0).chance());
}

#[test]
fn it_surprises_a_stranger_and_never_becomes_a_habit() {
    assert!(on_a_trip(&Bond::default(), 1_000.0) < 0.05);
    let friend = on_a_trip(&after_trips(10, 1_500.0), 1_500.0);
    assert!((0.3..0.6).contains(&friend), "{friend}");
    assert!(after_trips(500, 2_000.0).chance() < 0.07);
}

#[test]
fn to_ride_to_and_fro_counts_once() {
    let (mut trip, mut bond) = (Trip::default(), Bond::default());
    assert_eq!(ride(&mut trip, &mut bond, 0.0, 400.0), 4);
    assert_eq!(ride(&mut trip, &mut bond, 400.0, 0.0), 0);
    assert!(!trip.goes_down());
    assert_eq!(ride(&mut trip, &mut bond, 0.0, 600.0), 2);
    assert!(trip.goes_down());
    assert_eq!((bond.trips, bond.stretches()), (1, 6));
}

#[test]
fn a_short_way_round_a_house_does_not_end_the_trip() {
    let ride_again = |away: f32| {
        let (mut trip, mut bond) = (Trip::default(), Bond::default());
        ride(&mut trip, &mut bond, 0.0, 250.0);
        trip.follow(None, away, &mut bond);
        ride(&mut trip, &mut bond, 290.0, 400.0);
        bond.trips
    };
    assert_eq!(ride_again(LEFT_FOR / 2.0), 1);
    assert_eq!(ride_again(LEFT_FOR * 2.0), 0);
}

#[test]
fn it_speaks_once_a_day_and_never_after_the_soup() {
    let bond = after_trips(10, 2_000.0).after(End::Lied, 3);
    assert!(!bond.shows_itself(3, false, 0.0));
    assert!(bond.shows_itself(4, false, 0.0));
    assert!(!bond.shows_itself(4, false, 0.9));
    assert_eq!(bond.after(End::Ignored, 4), bond);
    let soup = bond.after(End::Stole, 4).after(End::Caught, 5);
    assert!(soup.is_caught() && !soup.shows_itself(9, true, 0.0));
}

#[test]
fn a_fisherman_comes_only_after_a_theft_and_knows_where_it_hides() {
    let new = Bond::default().after(End::Lied, 1);
    assert!(!new.sends_a_fisherman(0.0) && !new.shows_itself(1, true, 0.0));
    let robbed = new.after(End::Stole, 2);
    assert!(robbed.sends_a_fisherman(0.0) && !robbed.sends_a_fisherman(0.9));
    assert!(robbed.shows_itself(2, true, KNOWN / 2.0));
    assert!(!robbed.shows_itself(3, false, KNOWN / 2.0));
    assert!(!robbed.after(End::Caught, 3).sends_a_fisherman(0.0));
}

#[test]
fn the_saved_text_brings_everything_back() {
    let robbed = after_trips(3, 700.0).after(End::Stole, 7);
    for bond in [Bond::default(), robbed, robbed.after(End::Caught, 9)] {
        assert_eq!(Bond::from_text(&bond.to_text()), bond);
    }
    for broken in ["", "metres NaN\nrobbed -2", "metres -5\ncaught maybe"] {
        assert_eq!(Bond::from_text(broken), Bond::default(), "{broken}");
    }
}

#[test]
fn it_comes_up_in_deep_water_ahead_of_the_driver() {
    let waters = Map::first(21).waters;
    let mut seen = 0;
    for (number, river) in waters.rivers.iter().enumerate() {
        for step in 0..(river.length() / STRETCH) as u32 {
            let along = step as f32 * STRETCH;
            let beside = Beside { river: number, along, is_on_the_right: step % 2 == 0 };
            for goes_down in [true, false] {
                let Some((x, z)) = comes_up(&waters, beside, goes_down) else { continue };
                assert!(!river.is_shallow(), "nobody hides in a brook");
                assert!(waters.depth(x, z) > WADED && waters.bridge_at(x, z).is_none());
                let there = waters.beside(x, z, 1.0).unwrap();
                assert_eq!(there.is_on_the_right, beside.is_on_the_right);
                assert_eq!(there.along > along, goes_down);
                seen += 1;
            }
        }
    }
    assert!(seen > 20, "{seen}");
}
