//! Meets animals who run away, animals who make friends, and animals with an owner.

use super::{
    animal::{Animal, LEASH},
    fright::TRUSTS_AFTER,
    plane::{Place, distance},
    *,
};
use crate::{
    crossing,
    map::{BuildingKind, Map},
};

const STEP: f32 = 1.0 / 64.0;
const HOME: Place = (5.6, 0.0);

fn animal(beast: Beast, nature: Nature) -> Animal {
    Animal::new(Home { beast, at: HOME, towards: (-1.0, 0.0), nature }, 7)
}

fn someone(kind: Kind, at: Place, velocity: Place) -> Prey {
    Prey { id: 1, kind, is_player: true, at, velocity, ahead: (0.0, -1.0) }
}

fn person(at: Place) -> Prey {
    someone(Kind::Person, at, (0.0, 0.0))
}

/// What an animal does for so many seconds, with someone at the place of each moment.
fn live(animal: &mut Animal, seconds: f32, who: impl Fn(f32) -> Prey) -> Vec<Event> {
    let moments = (0..(seconds / STEP) as u16).map(|step| f32::from(step) * STEP);
    moments.filter_map(|now| animal.step(&[who(now)], |_| true, STEP)).collect()
}

#[test]
fn a_shy_animal_runs_from_someone_on_foot_and_comes_back() {
    for beast in Beast::ALL {
        let mut shy = animal(beast, Nature::Shy);
        let who = (HOME.0 - 2.0, 0.0);
        assert_eq!(live(&mut shy, 5.0, |_| person(who)), [], "{beast:?}");
        assert!(distance(shy.at(), who) > 5.0, "{beast:?} at {:?}", shy.at());
        live(&mut shy, 30.0, |_| person((0.0, 90.0)));
        assert_eq!(shy.at(), HOME, "{beast:?}");
    }
}

#[test]
fn a_shy_animal_runs_from_a_bike_that_comes_close_and_not_from_one_across_the_road() {
    for (x, runs) in [(3.0, true), (-2.0, false)] {
        let mut dog = animal(Beast::Dog, Nature::Shy);
        let bike = |now: f32| someone(Kind::Bike, (x, 20.0 - 8.0 * now), (0.0, -8.0));
        assert_eq!(live(&mut dog, 3.0, bike), []);
        assert_eq!(distance(dog.at(), HOME) > 2.0, runs, "bike at {x}");
    }
}

#[test]
fn nobody_catches_a_shy_animal_against_a_wall() {
    let mut dog = animal(Beast::Dog, Nature::Shy);
    let is_free = |at: Place| at.0 < 7.0;
    for step in 0..64 * 5_u16 {
        let who = person((HOME.0 - 4.0 + (f32::from(step) * STEP).min(3.0), 0.0));
        dog.step(&[who], is_free, STEP);
        assert!(is_free(dog.at()));
    }
    assert!(distance(dog.at(), (HOME.0 - 1.0, 0.0)) > 5.0, "{:?}", dog.at());
}

#[test]
fn a_cross_dog_warns_whoever_comes_too_close_then_bites_once() {
    for beast in [Beast::Dog, Beast::Goat] {
        let mut cross = animal(beast, Nature::Cross);
        let close = |_| person((HOME.0 - 2.0, 0.0));
        assert_eq!(live(&mut cross, 1.0, close), [], "{beast:?} warns");
        assert_eq!(live(&mut cross, 9.0, close), [Event::Chases(1), Event::Bites(1)]);
        let mut cross = animal(beast, Nature::Cross);
        assert_eq!(live(&mut cross, 20.0, |_| person((HOME.0 - 3.5, 0.0))), []);
    }
}

#[test]
fn a_friendly_animal_trusts_someone_who_stays_calm_and_goes_along() {
    for beast in Beast::ALL {
        let mut friend = animal(beast, Nature::Friendly);
        let stays = |_| person((HOME.0 - 3.0, 0.0));
        assert_eq!(live(&mut friend, TRUSTS_AFTER - 0.5, stays), [], "{beast:?}");
        assert_eq!(live(&mut friend, 1.0, stays), [Event::Befriends(1)], "{beast:?}");
        assert!(friend.is_friend() && friend.hop() > 0.0);
        let walks = |now: f32| someone(Kind::Person, (HOME.0 - 3.0, -1.4 * now), (0.0, -1.4));
        assert_eq!(live(&mut friend, 20.0, walks), [], "{beast:?}");
        let him = (HOME.0 - 3.0, -1.4 * 20.0);
        assert!((0.8..3.0).contains(&distance(friend.at(), him)), "{beast:?} {:?}", friend.at());
    }
}

