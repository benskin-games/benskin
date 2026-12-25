//! What happens to the bike each time that a simulated driver leaves it.

use fastrand::Rng;

use crate::{
    on_foot::RUNNING_SPEED,
    parts::Broken,
    shop::{Item, Kit},
    tariffs::Tariffs,
    theft::{Company, Event, Parked, Spot, flight, loan::Loan},
    wallet::{Pays, Wallet},
};

/// Keeps the thieves apart from what happens on the road, which has the same seed.
const THEFT_SEED: u64 = 0x7E1F_0F0B_1CE5_0058;
/// How far the bike stands from the counter, in metres.
const TO_THE_COUNTER: f32 = 12.0;
/// How often the first free place in the dark has a lamp.
const UNDER_A_LAMP: f32 = 0.4;
/// How often other drivers stand at the first free place.
const COLLEAGUES: f32 = 0.1;
/// How often someone else at least is there: a trader, or other drivers.
const SOMEONE: f32 = 0.45;
/// How often a driver who looks back at each moment sees the clue in time.
const SEES_THE_CLUE: f32 = 0.8;
/// How long he needs to understand what the noise is, from and to, in seconds: a driver who looks
/// back, and one who does not.
const REACTS: [(f32, f32); 2] = [(0.5, 3.5), (1.0, 12.0)];

/// Where a driver leaves the bike.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Parks {
    /// At the first free place.
    #[default]
    Anywhere,
    /// The same, and pays someone to look after the bike each time that he can.
    WithAGuard,
    /// Beside other drivers every time, wherever they stand. It takes longer.
    BesideColleagues,
    /// At the first free place in the light. In the dark, he pays a trader who is there, or looks
    /// for other drivers.
    ReadsThePlace,
}

impl Parks {
    /// Every way to park.
    pub const ALL: [Self; 4] =
        [Self::Anywhere, Self::WithAGuard, Self::BesideColleagues, Self::ReadsThePlace];
}

/// How a driver looks after the parked bike.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Habit {
    /// Where he leaves it.
    pub parks: Parks,
    /// Whether he looks back at it while he waits.
    pub looks_back: bool,
    /// Whether he buys his own bike back once he can, after a theft.
    pub buys_back: bool,
}

impl Default for Habit {
    /// A careful driver, without any protection.
    fn default() -> Self {
        Self { parks: Parks::Anywhere, looks_back: true, buys_back: false }
    }
}

/// One stop, off the bike.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct Away {
    pub(super) seconds: u32,
    pub(super) is_dark: bool,
}

/// The first free place.
pub(super) fn first_place(rng: &mut Rng, is_dark: bool) -> Spot {
    let (lamp, company) = (rng.f32() < UNDER_A_LAMP, rng.f32());
    let company = match company {
        ..COLLEAGUES => Company::Colleagues,
        ..SOMEONE => Company::Trader,
        _ => Company::Nobody,
    };
    Spot { lit: lamp || !is_dark, company }
}

/// The parked bike through one day.
pub(super) struct Parking {
    habit: Habit,
    pub(super) loan: Loan,
    pub(super) stolen: u32,
    rng: Rng,
}

impl Parking {
    pub(super) fn new(habit: Habit, loan: Loan, seed: u64) -> Self {
        Self { habit, loan, stolen: 0, rng: Rng::with_seed(seed ^ THEFT_SEED) }
    }

    /// Leaves the bike for one stop. Returns the time that it costs more, in seconds.
    pub(super) fn leave(
        &mut self,
        away: Away,
        kit: &mut Kit,
        broken: &mut Broken,
        wallet: &mut Wallet,
        tariffs: &Tariffs,
    ) -> u32 {
        let (spot, mut lost) = self.choose(away.is_dark, tariffs);
        let mut parked = Parked::new(kit.has(Item::Padlock), self.rng.f32());
        let guard = tariffs.theft.guard;
        let pays = match self.habit.parks {
            Parks::WithAGuard => true,
            Parks::ReadsThePlace => !spot.lit,
            Parks::Anywhere | Parks::BesideColleagues => false,
        };
        if pays && parked.can_be_guarded(spot) && wallet.spend(guard, Pays::Both) {
            parked.guard();
        }
        if self.is_stolen(&mut parked, spot, away.seconds) {
            // All chances are drawn, whatever happens, so that each day keeps its luck.
            let (comes, catches) = (self.rng.f32(), self.rng.f32());
            let is_chased = spot.company == Company::Colleagues || flight::colleague_comes(comes);
            if is_chased {
                lost += tariffs.time.chase;
            }
            if !is_chased || !flight::simulated_catch(catches) {
                self.stolen += 1;
                *broken = Broken::default();
                lost += self.loan.lose_the_bike(kit, wallet, tariffs).delay;
            }
        }
        lost
    }

    /// Where he leaves the bike, and how long it took to find the place.
    fn choose(&mut self, is_dark: bool, tariffs: &Tariffs) -> (Spot, u32) {
        let first = first_place(&mut self.rng, is_dark);
        let company = first.company;
        let looks_for_colleagues = match self.habit.parks {
            Parks::Anywhere | Parks::WithAGuard => false,
            Parks::BesideColleagues => company != Company::Colleagues,
            Parks::ReadsThePlace => !first.lit && company == Company::Nobody,
        };
        if looks_for_colleagues {
            (Spot { company: Company::Colleagues, ..first }, tariffs.time.park)
        } else {
            (first, 0)
        }
    }

    /// Plays the stop second by second.
    fn is_stolen(&mut self, parked: &mut Parked, spot: Spot, seconds: u32) -> bool {
        let (least, most) = REACTS[usize::from(!self.habit.looks_back)];
        let reacts = least + (most - least) * self.rng.f32();
        let sees = self.habit.looks_back && self.rng.f32() < SEES_THE_CLUE;
        let runs = TO_THE_COUNTER / RUNNING_SPEED;
        let mut back_in = seconds as f32;
        loop {
            // He stands beside the bike from then on.
            let is_back = back_in <= 0.0;
            match parked.wait(spot, is_back, 1.0) {
                Some(Event::SomeoneCame) if sees => back_in = back_in.min(reacts + runs),
                Some(Event::Noise) => back_in = back_in.min(reacts + runs),
                Some(Event::RodeOff) => return true,
                Some(Event::GaveUp) => return false,
                _ if is_back => return false,
                _ => {}
            }
            back_in -= 1.0;
        }
    }

    pub(super) fn buy_back_in_the_evening(
        &mut self,
        kit: &mut Kit,
        wallet: &mut Wallet,
        tariffs: &Tariffs,
    ) {
        if self.habit.buys_back {
            self.loan.buy_back(Pays::Both, kit, wallet, tariffs);
        }
    }
}
