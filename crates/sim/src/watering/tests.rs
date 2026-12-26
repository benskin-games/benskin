use super::*;
use crate::{
    chase::{
        Place,
        plane::{distance, dot, minus, right_of},
    },
    map::{Area, HALF_WIDTH, Map},
    noise::Reaction,
};

const STEP: f32 = 1.0 / 64.0;
const SHORE: Option<f32> = Some(1.5);
/// A puddle of the main street.
const WATER: Place = (2.2, -80.0);

fn grounds() -> Grounds {
    Grounds::of(&Map::first(56), [])
}

fn visitor(guest: Guest) -> Visitor {
    Visitor::new(grounds().bank_of(guest, WATER).unwrap(), 7)
}

fn bike(z: f32, speed: f32) -> Passing {
    Passing { at: (WATER.0, z), velocity: (0.0, -speed), ahead: (0.0, -1.0) }
}

/// Lets it act without a bike until this happens, for a minute at most.
fn until(animal: &mut Visitor, what: impl Fn(Phase) -> bool) -> bool {
    (0..64 * 60).any(|_| {
        animal.step(SHORE, &[], STEP);
        what(animal.phase())
    })
}

#[test]
fn every_animal_comes_to_the_water_drinks_and_goes_back() {
    for guest in Guest::ALL {
        let mut animal = visitor(guest);
        let home = animal.at();
        assert!(until(&mut animal, |phase| matches!(phase, Phase::Drinks(_))), "{guest:?}");
        assert!(distance(animal.at(), WATER) < 1.5 + 0.7, "{guest:?} is away from the water");
        assert!(until(&mut animal, |phase| matches!(phase, Phase::Waits(_))), "{guest:?}");
        assert!(distance(animal.at(), home) < 0.1, "{guest:?}");
    }
}

#[test]
fn who_drinks_looks_at_the_water_and_keeps_only_the_muzzle_in_it() {
    for guest in [Guest::Goat, Guest::Dog, Guest::Zebu] {
        let mut animal = visitor(guest);
        until(&mut animal, |phase| matches!(phase, Phase::Drinks(_)));
        let to_the_middle = minus(WATER, animal.at());
        let muzzle = guest.muzzle();
        let from_the_middle = dot(to_the_middle, animal.facing()) - muzzle;
        assert!((from_the_middle - 1.2).abs() < 0.1, "{guest:?}: {from_the_middle}");
    }
}

#[test]
fn only_the_pig_plays_in_the_middle_of_the_puddle_and_drinks_after_two_whole_turns() {
    let mut pig = visitor(Guest::Pig);
    assert!(until(&mut pig, |phase| matches!(phase, Phase::Plays(_))));
    assert_eq!(pig.at(), WATER);
    let mut played = 0.0;
    while let Phase::Plays(so_far) = pig.phase() {
        played = so_far;
        pig.step(SHORE, &[], STEP);
    }
    assert!((played - 2.0 * PLAY).abs() < 0.1, "{played}");
    assert!(matches!(pig.phase(), Phase::Drinks(_)));
    let mut goat = visitor(Guest::Goat);
    assert!(!until(&mut goat, |phase| matches!(phase, Phase::Plays(_))));
}

#[test]
fn an_animal_is_off_the_road_before_a_bike_passes() {
    for guest in Guest::ALL {
        for speed in [4.0, 8.0, 14.0, 20.0] {
            let mut animal = visitor(guest);
            let is_there = |phase| matches!(phase, Phase::Drinks(_) | Phase::Plays(_));
            until(&mut animal, is_there);
            let mut passing = bike(WATER.1 + 9.0 * speed, speed);
            while passing.at.1 > WATER.1 {
                animal.step(SHORE, &[passing], STEP);
                passing.at.1 -= speed * STEP;
            }
            let half = guest.size()[0] / 2.0;
            let off = animal.at().0.abs() - half;
            assert!(off > HALF_WIDTH, "{guest:?} at {speed} m/s: {:?}", animal.at());
        }
    }
}

#[test]
fn nobody_rides_over_an_animal_even_when_a_bike_appears_from_nowhere() {
    for guest in Guest::ALL {
        let mut animal = visitor(guest);
        until(&mut animal, |phase| matches!(phase, Phase::Drinks(_) | Phase::Plays(_)));
        let mut close = bike(animal.at().1 + 4.0, 12.0);
        close.at.0 = animal.at().0 + 0.1;
        for _ in 0..64 {
            animal.step(SHORE, &[close], STEP);
            close.at.1 -= 12.0 * STEP;
            let to_it = minus(animal.at(), close.at);
            let beside = dot(to_it, right_of(close.ahead)).abs();
            let before = dot(to_it, close.ahead).abs();
            assert!(beside > 0.3 || before > 0.5, "{guest:?} is under the bike");
        }
    }
}

