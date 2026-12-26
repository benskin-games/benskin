use super::*;
use crate::{destination::Way, fare::Conditions, hurry::Hurry, weather::Weather};

fn tariffs() -> Tariffs {
    Tariffs::shipped().unwrap()
}

const VAGUE_AND_QUICK: Clues = Clues { vague: true, never_bargains: true, followed: false };

/// How many of 160,000 strangers are bandits, and how many are honest, among those with clues
/// that pass `with`.
fn among(with: impl Fn(Clues) -> bool) -> (f32, f32) {
    let roll = |it: u32| (it as f32 + 0.5) / 20.0;
    let (mut bandits, mut honest) = (0.0, 0.0);
    for number in 0..160_000_u32 {
        let rolls = [number % 20, number / 20 % 20, number / 400 % 20, number / 8_000];
        let stranger = Stranger::met(rolls.map(roll));
        if with(stranger.clues) {
            *if stranger.is_bandit { &mut bandits } else { &mut honest } += 1.0;
        }
    }
    (bandits, honest)
}

/// How long the average ride of a day takes, in seconds.
const USUAL_SECONDS: f32 = 59.0;

fn usual_price(tariffs: &Tariffs) -> i64 {
    let usual = Conditions {
        weather: Weather::Dry,
        is_dark: false,
        hour: 10.0,
        hurry: Hurry::Ordinary,
        gives_in: 0.5,
    };
    tariffs.income.fare(&Way::usual(USUAL_SECONDS), &usual).price
}

/// What each answer to someone with these clues costs on average, in FCFA: the money, the fare that
/// is lost, and the time at what a usual ride earns.
fn average_cost(with: Clues, answer: Answer, lights: Lights) -> f32 {
    let tariffs = tariffs();
    let price = usual_price(&tariffs);
    let usual = price + tariffs.income.tip;
    let second = usual as f32 / (tariffs.time.ride as f32 + USUAL_SECONDS);
    let cash = 2 * usual;
    let cost = |is_bandit| {
        let (outcome, payment) = resolve(is_bandit, answer, lights, &tariffs);
        let paid = match payment {
            Payment::Nothing => 0,
            Payment::FareOnly => price,
            Payment::ByMood => usual,
        };
        // Whoever refuses keeps the time and the fuel of the ride.
        let ride = if answer == Answer::Refuse { 0 } else { usual };
        let stolen = if outcome.robbed { cash } else { 0 };
        (ride - paid + outcome.paid + outcome.repair + stolen) as f32
            + outcome.delay as f32 * second
    };
    let (bandits, honest) = among(|clues| clues == with);
    (bandits * cost(true) + honest * cost(false)) / (bandits + honest)
}

fn cheapest(with: Clues, lights: Lights, answers: &[Answer]) -> Answer {
    let cost = |answer: &Answer| average_cost(with, *answer, lights);
    *answers.iter().min_by(|one, other| cost(one).total_cmp(&cost(other))).unwrap()
}

const ON_THE_WAY: [Answer; 3] = [Answer::Reroute, Answer::DropOff, Answer::GoOn];

#[test]
fn one_stranger_in_five_is_a_bandit() {
    let (bandits, honest) = among(|_| true);
    assert!((0.19..0.21).contains(&(bandits / (bandits + honest))));
}

#[test]
fn one_clue_is_never_a_proof() {
    for (vague, never_bargains, followed) in
        [(true, false, false), (false, true, false), (false, false, true)]
    {
        let clues = Clues { vague, never_bargains, followed };
        let (bandits, honest) = among(|it| it == clues);
        assert!(bandits * 4.0 < honest, "{clues:?}: {bandits} bandits, {honest} honest");
    }
}

#[test]
fn all_three_clues_are_almost_a_proof() {
    let (bandits, honest) = among(|clues| clues.count() == 3);
    assert!(honest > 0.0 && bandits > 4.0 * honest, "{bandits} bandits, {honest} honest");
}

