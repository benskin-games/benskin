//! Simulated drivers and the people who move house. Their rule is in [`crate::moving`].

use fastrand::Rng;

use super::CLUE_READING_CHANCE;
use crate::{
    comfort::Mood,
    destination::{ACROSS_THE_TOWN, TO_THE_NEXT_TOWN, Way},
    fare::Fare,
    hurry::careful_ride,
    moving::{LEAVES_TOWN, Luggage, Piece, Ropes, Struggle, fuel, paid, price},
    riding::TOP_SPEED,
    tariffs::Tariffs,
};

/// Keeps the people who move house apart from the other luck of a day.
const MOVING_SEED: u64 = 0x3B0F_11E5_5EED_0225;

/// Who moves house on this day, and how their ride goes.
pub(super) fn dice(seed: u64) -> Rng {
    Rng::with_seed(seed ^ MOVING_SEED)
}

/// How often such a client waits beside a market.
const AT_THE_MARKET: f32 = 0.3;
/// The road shakes the load once in this many metres, and at most this hard, in metres per second.
const BETWEEN_JOLTS: f32 = 25.0;
const HARDEST: f32 = 2.6;
/// The struggle of an animal between two jolts goes in this many steps.
const STEPS: u32 = 12;
/// A driver who takes no chances ties the ropes again after this many metres.
const OFTEN: f32 = 100.0;

/// What a driver does with someone who has a whole room to move.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Moves {
    /// Rides on.
    #[default]
    Never,
    /// Takes them, and never looks back at the load.
    RushesOn,
    /// Stops all the time to tie the ropes.
    TiesOften,
    /// Stops when the load leans, and is wrong one time in five. Goes back for what fell.
    LooksBack,
}

/// How such a ride ended.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct Moved {
    /// What the client paid, less the fuel, in FCFA.
    pub(super) earned: i64,
    /// How long it took, in seconds.
    pub(super) seconds: u32,
}

impl Moves {
    /// The next client, when they move house and this driver takes them.
    /// `pays` tells what they pay for a way.
    pub(super) fn next(
        self,
        rng: &mut Rng,
        tariffs: &Tariffs,
        pays: impl Fn(Way) -> Fare,
    ) -> Option<Moved> {
        let luggage = Luggage::of(rng.f32(), rng.f32() < AT_THE_MARKET)?;
        let (shortest, longest) = ACROSS_THE_TOWN;
        let mut metres = shortest + (longest - shortest) * rng.f32();
        if rng.f32() < LEAVES_TOWN && luggage != Luggage::Pig {
            metres += TO_THE_NEXT_TOWN;
        }
        let mut fare = pays(Way::usual_metres(metres));
        fare.price += price(luggage, &tariffs.moving);
        (self != Self::Never).then(|| self.ride(luggage, (metres, fare), rng, tariffs))
    }

    fn ride(
        self,
        luggage: Luggage,
        (metres, fare): (f32, Fare),
        rng: &mut Rng,
        tariffs: &Tariffs,
    ) -> Moved {
        let time = &tariffs.time;
        let mut seconds = Way::usual_metres(metres).seconds as u32 + time.load;
        let (mut on_the_rack, mut missing) = (luggage.pieces().to_vec(), Vec::new());
        let (mut ropes, mut untied) = (Ropes::default(), 0.0);
        let mut struggle = Struggle::default();
        for _ in 0..(metres / BETWEEN_JOLTS) as u32 {
            let shaken = ropes.jolt(rng.f32() * HARDEST);
            let alive = on_the_rack.iter().any(|it| it.is_alive());
            let step = (careful_ride(BETWEEN_JOLTS) - careful_ride(0.0)) / STEPS as f32;
            let wriggled =
                alive && (0..STEPS).any(|_| struggle.pass(step, TOP_SPEED / 2.0, &mut ropes));
            let fell = if shaken || wriggled { on_the_rack.pop() } else { None };
            untied += BETWEEN_JOLTS;
            let looks = rng.f32() < CLUE_READING_CHANCE;
            match (self, fell) {
                (Self::LooksBack, Some(piece)) if looks => {
                    on_the_rack.push(piece);
                    seconds += time.fetch;
                }
                (_, Some(piece)) => missing.push(piece),
                (_, None) => {}
            }
            let ties = match self {
                Self::Never | Self::RushesOn => false,
                Self::TiesOften => untied >= OFTEN,
                Self::LooksBack => ropes.lean() && looks,
            };
            if ties && !on_the_rack.is_empty() {
                ropes = Ropes::default();
                untied = 0.0;
                seconds += time.tie;
            }
        }
        let earned = received(fare, &missing, tariffs) - fuel(metres, &tariffs.costs);
        Moved { earned, seconds }
    }
}

/// A careful ride leaves them calm, so they tip. A thing that is lost only costs its own share, as in
/// the game.
fn received(fare: Fare, missing: &[Piece], tariffs: &Tariffs) -> i64 {
    paid(Mood::Calm.payment(fare), missing, &tariffs.moving)
}
