//! Three men in uniform, and no single reflex that beats them all.
//!
//! Nobody presses a button to answer them. Where the driver stops, or that they ride through, is
//! the answer.

use crate::{
    Outcome,
    tariffs::{CheckpointTariffs, Durations},
    weather::Weather,
};

/// Chance of a check on a ride over a road that is neither good nor bad.
const USUAL_CHANCE: f32 = 0.20;
const PAPERS_VALID_CHANCE: f32 = 0.85;
const ESCAPE_CHANCE: f32 = 0.5;
/// How often a second officer waits on the way around a check. With less, always turning off would
/// earn more than reading the officers.
const SECOND_CHANCE: f32 = 0.6;

/// The officers watch a driver from this far before the line, in metres. Before that, the driver
/// can still turn off.
pub const WATCHED: f32 = 40.0;
/// The officers do not see someone who rides further from the middle of the road, in metres.
pub const OUT_OF_THE_WAY: f32 = 20.0;
/// A colleague of the driver waits this far before the line and warns them, in metres.
pub const WARNED: f32 = WATCHED + 50.0;
/// A driver who stops this close to the line answers, in metres.
pub(crate) const REACH: f32 = 14.0;
/// This far behind the line, the driver fled, in metres.
const PAST: f32 = 4.0;
/// A driver who stops this far from the middle of the road, on the side of the officer, pulled
/// over to talk, in metres.
pub const PULLED_OVER: f32 = 4.0;
/// A bike slower than this has stopped, in metres per second.
const STOPPED: f32 = 0.5;
/// How long a stop lasts before it is an answer, in seconds.
const ANSWER: f32 = 1.0;
/// Someone who turned around and is this far from the line is forgotten, in metres.
const FORGOTTEN: f32 = 60.0;

/// Chance that a ride over a road of this quality meets a check, from 0 for a bad road to 1 for a
/// good one. Good roads are where the police wait.
#[must_use]
pub fn chance_on(road: f32) -> f32 {
    USUAL_CHANCE * (0.25 + 1.5 * road.clamp(0.0, 1.0))
}

/// Whether the papers are valid today, for a `roll` between 0 and 1.
#[must_use]
pub fn papers_are_valid(roll: f32) -> bool {
    roll < PAPERS_VALID_CHANCE
}

/// How much more often the police stop a driver without a light in the rain.
const SEEN_WITHOUT_LIGHT: f32 = 1.2;

/// Whether this driver rides without a light although the rain asks for one. The driver has a
/// light when the headlamp is on and not broken.
#[must_use]
pub fn lacks_light(weather: Weather, has_light: bool) -> bool {
    weather == Weather::Rain && !has_light
}

/// Chance of a check, from the usual one, for a driver who lacks a light or not.
#[must_use]
pub fn chance_for(usual: f32, lacks_light: bool) -> f32 {
    if lacks_light { (usual * SEEN_WITHOUT_LIGHT).min(1.0) } else { usual }
}

/// What an honest officer finds wrong.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Fault {
    /// The papers are not valid.
    Papers,
    /// Two clients sit on the bike.
    Crowd,
    /// The driver rides in the rain without a light.
    Light,
}

impl Fault {
    /// The worst fault, if there is any. The driver pays for that one only.
    #[must_use]
    pub fn found(papers_valid: bool, clients: usize, lacks_light: bool) -> Option<Self> {
        if !papers_valid {
            Some(Self::Papers)
        } else if clients > 1 {
            Some(Self::Crowd)
        } else {
            lacks_light.then_some(Self::Light)
        }
    }
}

/// Whether someone who flees a corrupt officer gets away, for a `roll` between 0 and 1.
#[must_use]
pub fn gets_away(roll: f32) -> bool {
    roll < ESCAPE_CHANCE
}

/// Whether a second officer waits on the way around a check, for a `roll` between 0 and 1.
#[must_use]
pub fn second_waits(roll: f32) -> bool {
    roll < SECOND_CHANCE
}

