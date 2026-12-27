use super::*;
use crate::map::PlaceKind;
use crate::tariffs::Tariffs;

fn falls(ropes: &mut Ropes, jolts: usize, speed_change: f32) -> usize {
    (0..jolts).filter(|_| ropes.jolt(speed_change)).count()
}

#[test]
fn a_careful_ride_never_loosens_the_ropes() {
    let mut ropes = Ropes::default();
    assert_eq!(falls(&mut ropes, 1_000, 1.1), 0);
    assert_eq!(ropes, Ropes::default());
}

#[test]
fn the_load_leans_before_anything_falls() {
    let mut ropes = Ropes::default();
    let warned = (0..100).find(|_| ropes.jolt(2.0) || ropes.lean());
    assert!(warned.is_some() && ropes.lean() && ropes.loose() < 1.0);
    assert_eq!(falls(&mut ropes, 4, 2.0), 1);
}

#[test]
fn a_short_stop_ties_the_ropes_again() {
    let mut ropes = Ropes::default();
    falls(&mut ropes, 5, 2.0);
    assert!(!ropes.tie(0.5) && ropes.loose() > 0.0);
    assert!(ropes.tie(TIES), "the driver hears it once");
    assert!(!ropes.tie(1.0));
}

#[test]
fn a_crash_throws_something_off_at_once() {
    assert!(Ropes::default().jolt(8.0));
}

#[test]
fn a_pig_gets_free_on_the_best_road_and_a_stop_in_time_holds_it() {
    let (mut pig, mut ropes) = (Struggle::default(), Ropes::default());
    assert!((0..700).any(|_| pig.pass(0.1, 10.0, &mut ropes)));
    let (mut pig, mut ropes) = (Struggle::default(), Ropes::default());
    for _ in 0..6_000 {
        assert!(!pig.pass(0.1, 10.0, &mut ropes));
        if ropes.lean() {
            ropes.tie(TIES);
        }
    }
}

#[test]
fn a_pig_pulls_to_both_sides_then_rests_and_a_slow_bike_calms_it() {
    let mut pig = Struggle::default();
    let (mut fast, mut slow) = (Ropes::default(), Ropes::default());
    let pulls: Vec<_> = (0..140)
        .map(|_| {
            pig.pass(0.1, 10.0, &mut fast);
            pig.pull()
        })
        .collect();
    assert!(pulls[..110].iter().all(|&it| it == 0.0), "it rests first");
    assert!(pulls.iter().any(|&it| it > 0.2) && pulls.iter().any(|&it| it < -0.2));
    let mut pig = Struggle::default();
    (0..140).for_each(|_| assert!(!pig.pass(0.1, CALMS - 1.0, &mut slow)));
    assert!(0.0 < slow.loose() && slow.loose() < 0.5 * fast.loose());
}

fn of_1_000(beside_a_market: bool, wanted: impl Fn(Luggage) -> bool) -> usize {
    let all = (0..1_000_u16).map(|it| f32::from(it) / 1_000.0);
    all.filter_map(|roll| Luggage::of(roll, beside_a_market)).filter(|&it| wanted(it)).count()
}

#[test]
fn a_few_clients_move_house_and_pigs_only_come_from_the_market() {
    for luggage in Luggage::OF_A_MOVE {
        for market in [false, true] {
            let count = of_1_000(market, |it| it == luggage);
            assert!((45..=55).contains(&count), "{luggage:?}: {count} of 1,000");
        }
    }
    assert_eq!(of_1_000(false, |it| it == Luggage::Pig), 0);
    assert!((145..=155).contains(&of_1_000(true, |it| it == Luggage::Pig)));
}

#[test]
fn the_market_has_its_street_and_its_place_and_the_main_street_has_none() {
    let map = Map::first(1);
    assert!(is_beside_a_market(&map, (70.7, -80.0)) && is_beside_a_market(&map, (66.0, 448.0)));
    assert!(!is_beside_a_market(&map, (5.0, 0.0)));
}

#[test]
fn people_bring_a_pig_from_every_market() {
    let map = Map::first(1);
    assert!(map.markets().any(|it| it.kind == PlaceKind::CattleMarket));
    assert!(map.markets().all(|it| is_beside_a_market(&map, it.at)));
}

#[test]
fn each_thing_makes_the_bike_heavier() {
    let braking = |luggage: Luggage| loaded(Handling::PLAYER, luggage.pieces()).braking;
    assert_eq!(loaded(Handling::PLAYER, &[]), Handling::PLAYER);
    assert!(braking(Luggage::Household) < braking(Luggage::Suitcases));
    assert!(braking(Luggage::Pig) > 0.7 * Handling::PLAYER.braking);
}

#[test]
fn each_thing_pays_more_and_each_lost_one_costs() {
    let moving = Tariffs::shipped().unwrap().moving;
    let extra = |luggage| price(luggage, &moving);
    assert!(extra(Luggage::Household) > extra(Luggage::Suitcases));
    assert_eq!(extra(Luggage::Pig), moving.animal);
    assert_eq!(paid(5_000, &[], &moving), 5_000);
    assert_eq!(paid(5_000, &[Piece::Bag], &moving), 5_000 - moving.lost);
    assert_eq!(paid(5_000, &[Piece::Pig], &moving), 5_000 - moving.lost_animal);
    assert_eq!(paid(100, &[Piece::Bag; 4], &moving), 0);
}

#[test]
fn a_driver_with_a_box_finds_three_times_as_many_loads_and_the_heavy_ones() {
    let all = || (0..1_000_u16).map(|it| f32::from(it) / 1_000.0);
    for market in [false, true] {
        let found: Vec<_> = all().filter_map(|roll| Luggage::for_a_box(roll, market)).collect();
        let count = |wanted| found.iter().filter(|&&it| it == wanted).count();
        for luggage in Luggage::FOR_A_BOX {
            assert!((145..=155).contains(&count(luggage)), "{luggage:?}: {}", count(luggage));
        }
        assert_eq!(count(Luggage::Pig) > 0, market);
    }
}

#[test]
fn nobody_brings_a_heavy_thing_to_a_bike() {
    for market in [false, true] {
        let mut all = (0..1_000_u16).filter_map(|it| Luggage::of(f32::from(it) / 1_000.0, market));
        assert!(all.all(|luggage| luggage.pieces().iter().all(|piece| !piece.is_heavy())));
    }
}

#[test]
fn heavy_things_pay_and_cost_more_than_a_suitcase_and_less_than_a_pig() {
    let moving = Tariffs::shipped().unwrap().moving;
    assert!(moving.piece < moving.heavy && moving.heavy < moving.animal);
    assert!(moving.lost < moving.lost_heavy && moving.lost_heavy < moving.lost_animal);
    assert_eq!(price(Luggage::Sacks, &moving), 6 * moving.heavy);
    assert_eq!(price(Luggage::WholeHome, &moving), moving.heavy + 5 * moving.piece);
}

#[test]
fn a_box_carries_six_sacks_better_than_a_rack_carries_a_pig() {
    let rides =
        |luggage: Luggage, kind| loaded_on(kind, Handling::PLAYER, luggage.pieces()).braking;
    let sacks = rides(Luggage::Sacks, BikeKind::Cargo);
    assert!(sacks < Handling::PLAYER.braking && sacks > rides(Luggage::Pig, BikeKind::Taxi));
}
