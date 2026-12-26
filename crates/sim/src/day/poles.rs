//! A pole across the street in a simulated day. It stays there for some nights, unless the driver pays.

use fastrand::Rng;

use super::apply;
use crate::{
    crash::{Crash, Obstacle},
    fallen_pole::{Answer, Down, NIGHTS, breaks, resolve},
    riding::TOP_SPEED,
    shock::Shock,
    tariffs::Tariffs,
    wallet::{Pays, Wallet},
};

/// Keeps poles apart from what else happens on the road.
pub(super) const POLES_SEED: u64 = 0x901E_FA11_5EED_0315;
/// Share of the hard things beside the road that are poles.
const IS_A_POLE: f32 = 0.5;
/// Chance that the closed street lies on the way of a ride.
const ON_THE_WAY: f32 = 0.15;

/// What a simulated driver does about a fallen pole.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum FallenPole {
    /// Takes the way around until the power company comes.
    #[default]
    GoesAround,
    /// Pays as soon as they meet it with the money.
    Pays,
    /// Pays only for a pole that would still lie there for days.
    PaysWhenItLasts,
}

impl FallenPole {
    fn answer(self, down: Down) -> Answer {
        match self {
            Self::Pays => Answer::Pay,
            Self::PaysWhenItLasts if down.nights() == NIGHTS => Answer::Pay,
            Self::GoesAround | Self::PaysWhenItLasts => Answer::GoAround,
        }
    }

    /// One ride of the day, which may lead through the closed street.
    pub(super) fn ride(
        self,
        closed: &mut Option<Down>,
        rng: &mut Rng,
        tariffs: &Tariffs,
        wallet: &mut Wallet,
        elapsed: &mut u32,
    ) {
        // Every driver of a day meets the same chances.
        let is_on_the_way = rng.f32() < ON_THE_WAY;
        let Some(down) = closed.filter(|_| is_on_the_way) else { return };
        let can_pay = wallet.holds(Pays::Both) >= tariffs.poles.repair;
        let answer = if can_pay { self.answer(down) } else { Answer::GoAround };
        apply(resolve(answer, tariffs), wallet, elapsed);
        if answer == Answer::Pay {
            *closed = None;
        }
    }
}

/// Whether this crash brings down a pole.
pub(super) fn knocks_over(crash: Crash, rng: &mut Rng) -> bool {
    let Crash { obstacle, closing, clients } = crash;
    let weight = Shock { obstacle, closing, clients }.bike();
    obstacle == Obstacle::Wall && rng.f32() < IS_A_POLE && breaks(weight, closing)
}

/// A crash with this many clients on board.
pub(super) fn crash(rng: &mut Rng, clients: usize) -> Crash {
    let obstacle = Obstacle::ALL[rng.usize(..Obstacle::ALL.len())];
    let closing = TOP_SPEED * (0.5 + 0.5 * rng.f32());
    Crash { obstacle, closing, clients: clients as u8 }
}
