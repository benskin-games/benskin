//! Shortcuts in a simulated day: three owners, who remember the driver from one day to the next.

use fastrand::Rng;

use super::apply;
use crate::{
    Outcome,
    shortcut::{Belonging, PATIENCE, Reaction, Temper},
    tariffs::Tariffs,
    wallet::Wallet,
};

/// Keeps the yards of strangers apart from the other luck of a day.
pub(super) const YARDS_SEED: u64 = 0x5AFE_C0DE_4A2D_0199;
/// How many shortcuts a town has: one of each kind.
pub const OWNERS: usize = 3;
/// Chance that a shortcut lies on the way of a ride.
const ON_THE_WAY: f32 = 0.3;
/// Chance that the driver knocks something over on the way through.
const KNOCK_CHANCE: f32 = 0.1;
/// Share of the police checks of a usual ride that stand on the part of the road that a shortcut
/// leaves out. On a longer ride, more of them stand elsewhere.
const CHECKS_LEFT_OUT: f32 = 0.5;
/// Share of the shortcuts whose ground shakes the client, for a driver who does not slow down.
const SHAKES: f32 = 0.25;

/// When a simulated driver takes a shortcut.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Shortcuts {
    /// Stays on the road.
    #[default]
    Never,
    /// Takes every one, and finds out in front of the barrier that it is closed.
    Always,
    /// Leaves an owner alone after the warning, until they have calmed down.
    HeedsTheWarning,
}

/// What a shortcut did to a ride.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(super) struct Ridden {
    /// The seconds that it saved.
    pub saved: u32,
    /// The driver went around the police check, if there was one.
    pub avoids_check: bool,
    /// The bad ground shook the client.
    pub shaken: bool,
}

impl Shortcuts {
    fn goes_in(self, owner: &Temper) -> bool {
        match self {
            Self::Never => false,
            Self::Always => true,
            Self::HeedsTheWarning => !owner.has_warned() && owner.barrier().is_none(),
        }
    }

    /// One ride of the day. What the driver knocks over is paid at once.
    pub(super) fn ride(
        self,
        owners: &mut [Temper; OWNERS],
        rng: &mut Rng,
        exposure: f32,
        tariffs: &Tariffs,
        wallet: &mut Wallet,
        elapsed: &mut u32,
    ) -> Ridden {
        // Every driver of a day meets the same chances.
        let (is_there, number) = (rng.f32() < ON_THE_WAY, rng.usize(..OWNERS));
        let (knocks, what) = (rng.f32() < KNOCK_CHANCE, rng.bool());
        let (avoids_check, shaken) =
            (rng.f32() * exposure.max(1.0) < CHECKS_LEFT_OUT, rng.f32() < SHAKES);
        let owner = &mut owners[number];
        if !is_there || !self.goes_in(owner) {
            return Ridden::default();
        }
        if owner.barrier().is_some() {
            apply(Outcome { delay: tariffs.time.turn_back, ..Outcome::default() }, wallet, elapsed);
            return Ridden::default();
        }
        let spread = PATIENCE.1 - PATIENCE.0 + 1;
        let reaction = owner.pass(PATIENCE.0 + number as u8 % spread, u8::from(knocks));
        debug_assert!(!matches!(reaction, Reaction::StaysClosed(_)));
        if knocks {
            let what = if what { Belonging::Pot } else { Belonging::Bench };
            apply(what.price(&tariffs.yards), wallet, elapsed);
        }
        Ridden { saved: tariffs.time.shortcut, avoids_check, shaken }
    }
}
