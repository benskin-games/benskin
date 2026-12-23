//! Bandits who climb on as clients, and clients who jump off without paying.

use crate::{Outcome, comfort::Comfort, tariffs::Tariffs};

/// Answer to a client whose directions feel wrong.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BanditResponse {
    /// Refuse the ride.
    Refuse,
    /// Turn towards a lit crossroads.
    Reroute,
    /// Follow the directions.
    Continue,
}

/// Resolves a ride with a disguised bandit.
#[must_use]
pub fn resolve_bandit(response: BanditResponse, tariffs: &Tariffs) -> Outcome {
    match response {
        BanditResponse::Refuse => Outcome { delay: 5, ..Outcome::default() },
        BanditResponse::Reroute => Outcome { delay: 60, ..Outcome::default() },
        BanditResponse::Continue => {
            Outcome { repair: tariffs.costs.repair, delay: 60, robbed: true, ..Outcome::default() }
        }
    }
}

const RUNAWAY_CHANCE: f32 = 0.10;

/// Whether a client with this `roll` between 0 and 1 plans to flee with the fare.
#[must_use]
pub fn plans_to_flee(roll: f32) -> bool {
    roll < RUNAWAY_CHANCE
}

/// Answer to a client who runs away with the fare ("baptême").
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RunawayResponse {
    /// Go after the client.
    Chase,
    /// Forget the fare and keep working.
    LetGo,
}

/// Money and time left after a client ran away.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RunawayOutcome {
    /// Fare recovered, in FCFA.
    pub recovered: i64,
    /// Tip lost because another client was kept waiting, in FCFA.
    pub tip_lost: i64,
    /// Time lost, in seconds.
    pub delay: u32,
}

/// What a client who was calm pays less, after the longest chase.
fn lost_by_a_calm_client(tariffs: &Tariffs) -> i64 {
    let mut client = Comfort::default();
    let before = client.mood().payment(&tariffs.income);
    client.chase(tariffs.time.chase as f32);
    before - client.mood().payment(&tariffs.income)
}

/// Resolves a runaway client. `caught` only matters when chasing.
#[must_use]
pub fn resolve_runaway(
    response: RunawayResponse,
    caught: bool,
    other_client_on_board: bool,
    tariffs: &Tariffs,
) -> RunawayOutcome {
    match response {
        RunawayResponse::LetGo => RunawayOutcome { recovered: 0, tip_lost: 0, delay: 0 },
        RunawayResponse::Chase => RunawayOutcome {
            recovered: if caught { tariffs.income.fare } else { 0 },
            tip_lost: if other_client_on_board { lost_by_a_calm_client(tariffs) } else { 0 },
            delay: tariffs.time.chase,
        },
    }
}

/// How far a client goes, in metres.
pub const RIDE_LENGTH: f32 = 120.0;
/// A client gets off a bike that is slower than this, in metres per second.
pub const STOPPED: f32 = 1.0;

/// The way of an honest client.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Trip {
    /// In metres.
    ridden: f32,
}

/// Where a client is on their way.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Stage {
    /// Not there yet.
    OnTheWay,
    /// The client holds the fare up and waits for a stop.
    Arrived,
    /// The bike stopped: the client pays and leaves.
    Pays,
}

impl Trip {
    /// Rides on for a moment.
    pub fn ride(&mut self, speed: f32, seconds: f32) -> Stage {
        self.ridden += speed.abs() * seconds;
        if self.ridden < RIDE_LENGTH {
            Stage::OnTheWay
        } else if speed.abs() < STOPPED {
            Stage::Pays
        } else {
            Stage::Arrived
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn following_a_bandit_ends_in_robbery() {
        let tariffs = Tariffs::shipped().unwrap();
        assert!(resolve_bandit(BanditResponse::Continue, &tariffs).robbed);
    }

    #[test]
    fn a_client_pays_at_the_first_stop_after_the_ride_and_never_before() {
        let mut trip = Trip::default();
        assert_eq!(trip.ride(0.0, 60.0), Stage::OnTheWay);
        assert_eq!(trip.ride(10.0, RIDE_LENGTH / 10.0 - 1.0), Stage::OnTheWay);
        assert_eq!(trip.ride(10.0, 2.0), Stage::Arrived);
        assert_eq!(trip.ride(0.0, 0.1), Stage::Pays);
    }

    #[test]
    fn one_client_in_ten_plans_to_flee() {
        let flee = (0..1_000u16).filter(|&roll| plans_to_flee(f32::from(roll) / 1_000.0)).count();
        assert_eq!(flee, 100);
    }

    #[test]
    fn chasing_annoys_the_other_client() {
        let tariffs = Tariffs::shipped().unwrap();
        let outcome = resolve_runaway(RunawayResponse::Chase, true, true, &tariffs);
        assert_eq!(outcome.tip_lost, tariffs.income.tip);
    }

    #[test]
    fn letting_go_loses_only_the_fare() {
        let tariffs = Tariffs::shipped().unwrap();
        let outcome = resolve_runaway(RunawayResponse::LetGo, true, true, &tariffs);
        assert_eq!(outcome, RunawayOutcome { recovered: 0, tip_lost: 0, delay: 0 });
    }
}
