//! Two bikes that meet: who gives way, who backs away and who waits.

use super::{rider::STUBBORN_FOR, *};

const HORN: Plea = Plea { horn: true, headlamp: false };
const HEADLAMP: Plea = Plea { horn: false, headlamp: true };
const BOTH: Plea = Plea { horn: true, headlamp: true };

#[test]
fn a_rider_who_backed_away_once_does_not_do_it_sooner_the_next_time() {
    for seed in 0..50 {
        let mut rider = Rider::new(Manner::Ordinary, seed);
        let across = rider.home();
        let close = [OtherBike { faces_me: true, ..bike(across, 2.4, 0.0) }];
        let further = [OtherBike { ahead: 5.0, ..close[0] }];
        let sight = Sight { across, speed: 0.0, hazards: &[], bikes: &close, client: None };
        let backs = |choices: Vec<Choice>| choices.iter().any(|choice| choice.speed < 0.0);
        assert!(backs(choices(&mut rider, &sight, 15.0)));
        choices(&mut rider, &Sight { bikes: &[], ..sight }, 3.0);
        let again = choices(&mut rider, &Sight { bikes: &further, ..sight }, 2.0);
        assert!(!backs(again), "seed {seed}");
    }
}

#[test]
fn a_rider_stays_stubborn_for_three_seconds_at_most() {
    for seed in 0..50 {
        let mut rider = Rider::new(Manner::Ordinary, seed);
        let across = rider.home();
        let signals = Signals { arm_out: Some(Side::Right), ..Signals::default() };
        let bikes = [OtherBike { signals, faces_me: true, ..bike(across, 5.0, 0.0) }];
        let sight = Sight { across, speed: 0.0, hazards: &[], bikes: &bikes, client: None };
        let choices = choices(&mut rider, &sight, STUBBORN_FOR + 0.5);
        let stubborn = choices.iter().filter(|choice| choice.signals.light).count();
        let seconds = stubborn as f32 * BEAT;
        assert!((STUBBORN_FOR - 0.2..STUBBORN_FOR + 0.2).contains(&seconds), "{seconds} s");
    }
}

/// Whether a rider backs away from a bike right in front of them.
fn backs_away(seed: u64, behind: Option<OtherBike>) -> bool {
    let mut rider = Rider::new(Manner::Ordinary, seed);
    let across = rider.home();
    let front = OtherBike { faces_me: true, ..bike(across, 2.4, 0.0) };
    let bikes: Vec<_> = [front].into_iter().chain(behind).collect();
    let sight = Sight { across, speed: 0.0, hazards: &[], bikes: &bikes, client: None };
    choices(&mut rider, &sight, 15.0).iter().any(|choice| choice.speed < 0.0)
}

#[test]
fn a_rider_too_close_to_turn_backs_away() {
    assert!((0..50).all(|seed| backs_away(seed, None)));
}

#[test]
fn a_rider_never_backs_into_the_bike_behind_them() {
    for seed in 0..50 {
        let across = Rider::new(Manner::Ordinary, seed).home();
        assert!(!backs_away(seed, Some(bike(across, -2.4, 0.0))), "seed {seed}");
    }
}

#[test]
fn a_horn_that_starts_makes_some_riders_change_their_mind_at_once() {
    let changed = (0..200).filter(|&seed| {
        let mut rider = Rider::new(Manner::Ordinary, seed);
        let (across, speed) = (rider.home(), rider.manner().pace());
        let quiet = [bike(across, 36.0, -5.0)];
        let loud = [OtherBike { plea: HORN, ..quiet[0] }];
        let sight = Sight { across, speed, hazards: &[], bikes: &quiet, client: None };
        let held = rider.choose(&sight, BEAT).signals.light;
        held && !rider.choose(&Sight { bikes: &loud, ..sight }, BEAT).signals.light
    });
    assert!(changed.count() > 20);
}

#[test]
fn the_horn_and_the_headlamp_each_make_giving_way_more_likely() {
    let chance = |plea| (0..100u8).filter(|&roll| gives_way(plea, f32::from(roll) / 100.0)).count();
    assert!(chance(Plea::default()) > 0);
    assert!(chance(HORN) > chance(Plea::default()));
    assert!(chance(HEADLAMP) > chance(Plea::default()));
    assert!(chance(BOTH) > chance(HORN).max(chance(HEADLAMP)));
}

#[test]
fn nothing_makes_giving_way_sure() {
    assert!(!gives_way(BOTH, 0.99));
}

/// The first moments of a meeting on the rider's own line, one for each of 200 riders.
fn meetings(plea: Plea) -> impl Iterator<Item = (f32, Moment)> {
    (0..200).map(move |seed| {
        let mut rider = Rider::new(Manner::Ordinary, seed);
        let home = rider.home();
        let scene =
            Scene { bikes: vec![OtherBike { plea, ..bike(home, 36.0, -5.0) }], ..Scene::default() };
        (home, *ride(&mut rider, &scene, 1.0).last().unwrap())
    })
}

fn holding(plea: Plea) -> usize {
    meetings(plea).filter(|(_, moment)| moment.choice.signals.light).count()
}

#[test]
fn a_rider_who_keeps_their_line_shows_a_light() {
    for (home, moment) in meetings(Plea::default()) {
        let signals = moment.choice.signals;
        assert!(signals.light != signals.arm_out.is_some(), "{moment:?} from {home}");
    }
}

#[test]
fn some_riders_give_way_and_some_do_not() {
    assert!((20..180).contains(&holding(Plea::default())), "{}", holding(Plea::default()));
}

#[test]
fn more_riders_give_way_to_a_horn_but_not_all() {
    assert!((1..holding(Plea::default())).contains(&holding(HORN)), "{}", holding(HORN));
}

#[test]
fn a_rider_stops_before_a_bike_that_blocks_the_whole_road() {
    for seed in 0..50 {
        let mut rider = Rider::new(Manner::Hurried, seed);
        let bikes = wall(80.0, 0.0).into_iter().map(|b| OtherBike { faces_me: true, ..b });
        let ride = ride(&mut rider, &Scene { bikes: bikes.collect(), ..Scene::default() }, 15.0);
        let furthest = ride.iter().map(|moment| moment.along).fold(0.0, f32::max);
        assert!(furthest < 80.0 - 2.0, "seed {seed} rides to {furthest}");
    }
}

#[test]
fn a_rider_ends_up_going_around_a_bike_that_never_moves() {
    for seed in 0..200 {
        let mut rider = Rider::new(Manner::Ordinary, seed);
        let other = OtherBike { faces_me: true, ..bike(rider.home(), 50.0, 0.0) };
        let ride = ride(&mut rider, &Scene { bikes: vec![other], ..Scene::default() }, 25.0);
        assert!(ride.last().unwrap().along > 60.0, "seed {seed} is stuck");
        let through = ride.iter().find(|moment| {
            (moment.along - 50.0).abs() < 1.5 && (moment.across - other.across).abs() < 0.6
        });
        assert_eq!(through, None, "seed {seed} rides through the bike");
    }
}
