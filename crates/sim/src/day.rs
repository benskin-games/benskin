//! A full working day, played by a rider with a fixed way of deciding.

use fastrand::Rng;

use crate::{
    Outcome,
    checkpoint::{self, Officer, Response},
    comfort::{Comfort, Mood},
    passenger::{self, BanditResponse, RunawayResponse},
    tariffs::Tariffs,
    wallet::Wallet,
};

const CHECKPOINT_CHANCE: f32 = 0.20;
const BANDIT_CHANCE: f32 = 0.07;
const RUNAWAY_CHANCE: f32 = 0.10;
const SECOND_CLIENT_CHANCE: f32 = 0.35;
const CATCH_CHANCE: f32 = 0.6;
const ESCAPE_CHANCE: f32 = 0.5;
const PAPERS_VALID_CHANCE: f32 = 0.85;
const CLUE_READING_CHANCE: f32 = 0.8;
const ROUGH_ROAD_CHANCE: f32 = 0.25;
const CARELESS_CHANCE: f32 = 0.3;
const BUMPS_ON_A_ROUGH_ROAD: u32 = 6;
const RIDES_BETWEEN_DEPOSITS: u32 = 4;

/// How a simulated rider decides.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Rider {
    /// Stops at every checkpoint.
    AlwaysStops,
    /// Bargains at every checkpoint.
    AlwaysNegotiates,
    /// Flees every checkpoint.
    AlwaysFlees,
    /// Reads the clues, and is wrong one time in five.
    ReadsClues,
}

impl Rider {
    /// Every way of deciding.
    pub const ALL: [Self; 4] =
        [Self::AlwaysStops, Self::AlwaysNegotiates, Self::AlwaysFlees, Self::ReadsClues];

    fn at_checkpoint(self, officer: Officer, rng: &mut Rng) -> Response {
        match self {
            Self::AlwaysStops => Response::Stop,
            Self::AlwaysNegotiates => Response::Negotiate,
            Self::AlwaysFlees => Response::Flee,
            Self::ReadsClues if rng.f32() >= CLUE_READING_CHANCE => Response::Stop,
            Self::ReadsClues => match officer {
                Officer::Honest => Response::Stop,
                Officer::Corrupt => Response::Negotiate,
                Officer::Impostor => Response::Flee,
            },
        }
    }
}

/// How a day ended.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DayReport {
    /// Rides finished before nightfall.
    pub rides: u32,
    /// Money left after fuel, repairs and the owner's fee, in FCFA.
    pub net: i64,
}

fn random_officer(rng: &mut Rng) -> Officer {
    match rng.u8(0..10) {
        0..4 => Officer::Honest,
        4..7 => Officer::Corrupt,
        _ => Officer::Impostor,
    }
}

/// Mood on arrival. Drivers here differ by how they decide, not by how they ride.
fn mood_on_arrival(rng: &mut Rng) -> Mood {
    let rough = rng.f32() < ROUGH_ROAD_CHANCE;
    let careless = rng.f32() < CARELESS_CHANCE;
    let mut client = Comfort::default();
    for _ in 0..BUMPS_ON_A_ROUGH_ROAD {
        let hardest = if rough && careless { 4.0 } else { 1.5 };
        client.jolt(rng.f32() * hardest);
    }
    client.mood()
}

fn apply(outcome: Outcome, wallet: &mut Wallet, elapsed: &mut u32) {
    if outcome.robbed {
        wallet.rob();
    }
    wallet.pay(outcome.paid + outcome.repair);
    *elapsed += outcome.delay;
}

