use super::*;

const STEP: f32 = 1.0 / 64.0;

/// The answer of a driver who rides at 10 m/s from 100 m before the line, `aside` metres from
/// the middle, and stops at `stop` metres before it.
fn answer(aside: f32, stop: Option<f32>) -> Option<Response> {
    let mut approach = Approach::default();
    let mut before = 100.0;
    (0..2_000).find_map(|_| {
        let speed = if stop.is_some_and(|stop| before <= stop) { 0.0 } else { 10.0 };
        before -= speed * STEP;
        approach.ride(before, aside, speed, STEP)
    })
}

#[test]
fn where_the_driver_stops_is_the_answer() {
    assert_eq!(answer(0.0, Some(5.0)), Some(Response::Stop));
    assert_eq!(answer(6.0, Some(5.0)), Some(Response::Negotiate));
    assert_eq!(answer(0.0, None), Some(Response::Flee));
}

#[test]
fn a_stop_on_the_other_side_of_the_road_shows_the_papers() {
    assert_eq!(answer(-6.0, Some(5.0)), Some(Response::Stop));
}

#[test]
fn a_stop_far_from_the_line_is_no_answer() {
    assert_eq!(answer(0.0, Some(30.0)), None);
}

#[test]
fn a_short_stop_is_no_answer() {
    let mut approach = Approach::default();
    assert_eq!(approach.ride(5.0, 0.0, 0.0, ANSWER / 2.0), None);
    assert_eq!(approach.ride(4.0, 0.0, 2.0, STEP), None);
    assert_eq!(approach.ride(4.0, 0.0, 0.0, ANSWER / 2.0), None);
}

#[test]
fn a_driver_who_turned_off_early_meets_nobody() {
    assert_eq!(answer(OUT_OF_THE_WAY + 1.0, None), None);
    assert_eq!(answer(OUT_OF_THE_WAY + 1.0, Some(5.0)), None);
}

#[test]
fn a_driver_who_turns_off_too_late_flees() {
    let mut approach = Approach::default();
    assert_eq!(approach.ride(WATCHED - 1.0, 0.0, 10.0, STEP), None);
    assert_eq!(approach.ride(-5.0, 25.0, 10.0, STEP), Some(Response::Flee));
}

#[test]
fn a_driver_who_turns_around_is_forgotten() {
    let mut approach = Approach::default();
    assert_eq!(approach.ride(30.0, 0.0, 10.0, STEP), None);
    assert_eq!(approach.ride(FORGOTTEN + 1.0, 0.0, -10.0, STEP), None);
    assert_eq!(approach, Approach::default());
}

/// At top speed there is time to see the clues, choose and brake.
#[test]
fn a_driver_has_three_seconds_between_the_watch_and_the_line() {
    use crate::riding::{ACCELERATION, TOP_SPEED};
    let to_brake = TOP_SPEED * TOP_SPEED / (2.0 * ACCELERATION);
    assert!(WATCHED + PAST > 3.0 * TOP_SPEED && to_brake < WATCHED - REACH);
}

#[test]
fn a_good_road_has_many_more_checks_than_a_bad_one() {
    assert!(chance_on(1.0) > 5.0 * chance_on(0.0) && chance_on(0.0) > 0.0);
    assert_eq!(chance_on(0.5), USUAL_CHANCE);
}

#[test]
fn each_officer_can_stand_there() {
    let picked = [0.0, 0.39, 0.4, 0.69, 0.7, 1.0].map(Officer::picked);
    let [honest, corrupt, impostor] = [Officer::Honest, Officer::Corrupt, Officer::Impostor];
    assert_eq!(picked, [honest, honest, corrupt, corrupt, impostor, impostor]);
}

#[test]
fn almost_every_officer_in_the_town_on_the_lake_is_an_impostor() {
    let rolls = || (0..100_u8).map(|roll| f32::from(roll) / 100.0);
    let share = |region, who| rolls().filter(|it| Officer::picked_in(region, *it) == who).count();
    assert_eq!(share(Region::LakeTown, Officer::Impostor), 85);
    assert!(share(Region::LakeTown, Officer::Honest) > 0);
    for region in Region::ALL.into_iter().filter(|it| *it != Region::LakeTown) {
        assert!(rolls().all(|it| Officer::picked_in(region, it) == Officer::picked(it)));
    }
}

#[test]
fn only_the_rain_asks_for_a_light() {
    assert!(lacks_light(Weather::Rain, false) && !lacks_light(Weather::Rain, true));
    for weather in [Weather::Dry, Weather::StrongSun] {
        assert!(!lacks_light(weather, false), "{weather:?}");
    }
}

#[test]
fn the_police_stop_a_driver_without_a_light_more_often() {
    assert!(chance_for(0.2, true) > chance_for(0.2, false));
    assert_eq!(chance_for(0.9, true), 1.0);
}

