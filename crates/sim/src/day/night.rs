//! Where a simulated driver leaves the bike for the night.

use fastrand::Rng;

use super::parking::Parking;
use crate::{
    night::{Bed, Risk},
    parts::Broken,
    shop::Kit,
    tariffs::Tariffs,
    theft::Spot,
    wallet::Wallet,
};

/// Keeps the nights apart from what happens by day, which has the same seed.
const NIGHT_SEED: u64 = 0x0B1C_E5EE_9500_0287;

/// Where a driver ends the day.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Sleeps {
    /// Where the last client got off.
    Anywhere,
    /// The same, with a guard for the night if he has the money.
    WithAGuard,
    /// At home every time. The way there takes the time of a client.
    AtHome,
    /// Where he is unless the risk is high, then with a guard.
    ReadsThePlace,
}

impl Sleeps {
    /// Every way to end the day.
    pub const ALL: [Self; 4] =
        [Self::Anywhere, Self::WithAGuard, Self::AtHome, Self::ReadsThePlace];

    /// How long before nightfall he stops working, in seconds.
    pub(super) fn way(self, tariffs: &Tariffs) -> u32 {
        if self == Self::AtHome { tariffs.time.way_home } else { 0 }
    }

    fn bed(self, spot: Spot, kit: Kit) -> Bed {
        let here = Bed::Street(spot);
        match self {
            Self::AtHome => Bed::Home,
            Self::WithAGuard => Bed::Guarded,
            Self::ReadsThePlace if here.risk(kit) > Risk::Real => Bed::Guarded,
            Self::Anywhere | Self::ReadsThePlace => here,
        }
    }
}

impl Parking {
    /// The whole night, at one place. Without the money for a guard, the bike stays in the street.
    pub(super) fn sleep(
        &mut self,
        sleeps: Sleeps,
        seed: u64,
        (kit, broken): (&mut Kit, &mut Broken),
        wallet: &mut Wallet,
        tariffs: &Tariffs,
    ) {
        let mut rng = Rng::with_seed(seed ^ NIGHT_SEED);
        let spot = super::parking::first_place(&mut rng, true);
        let mut bed = sleeps.bed(spot, *kit);
        if !bed.pay(wallet, tariffs) {
            bed = Bed::Street(spot);
        }
        if bed.is_robbed(*kit, rng.f32()) {
            self.stolen += 1;
            *broken = Broken::default();
            // The owner brings the old bike in the morning, so nobody waits for it.
            self.loan.lose_the_bike(kit, wallet, tariffs);
        }
    }
}