#[test]
fn a_bike_that_stands_a_little_away_disturbs_nobody() {
    let mut goat = visitor(Guest::Goat);
    let watching = bike(WATER.1 + 5.0, 0.0);
    let drinks = (0..64 * 60).any(|_| {
        goat.step(SHORE, &[watching], STEP);
        matches!(goat.phase(), Phase::Drinks(_))
    });
    assert!(drinks);
}

#[test]
fn nobody_goes_to_a_dry_puddle_or_to_one_where_a_bike_comes() {
    let mut goat = visitor(Guest::Goat);
    for _ in 0..64 * 60 {
        goat.step(None, &[], STEP);
        assert!(matches!(goat.phase(), Phase::Waits(_)));
        goat.step(SHORE, &[bike(WATER.1 + 40.0, 10.0)], STEP);
        assert!(matches!(goat.phase(), Phase::Waits(_)));
    }
}

#[test]
fn an_animal_goes_back_when_its_puddle_dries_out() {
    let mut goat = visitor(Guest::Goat);
    until(&mut goat, |phase| matches!(phase, Phase::Drinks(_)));
    for _ in 0..64 * 20 {
        goat.step(None, &[], STEP);
    }
    assert_eq!(goat.at(), goat.bank().at);
}

#[test]
fn whom_the_player_did_not_see_come_is_already_there() {
    let mut pig = visitor(Guest::Pig);
    pig.settle(SHORE, &[]);
    assert_eq!((pig.at(), pig.phase()), (WATER, Phase::Plays(0.0)));
    pig.settle(SHORE, &[bike(WATER.1 + 20.0, 10.0)]);
    assert_eq!(pig.at(), pig.bank().at);
    pig.settle(None, &[]);
    assert_eq!(pig.at(), pig.bank().at);
}

#[test]
fn animals_wait_beside_the_road_where_nothing_else_is() {
    let map = Map::first(56);
    let grounds = Grounds::of(&map, []);
    let mut found = 0;
    for z in -30..30 {
        let water = (1.5, z as f32 * 9.0);
        let Some(bank) = grounds.bank(water, 1) else { continue };
        found += 1;
        assert_eq!(Some(bank), grounds.bank(water, 1));
        let half = bank.guest.size()[0] / 2.0;
        assert!(bank.at.0.abs() - half > HALF_WIDTH, "{bank:?}");
        let ground = Area::around(bank.at, (half, half));
        assert!(!map.buildings().iter().any(|it| it.area.overlaps(ground)), "{bank:?}");
    }
    assert!((15..58).contains(&found), "{found}");
}

#[test]
fn animals_leave_the_road_of_streets_in_every_direction() {
    let map = Map::first(56);
    let grounds = Grounds::of(&map, []);
    let banks = map.pits(&[]).into_iter().filter_map(|pit| grounds.bank_of(Guest::Zebu, pit.at));
    let mut slanted = 0;
    for bank in banks {
        slanted += u32::from(bank.out.0.abs() > 0.1 && bank.out.1.abs() > 0.1);
        assert!((bank.out.0.hypot(bank.out.1) - 1.0).abs() < 1e-3, "{bank:?}");
        let on_a_road = |street: &crate::map::Street| {
            let place = street.locate(bank.at.0, bank.at.1);
            place.beyond == 0.0 && place.across.abs() < HALF_WIDTH
        };
        assert!(!map.streets.iter().any(on_a_road), "{bank:?}");
    }
    assert!(slanted > 5, "{slanted}");
}

#[test]
fn a_noise_sends_whoever_drinks_away_and_a_weak_one_does_not() {
    for guest in Guest::ALL {
        let mut animal = visitor(guest);
        let drinks = |phase| matches!(phase, Phase::Drinks(_));
        assert!(until(&mut animal, drinks));
        animal.hears(Reaction::Looks);
        assert!(drinks(animal.phase()), "{guest:?}");
        animal.hears(Reaction::Starts);
        assert!(until(&mut animal, |phase| matches!(phase, Phase::Flees)), "{guest:?}");
    }
}