/// What it costs on average to take someone with these clues, and to do the best thing on the way.
fn cost_of_taking(before: Clues) -> f32 {
    let ways = [false, true].map(|followed| {
        let clues = Clues { followed, ..before };
        let (bandits, honest) = among(|it| it == clues);
        let answer = cheapest(clues, Lights::Near, &ON_THE_WAY);
        ((bandits + honest), average_cost(clues, answer, Lights::Near))
    });
    let all: f32 = ways.iter().map(|(count, _)| count).sum();
    ways.iter().map(|(count, cost)| count * cost).sum::<f32>() / all
}

#[test]
fn refusing_is_best_only_for_someone_vague_who_never_bargains() {
    for (vague, never_bargains) in [(false, false), (true, false), (false, true), (true, true)] {
        let clues = Clues { vague, never_bargains, followed: false };
        let refusing = average_cost(clues, Answer::Refuse, Lights::Near);
        let taking = cost_of_taking(clues);
        assert_eq!(taking < refusing, takes(clues), "{clues:?}: {taking}, {refusing} to refuse");
    }
}

#[test]
fn going_on_is_best_without_a_second_bike() {
    for (vague, never_bargains) in [(false, false), (true, false), (false, true)] {
        let clues = Clues { vague, never_bargains, followed: false };
        for lights in [Lights::Near, Lights::Far] {
            assert_eq!(cheapest(clues, lights, &ON_THE_WAY), Answer::GoOn, "{clues:?}");
            assert_eq!(best_on_the_way(clues, lights), Answer::GoOn);
        }
    }
}

#[test]
fn a_near_crossroads_is_best_for_one_clue_and_a_second_bike() {
    let clues = Clues { vague: true, never_bargains: false, followed: true };
    assert_eq!(cheapest(clues, Lights::Near, &ON_THE_WAY), Answer::Reroute);
    assert_eq!(best_on_the_way(clues, Lights::Near), Answer::Reroute);
}

#[test]
fn dropping_them_off_is_best_far_from_the_lights_and_with_every_clue() {
    let one = Clues { vague: true, never_bargains: false, followed: true };
    let all = Clues { followed: true, ..VAGUE_AND_QUICK };
    for (clues, lights) in [(one, Lights::Far), (all, Lights::Near), (all, Lights::Far)] {
        assert_eq!(cheapest(clues, lights, &ON_THE_WAY), Answer::DropOff, "{clues:?}, {lights:?}");
        assert_eq!(best_on_the_way(clues, lights), Answer::DropOff);
    }
}

#[test]
fn only_going_on_with_a_bandit_ends_in_robbery() {
    let robbed = |is_bandit, answer| resolve(is_bandit, answer, Lights::Near, &tariffs()).0.robbed;
    assert!(robbed(true, Answer::GoOn) && !robbed(false, Answer::GoOn));
    for answer in [Answer::Refuse, Answer::Reroute, Answer::DropOff] {
        assert!(!robbed(true, answer) && !robbed(false, answer), "{answer:?}");
    }
}

#[test]
fn an_honest_client_pays_for_a_detour_and_not_when_left_on_the_way() {
    let pays = |answer| resolve(false, answer, Lights::Near, &tariffs()).1;
    assert_eq!(
        [Answer::GoOn, Answer::Reroute, Answer::DropOff, Answer::Refuse].map(pays),
        [Payment::ByMood, Payment::FareOnly, Payment::Nothing, Payment::Nothing]
    );
}

const STEP: f32 = 1.0 / 64.0;
const FAR: f32 = 500.0;

fn stranger(is_bandit: bool, clues: Clues) -> Stranger {
    Stranger { is_bandit, clues }
}

const BANDIT: Stranger = Stranger {
    is_bandit: true,
    clues: Clues { vague: false, never_bargains: false, followed: false },
};
const RIDES: Step =
    Step { away: 100.0, from_the_lights: FAR, aside: 0.0, speed: 8.0, seconds: STEP };
const STOPS: Step = Step { speed: 0.0, ..RIDES };

