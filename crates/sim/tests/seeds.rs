//! Every game has another seed, and each of them must be a good one.

use benskin_sim::{
    chase, crossing,
    map::{Area, Map},
    seeds::{Behaviour, Seeds},
    strays,
    tariffs::Tariffs,
    weather::{Sky, Weather},
};

const GAMES: u64 = 40;

#[test]
fn every_game_has_life_beside_its_streets() {
    let map = Map::first(21);
    for seeds in (1..=GAMES).map(Seeds::of_game) {
        let parties =
            crossing::places(&map, seeds.of(Behaviour::PlacesOfCrossings), 12, 280.0, 30.0);
        assert!(parties.len() >= 10, "{seeds:?}: {} parties", parties.len());
        let beasts = chase::homes(&map, seeds.of(Behaviour::HomesOfBeasts), &parties);
        assert!(beasts.len() >= 10, "{seeds:?}: {} with a temper", beasts.len());
        let others = parties.iter().map(|(kind, at)| kind.ground(*at));
        let others = others.chain(beasts.iter().map(|it| Area::around(it.at, (1.4, 1.4))));
        let strays = strays::homes(&map, seeds.of(Behaviour::HomesOfStrays), others);
        assert!(strays.len() > 50, "{seeds:?}: {} without one", strays.len());
    }
}

/// The first day of a new player does not begin in the rain, and most days have some.
#[test]
fn every_game_has_a_first_day_to_ride_in() {
    let day = Tariffs::shipped().unwrap().time.day;
    let skies: Vec<_> = (1..=GAMES)
        .map(|game| Sky::of_day(Seeds::of_game(game).of(Behaviour::Weather), day))
        .collect();
    assert!(skies.iter().all(|sky| sky.at(0) != Weather::Rain));
    let rainy = |sky: &&Sky| (0..day).step_by(10).any(|second| sky.at(second) == Weather::Rain);
    assert!(skies.iter().filter(rainy).count() as u64 > GAMES / 2);
}