#[test]
fn an_honest_officer_fines_a_missing_light_less_than_bad_papers_and_never_both() {
    let paid = |papers_valid, lacks_light| {
        let fault = Fault::found(papers_valid, 1, lacks_light, Drunk::SOBER);
        resolve(Officer::Honest, Response::Stop, fault, false, &TARIFFS).paid
    };
    assert_eq!((paid(true, false), paid(true, true)), (0, TARIFFS.light_fine));
    assert_eq!((paid(false, false), paid(false, true)), (TARIFFS.fine, TARIFFS.fine));
}

#[test]
fn a_second_officer_waits_often_and_not_always() {
    assert!(second_waits(0.0) && second_waits(0.5) && !second_waits(0.7));
}

#[test]
fn the_way_around_costs_time_and_no_money() {
    let time = crate::tariffs::Tariffs::shipped().unwrap().time;
    let around = go_around(&time);
    assert!(around.delay > 0);
    assert_eq!(around, Outcome { delay: around.delay, ..Outcome::default() });
}

const TARIFFS: CheckpointTariffs = CheckpointTariffs {
    fine: 1_000,
    light_fine: 200,
    crowd_fine: 300,
    drunk_fine: 2_500,
    gombo: 400,
};

#[test]
fn valid_papers_cost_nothing_with_an_honest_officer() {
    let outcome = resolve(Officer::Honest, Response::Stop, None, false, &TARIFFS);
    assert_eq!(outcome.paid, 0);
}

#[test]
fn bribing_an_honest_officer_doubles_the_fine() {
    let outcome = resolve(Officer::Honest, Response::Negotiate, None, false, &TARIFFS);
    assert_eq!(outcome.paid, 2_000);
}

#[test]
fn stopping_for_a_corrupt_officer_still_costs_the_bribe() {
    let outcome = resolve(Officer::Corrupt, Response::Stop, None, false, &TARIFFS);
    assert_eq!(outcome.paid, TARIFFS.gombo);
}

#[test]
fn stopping_for_a_corrupt_officer_waits_150_seconds() {
    let outcome = resolve(Officer::Corrupt, Response::Stop, None, false, &TARIFFS);
    assert_eq!(outcome.delay, 150);
}

#[test]
fn bargaining_with_a_corrupt_officer_costs_the_bribe() {
    let outcome = resolve(Officer::Corrupt, Response::Negotiate, None, false, &TARIFFS);
    assert_eq!(outcome.paid, TARIFFS.gombo);
}

#[test]
fn stopping_for_an_honest_officer_without_valid_papers_costs_the_fine() {
    let outcome = resolve(Officer::Honest, Response::Stop, Some(Fault::Papers), false, &TARIFFS);
    assert_eq!(outcome.paid, TARIFFS.fine);
}

#[test]
fn fleeing_a_corrupt_officer_costs_three_bribes_when_caught() {
    let outcome = resolve(Officer::Corrupt, Response::Flee, None, false, &TARIFFS);
    assert_eq!(outcome.paid, TARIFFS.gombo * 3);
}

#[test]
fn stopping_for_an_impostor_empties_the_pocket() {
    assert!(resolve(Officer::Impostor, Response::Stop, None, false, &TARIFFS).robbed);
}

#[test]
fn fleeing_an_impostor_costs_nothing() {
    let outcome = resolve(Officer::Impostor, Response::Flee, None, false, &TARIFFS);
    assert_eq!(outcome, Outcome::default());
}

/// What this officer takes from a driver who drank a beer, and from a sober one.
fn paid(officer: Officer, response: Response) -> [i64; 2] {
    [Drunk::after(1.0), Drunk::SOBER].map(|drunk| {
        let fault = Fault::found(true, 1, false, drunk);
        resolve(officer, response, fault, false, &TARIFFS).paid
    })
}

#[test]
fn a_drunk_driver_pays_more_to_every_officer_whatever_he_answers() {
    for officer in [Officer::Honest, Officer::Corrupt] {
        for response in [Response::Stop, Response::Negotiate, Response::Flee] {
            let [drunk, sober] = paid(officer, response);
            assert!(drunk > sober, "{officer:?}, {response:?}: {drunk} and {sober}");
        }
    }
}

#[test]
fn alcohol_is_the_worst_fault_and_the_only_one_that_he_pays() {
    assert_eq!(Fault::found(false, 2, true, Drunk::after(1.0)), Some(Fault::Drunk));
    assert_eq!(paid(Officer::Honest, Response::Stop), [TARIFFS.drunk_fine, 0]);
}

#[test]
fn a_drunk_driver_gets_away_less_often() {
    let drunk = Drunk::after(3.0);
    assert!(gets_away(0.4, Drunk::SOBER) && !gets_away(0.4, drunk) && gets_away(0.1, drunk));
}