/// Who is really standing at the checkpoint.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Officer {
    /// Checks papers and lets the rider go.
    Honest,
    /// Always finds a fault, until paid.
    Corrupt,
    /// A thief in uniform.
    Impostor,
}

impl Officer {
    /// Who stands there, for a `roll` between 0 and 1.
    #[must_use]
    pub fn picked(roll: f32) -> Self {
        match roll {
            ..0.4 => Self::Honest,
            ..0.7 => Self::Corrupt,
            _ => Self::Impostor,
        }
    }
}

/// What the rider does.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Response {
    /// Stop and show the papers.
    Stop,
    /// Stop and bargain.
    Negotiate,
    /// Accelerate.
    Flee,
}

/// A driver who rides up to a check.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Approach {
    watched: bool,
    /// How long the bike has stopped, in seconds.
    still: f32,
}

impl Approach {
    /// Whether the officers watch the driver.
    #[must_use]
    pub fn is_watched(&self) -> bool {
        self.watched
    }

    /// The driver rides on for some seconds, `before` metres before the line and `aside` metres
    /// from the middle of the road towards the officer. Returns their answer once it is clear.
    pub fn ride(&mut self, before: f32, aside: f32, speed: f32, seconds: f32) -> Option<Response> {
        if before > FORGOTTEN {
            *self = Self::default();
        }
        self.watched |= (0.0..=WATCHED).contains(&before) && aside.abs() <= OUT_OF_THE_WAY;
        if !self.watched {
            return None;
        }
        if before < -PAST {
            return Some(Response::Flee);
        }
        if speed.abs() > STOPPED || before > REACH {
            self.still = 0.0;
            return None;
        }
        self.still += seconds;
        let answer = if aside >= PULLED_OVER { Response::Negotiate } else { Response::Stop };
        (self.still >= ANSWER).then_some(answer)
    }
}

/// Resolves a checkpoint. `fault` only matters when stopping for an honest officer.
/// `escaped` only matters when fleeing a corrupt officer.
#[must_use]
pub fn resolve(
    officer: Officer,
    response: Response,
    fault: Option<Fault>,
    escaped: bool,
    tariffs: &CheckpointTariffs,
) -> Outcome {
    let cost = |paid, delay| Outcome { paid, delay, ..Outcome::default() };
    match (officer, response) {
        (Officer::Honest, Response::Stop) => match fault {
            None => cost(0, 5),
            Some(Fault::Crowd) => cost(tariffs.crowd_fine, 20),
            Some(Fault::Light) => cost(tariffs.light_fine, 20),
            Some(Fault::Papers) => cost(tariffs.fine, 20),
        },
        (Officer::Honest, Response::Negotiate) => cost(tariffs.fine * 2, 30),
        (Officer::Honest, Response::Flee) => cost(tariffs.fine * 3, 40),
        (Officer::Corrupt, Response::Stop) => cost(tariffs.gombo, 150),
        (Officer::Corrupt, Response::Negotiate) => cost(tariffs.gombo, 10),
        (Officer::Corrupt, Response::Flee) if escaped => Outcome::default(),
        (Officer::Corrupt, Response::Flee) => cost(tariffs.gombo * 3, 40),
        (Officer::Impostor, Response::Flee) => Outcome::default(),
        (Officer::Impostor, Response::Stop | Response::Negotiate) => {
            Outcome { delay: 15, robbed: true, ..Outcome::default() }
        }
    }
}

/// What it costs to turn off before the check and go around it: nothing but time, and a bad road.
#[must_use]
pub fn go_around(tariffs: &Durations) -> Outcome {
    Outcome { delay: tariffs.detour, ..Outcome::default() }
}

#[cfg(test)]
mod tests {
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
            let fault = Fault::found(papers_valid, 1, lacks_light);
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

    const TARIFFS: CheckpointTariffs =
        CheckpointTariffs { fine: 1_000, light_fine: 200, crowd_fine: 300, gombo: 400 };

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
        let outcome =
            resolve(Officer::Honest, Response::Stop, Some(Fault::Papers), false, &TARIFFS);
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
}