/// Everything that happens while this step lasts for some seconds.
fn during(ride: &mut Ride, seconds: f32, step: Step) -> Vec<Moment> {
    (0..(seconds / STEP) as u32).filter_map(|_| ride.go(step)).collect()
}

#[test]
fn the_second_bike_shows_early_in_the_ride_and_once() {
    let clues = Clues { followed: true, ..Clues::default() };
    let mut ride = Ride::new(stranger(false, clues));
    assert_eq!(during(&mut ride, 10.0, STOPS), []);
    assert_eq!(during(&mut ride, 5.0, RIDES), [Moment::SecondBike]);
    assert_eq!(during(&mut ride, 60.0, RIDES), []);
}

#[test]
fn a_vague_stranger_names_another_place_before_the_first_one() {
    let mut ride = Ride::new(stranger(false, Clues { vague: true, ..Clues::default() }));
    assert_eq!(during(&mut ride, 5.0, RIDES), []);
    assert!(ride.has_more_to_say());
    assert_eq!(ride.go(Step { away: THERE_SOON, ..RIDES }), Some(Moment::FurtherOn));
    assert!(!ride.has_more_to_say());
}

/// Close to the place, and further than where a client pays.
const THERE_SOON: f32 = crate::passenger::THERE + 5.0;

#[test]
fn a_bandit_robs_at_the_stop_where_an_honest_client_pays() {
    let there = Step { away: 5.0, ..STOPS };
    let mut ride = Ride::new(BANDIT);
    assert_eq!(during(&mut ride, 5.0, RIDES), []);
    assert_eq!(ride.go(there), Some(Moment::Robs));
    let mut honest = Ride::new(Stranger { is_bandit: false, ..BANDIT });
    during(&mut honest, 5.0, RIDES);
    assert_eq!(honest.go(there), None);
}

#[test]
fn a_bandit_gets_off_at_a_lit_crossroads_once_the_bike_is_slow() {
    let mut ride = Ride::new(BANDIT);
    during(&mut ride, 5.0, RIDES);
    let lit = Step { from_the_lights: 10.0, ..RIDES };
    assert_eq!(during(&mut ride, 2.0, lit), [Moment::WantsOff]);
    assert_eq!(ride.go(Step { speed: 2.0, ..lit }), Some(Moment::GivesUp));
}

#[test]
fn a_bandit_who_was_seen_robs_nobody() {
    let mut ride = Ride::new(BANDIT);
    during(&mut ride, 5.0, RIDES);
    ride.go(Step { from_the_lights: 10.0, ..RIDES });
    assert_eq!(ride.go(Step { away: 5.0, ..STOPS }), Some(Moment::GivesUp));
}

#[test]
fn someone_who_gets_on_under_the_lights_does_not_give_up_there() {
    let mut ride = Ride::new(BANDIT);
    let lit = Step { from_the_lights: 5.0, ..RIDES };
    assert_eq!(during(&mut ride, 1.0, lit), []);
    assert_eq!(during(&mut ride, 5.0, RIDES), []);
    assert_eq!(ride.go(lit), Some(Moment::WantsOff));
}

#[test]
fn an_honest_client_does_not_mind_the_lights() {
    let mut ride = Ride::new(Stranger { is_bandit: false, ..BANDIT });
    during(&mut ride, 5.0, RIDES);
    assert_eq!(during(&mut ride, 5.0, Step { from_the_lights: 5.0, ..STOPS }), []);
}

#[test]
fn whoever_pulls_over_for_a_moment_lets_the_stranger_off() {
    for is_bandit in [true, false] {
        let mut ride = Ride::new(Stranger { is_bandit, ..BANDIT });
        let aside = Step { aside: 3.5, ..STOPS };
        assert_eq!(during(&mut ride, 10.0, aside), [], "they just got on");
        during(&mut ride, 5.0, RIDES);
        assert_eq!(during(&mut ride, 2.0, aside), [], "a short stop");
        assert_eq!(during(&mut ride, 60.0, STOPS), [], "a traffic jam");
        assert_eq!(during(&mut ride, 2.6, aside).first(), Some(&Moment::LetOff));
    }
}