#[test]
fn two_friends_never_go_at_the_same_place() {
    // Each starts on the side of the other one.
    let mut friends = [(0, HOME), (1, (HOME.0 - 6.0, 1.8))].map(|(others, at)| {
        let home = Home { beast: Beast::Dog, at, towards: (-1.0, 0.0), nature: Nature::Friendly };
        (others, Animal::new(home, 7))
    });
    for (x, kind, speed) in [(HOME.0 - 3.0, Kind::Person, 1.4), (1.6, Kind::Bike, 6.0)] {
        for (others, dog) in &mut friends {
            dog.goes_after(*others);
            live(dog, 4.0, |_| person((HOME.0 - 3.0, 0.0)));
            live(dog, 6.0, |now| someone(kind, (x, -speed * now), (0.0, -speed)));
        }
        let sides = friends.each_ref().map(|(_, dog)| (dog.at().0 - x).signum());
        assert_eq!(sides, [-1.0, 1.0], "left and right of him, {kind:?}");
        let apart = distance(friends[0].1.at(), friends[1].1.at());
        assert!(apart > 1.5, "{apart} m apart, {kind:?}");
        friends.iter_mut().for_each(|(_, dog)| dog.go_home());
    }
}

#[test]
fn nobody_makes_friends_while_he_runs() {
    let mut dog = animal(Beast::Dog, Nature::Friendly);
    let runs = |now: f32| {
        let turn = now * 2.0;
        let at = (HOME.0 + 2.5 * turn.sin(), 2.5 * turn.cos());
        someone(Kind::Person, at, (5.0 * turn.cos(), -5.0 * turn.sin()))
    };
    assert_eq!(live(&mut dog, 20.0, runs), []);
    assert_eq!(dog.at(), HOME);
}

#[test]
fn a_friend_runs_beside_the_bike_never_bites_and_goes_home_in_the_end() {
    let mut dog = animal(Beast::Dog, Nature::Friendly);
    live(&mut dog, 4.0, |_| person((HOME.0 - 3.0, 0.0)));
    let rides = |now: f32| someone(Kind::Bike, (1.6, -6.0 * now), (0.0, -6.0));
    assert_eq!(live(&mut dog, 6.0, rides), []);
    let far = distance(dog.at(), (1.6, -36.0));
    assert!((1.0..3.0).contains(&far), "{far} m from the bike");
    let on = |now: f32| rides(now + 6.0);
    assert_eq!(live(&mut dog, 60.0, on), []);
    assert_eq!(dog.at(), HOME);
    assert!(dog.is_friend(), "it knows him still");
    // The next time, it comes at once.
    live(&mut dog, 0.1, |_| person((HOME.0 - 3.0, 0.0)));
    assert!(matches!(dog.phase(), Phase::Follows(_)), "{:?}", dog.phase());
}

#[test]
fn a_friend_never_goes_farther_than_promised() {
    let mut dog = animal(Beast::Dog, Nature::Friendly);
    live(&mut dog, 4.0, |_| person((HOME.0 - 3.0, 0.0)));
    for step in 0..64 * 30_u16 {
        let bike = someone(Kind::Bike, (1.6, -8.0 * f32::from(step) * STEP), (0.0, -8.0));
        dog.step(&[bike], |_| true, STEP);
        assert!(distance(dog.at(), HOME) < LEASH + 1.0);
    }
}

#[test]
fn an_animal_with_an_owner_looks_at_a_guest_and_stays() {
    for beast in Beast::ALL {
        let mut calm = animal(beast, Nature::Owned);
        let events = live(&mut calm, 20.0, |_| person((HOME.0, 2.0)));
        assert_eq!((events, calm.at()), (vec![], HOME), "{beast:?}");
        assert!(calm.facing().1 > 0.99, "{beast:?}");
    }
}

#[test]
fn most_animals_run_away_some_attack_and_few_make_friends() {
    let map = Map::first(21);
    let crossings = crossing::places(&map, 118, 12, 290.0, 30.0);
    for seed in [1, 2412] {
        let homes = homes(&map, seed, &crossings);
        let count = |nature| homes.iter().filter(|home| home.nature == nature).count();
        let [shy, cross, friendly, owned] = Nature::ALL.map(count);
        assert!(shy > cross && cross > friendly && friendly > 0, "{shy} {cross} {friendly}");
        assert!(friendly * 8 < homes.len(), "{friendly} of {}", homes.len());
        assert!(owned * 12 > homes.len(), "{owned} of {}", homes.len());
    }
}

#[test]
fn an_animal_with_an_owner_lives_beside_a_stall() {
    let map = Map::first(21);
    let buildings = map.buildings();
    let walls = walls(&map);
    let owned: Vec<_> =
        homes(&map, 2412, &[]).into_iter().filter(|home| home.nature == Nature::Owned).collect();
    assert!(!owned.is_empty());
    for home in owned {
        let (x, z) = home.at;
        let mut stalls = buildings.iter().filter(|it| it.kind == BuildingKind::Stall);
        assert!(stalls.any(|it| it.area.distance(x, z) < 1.0), "{home:?}");
        assert!(!walls.iter().any(|wall| wall.contains(x, z)), "{home:?}");
    }
}
