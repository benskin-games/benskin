//! Three men in uniform, and no single reflex that beats them all.

use crate::{Outcome, tariffs::CheckpointTariffs};

/// Who is really standing at the checkpoint.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Officer {
    /// Checks papers and lets the rider go.
    Honest,
    /// Always finds a fault, until paid.
    Corrupt,
    /// A thief in uniform.
    Impostor,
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

/// Resolves a checkpoint. `escaped` only matters when fleeing a corrupt officer.
#[must_use]
pub fn resolve(
    officer: Officer,
    response: Response,
    papers_valid: bool,
    escaped: bool,
    tariffs: &CheckpointTariffs,
) -> Outcome {
    let cost = |paid, delay| Outcome { paid, delay, ..Outcome::default() };
    match (officer, response) {
        (Officer::Honest, Response::Stop) if papers_valid => cost(0, 5),
        (Officer::Honest, Response::Stop) => cost(tariffs.fine, 20),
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

#[cfg(test)]
mod tests {
    use super::*;

    const TARIFFS: CheckpointTariffs = CheckpointTariffs { fine: 1_000, gombo: 400 };

    #[test]
    fn valid_papers_cost_nothing_with_an_honest_officer() {
        let outcome = resolve(Officer::Honest, Response::Stop, true, false, &TARIFFS);
        assert_eq!(outcome.paid, 0);
    }

    #[test]
    fn bribing_an_honest_officer_doubles_the_fine() {
        let outcome = resolve(Officer::Honest, Response::Negotiate, true, false, &TARIFFS);
        assert_eq!(outcome.paid, 2_000);
    }

    #[test]
    fn stopping_for_a_corrupt_officer_still_costs_the_bribe() {
        let outcome = resolve(Officer::Corrupt, Response::Stop, true, false, &TARIFFS);
        assert_eq!(outcome.paid, TARIFFS.gombo);
    }

    #[test]
    fn stopping_for_a_corrupt_officer_waits_150_seconds() {
        let outcome = resolve(Officer::Corrupt, Response::Stop, true, false, &TARIFFS);
        assert_eq!(outcome.delay, 150);
    }

    #[test]
    fn bargaining_with_a_corrupt_officer_costs_the_bribe() {
        let outcome = resolve(Officer::Corrupt, Response::Negotiate, true, false, &TARIFFS);
        assert_eq!(outcome.paid, TARIFFS.gombo);
    }

    #[test]
    fn stopping_for_an_honest_officer_without_valid_papers_costs_the_fine() {
        let outcome = resolve(Officer::Honest, Response::Stop, false, false, &TARIFFS);
        assert_eq!(outcome.paid, TARIFFS.fine);
    }

    #[test]
    fn fleeing_a_corrupt_officer_costs_three_bribes_when_caught() {
        let outcome = resolve(Officer::Corrupt, Response::Flee, true, false, &TARIFFS);
        assert_eq!(outcome.paid, TARIFFS.gombo * 3);
    }

    #[test]
    fn stopping_for_an_impostor_empties_the_pocket() {
        assert!(resolve(Officer::Impostor, Response::Stop, true, false, &TARIFFS).robbed);
    }

    #[test]
    fn fleeing_an_impostor_costs_nothing() {
        let outcome = resolve(Officer::Impostor, Response::Flee, true, false, &TARIFFS);
        assert_eq!(outcome, Outcome::default());
    }
}
