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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn following_a_bandit_ends_in_robbery() {
        let tariffs = Tariffs::shipped().unwrap();
        assert!(resolve_bandit(BanditResponse::Continue, &tariffs).robbed);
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
