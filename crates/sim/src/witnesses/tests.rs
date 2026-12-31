use super::*;

const HERE: Place = (3.0, -40.0);

fn tariffs() -> Tariffs {
    Tariffs::shipped().unwrap()
}

fn after_a_hit() -> Witnesses {
    let mut seen = Witnesses::default();
    seen.see_a_hit(HERE);
    seen
}

fn after_a_flight() -> Witnesses {
    let mut seen = after_a_hit();
    assert_eq!(seen.wait((3.0, -40.0 - FLED - 1.0), 10.0, 0.1), Some(Change::Fled));
    seen
}

#[test]
fn people_come_to_the_bike_once_it_stops() {
    let mut seen = after_a_hit();
    assert_eq!(seen.wait((3.0, -45.0), 8.0, 0.1), None);
    assert_eq!(seen.wait((3.0, -52.0), 0.0, 0.1), Some(Change::Gather));
    assert_eq!(seen.wait((3.0, -52.0), 0.0, 0.1), None, "they come twice");
    // From where they stand now, and not from where someone fell.
    assert_eq!(seen.wait((3.0, -70.0), 8.0, 0.1), None);
    assert!(seen.wait_for_money() && !seen.is_wanted());
}

#[test]
fn who_pays_owes_nothing_more() {
    let mut seen = after_a_hit();
    assert_eq!(resolve(Answer::Pay, &tariffs()).paid, tariffs().hits.crowd);
    seen.take_the_money();
    assert_eq!(seen, Witnesses::default());
    assert_eq!(seen.wait((0.0, 900.0), 10.0, 0.1), None);
}

#[test]
fn who_rides_away_or_lets_them_wait_is_wanted() {
    assert_eq!(resolve(Answer::Flee, &tariffs()), Outcome::default());
    assert!(after_a_flight().is_wanted());
    let mut waits = after_a_hit();
    assert_eq!(waits.wait(HERE, 0.0, PATIENCE - 1.0), Some(Change::Gather));
    assert_eq!(waits.wait(HERE, 0.0, 2.0), Some(Change::Fled));
    assert!(waits.is_wanted() && !waits.wait_for_money());
}

#[test]
fn several_hits_at_one_place_are_one_claim() {
    let mut seen = after_a_hit();
    let _ = seen.wait(HERE, 0.0, 10.0);
    let before = seen;
    seen.see_a_hit((4.0, -41.0));
    assert_eq!(seen, before);
}

#[test]
fn the_next_real_officer_takes_the_price_of_the_flight_once() {
    let check = Outcome { paid: 100, delay: 7, ..Outcome::default() };
    let tariffs = tariffs();
    for officer in [Officer::Honest, Officer::Corrupt] {
        for response in [Response::Stop, Response::Negotiate, Response::Flee] {
            let mut seen = after_a_flight();
            let first = seen.at_a_check((officer, response), false, check, &tariffs);
            assert_eq!(first, (Outcome { paid: 100 + tariffs.hits.fled, ..check }, true));
            let second = seen.at_a_check((officer, response), false, check, &tariffs);
            assert_eq!(second, (check, false), "{officer:?} takes it twice");
        }
    }
}

#[test]
fn a_thief_in_uniform_and_an_officer_left_behind_change_nothing() {
    for met in [(Officer::Impostor, Response::Stop), (Officer::Corrupt, Response::Flee)] {
        let mut seen = after_a_flight();
        let after = seen.at_a_check(met, true, Outcome::default(), &tariffs());
        assert_eq!(after, (Outcome::default(), false), "{met:?}");
        assert!(seen.is_wanted(), "{met:?}");
    }
}

#[test]
fn a_driver_who_did_nothing_pays_nothing_more() {
    let met = (Officer::Honest, Response::Stop);
    let after = Witnesses::default().at_a_check(met, false, Outcome::default(), &tariffs());
    assert_eq!(after, (Outcome::default(), false));
}

#[test]
fn a_saved_game_keeps_the_flight_and_makes_one_of_an_open_claim() {
    for seen in [after_a_flight(), after_a_hit()] {
        assert!(Witnesses::from_text(seen.to_text()).is_wanted());
    }
    for text in ["", "nonsense", "wanted 3", Witnesses::default().to_text()] {
        assert_eq!(Witnesses::from_text(text), Witnesses::default(), "{text}");
    }
}