/// Plays one day. The same seed always gives the same day.
#[must_use]
pub fn play(rider: Rider, tariffs: &Tariffs, seed: u64) -> DayReport {
    let mut rng = Rng::with_seed(seed);
    let mut wallet = Wallet::default();
    let mut elapsed = 0;
    let mut rides = 0;

    while elapsed + tariffs.time.ride <= tariffs.time.day {
        elapsed += tariffs.time.ride;
        rides += 1;
        wallet.pay(tariffs.costs.fuel_per_ride);

        if rng.f32() < CHECKPOINT_CHANCE {
            let officer = random_officer(&mut rng);
            let response = rider.at_checkpoint(officer, &mut rng);
            let papers_valid = rng.f32() < PAPERS_VALID_CHANCE;
            let escaped = rng.f32() < ESCAPE_CHANCE;
            let outcome =
                checkpoint::resolve(officer, response, papers_valid, escaped, &tariffs.checkpoint);
            apply(outcome, &mut wallet, &mut elapsed);
        }

        if rng.f32() < BANDIT_CHANCE {
            let suspicious = rng.f32() < CLUE_READING_CHANCE;
            let response =
                if suspicious { BanditResponse::Refuse } else { BanditResponse::Continue };
            apply(passenger::resolve_bandit(response, tariffs), &mut wallet, &mut elapsed);
        } else if rng.f32() < RUNAWAY_CHANCE {
            let other_client = rng.f32() < SECOND_CLIENT_CHANCE;
            let response =
                if other_client { RunawayResponse::LetGo } else { RunawayResponse::Chase };
            let caught = rng.f32() < CATCH_CHANCE;
            let outcome = passenger::resolve_runaway(response, caught, other_client, tariffs);
            wallet.cash += outcome.recovered - outcome.tip_lost;
            elapsed += outcome.delay;
        } else {
            wallet.cash += mood_on_arrival(&mut rng).payment(&tariffs.income);
        }

        if rides % RIDES_BETWEEN_DEPOSITS == 0 {
            wallet.deposit_all(tariffs.costs.deposit_fee);
        }
    }

    wallet.pay(tariffs.costs.owner_fee);
    DayReport { rides, net: wallet.total() }
}

/// Average net result over many days, in FCFA.
#[must_use]
pub fn average_net(rider: Rider, tariffs: &Tariffs, days: u32) -> i64 {
    if days == 0 {
        return 0;
    }
    let total: i64 = (0..days).map(|day| play(rider, tariffs, u64::from(day)).net).sum();
    total / i64::from(days)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn same_seed_gives_the_same_day() {
        let tariffs = Tariffs::shipped().unwrap();
        assert_eq!(play(Rider::ReadsClues, &tariffs, 7), play(Rider::ReadsClues, &tariffs, 7));
    }

    #[test]
    fn no_fixed_reflex_beats_reading_the_clues() {
        let tariffs = Tariffs::shipped().unwrap();
        let reader = average_net(Rider::ReadsClues, &tariffs, 5_000);
        for rider in [Rider::AlwaysStops, Rider::AlwaysNegotiates, Rider::AlwaysFlees] {
            let net = average_net(rider, &tariffs, 5_000);
            assert!(net < reader, "{rider:?} earns {net}, reading the clues earns {reader}");
        }
    }

    #[test]
    fn no_fixed_reflex_earns_more_than_85_percent_of_reading_the_clues() {
        let tariffs = Tariffs::shipped().unwrap();
        let reader = average_net(Rider::ReadsClues, &tariffs, 5_000);
        assert!(reader > 0, "reading the clues must earn something, earns {reader}");
        for rider in [Rider::AlwaysStops, Rider::AlwaysNegotiates, Rider::AlwaysFlees] {
            let net = average_net(rider, &tariffs, 5_000);
            assert!(
                net * 100 <= reader * 85,
                "{rider:?} earns {net}, more than 85% of {reader} (reading the clues)"
            );
        }
    }

    #[test]
    fn a_careful_rider_can_pay_the_owner() {
        let tariffs = Tariffs::shipped().unwrap();
        let net = average_net(Rider::ReadsClues, &tariffs, 5_000);
        assert!(net > 0, "average net is {net}");
    }

    #[test]
    fn the_reader_bargains_with_a_corrupt_officer() {
        let mut rng = Rng::with_seed(7);
        let draws = 10_000;
        let bargains = (0..draws)
            .filter(|_| {
                Rider::ReadsClues.at_checkpoint(Officer::Corrupt, &mut rng) == Response::Negotiate
            })
            .count();
        assert!(
            bargains * 100 > draws * 40,
            "{bargains} bargains in {draws} draws: the reader should bargain with a corrupt officer"
        );
    }

    #[test]
    fn the_reader_is_wrong_one_time_in_five() {
        // An impostor is fled when the clues are read right, and stopped when they are not.
        let mut rng = Rng::with_seed(7);
        let draws = 10_000;
        let wrong = (0..draws)
            .filter(|_| {
                Rider::ReadsClues.at_checkpoint(Officer::Impostor, &mut rng) == Response::Stop
            })
            .count();
        assert!(
            (1_500..=2_500).contains(&wrong),
            "{wrong} stops at an impostor in {draws} draws, expected about one in five"
        );
    }
}
