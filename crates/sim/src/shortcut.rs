//! Shortcuts through a back yard, a passage or a stranger's veranda, and the patience of the owner.
//!
//! A shortcut saves time and avoids a police check. Its price: it shakes the client, whatever the
//! driver knocks over must be paid for, and an owner who has had enough closes the way for some
//! days. The owner always warns once before that, nobody is ever hurt, and the road around stays.
//!
//! [`places`] finds the shortcuts of a map.

use crate::{Outcome, tariffs::YardTariffs};

pub mod places;

pub use places::{Kind, Shortcut};

/// How much patience the owner loses when the driver passes, and when he knocks something over.
const PASSES: u8 = 1;
const KNOCKS: u8 = 2;
/// How much patience comes back overnight.
const CALMS_DOWN: u8 = 1;
/// How many days the way stays closed.
pub const CLOSED_FOR: u8 = 3;
/// The least and the most patience of an owner: so many passes until the warning.
pub const PATIENCE: (u8, u8) = (3, 5);

/// The ground of a yard shakes the client once in this many metres.
pub const SHAKES_EVERY: f32 = 8.0;
/// How hard it shakes, as a sudden speed change in metres per second: at rest, and more for each
/// metre per second. A bike at walking pace is comfortable.
const SHAKES: (f32, f32) = (0.6, 0.14);

/// The jolt of the bad ground in a yard for a bike at this speed, in metres per second.
#[must_use]
pub fn shake(speed: f32) -> f32 {
    SHAKES.0 + SHAKES.1 * speed.abs()
}

/// Something in a yard that a bike can knock over. A bike goes through the washing.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Belonging {
    /// A pot on its fire.
    Pot,
    /// A wooden bench.
    Bench,
}

impl Belonging {
    /// What the driver pays for it.
    #[must_use]
    pub fn price(self, yards: &YardTariffs) -> Outcome {
        let paid = match self {
            Self::Pot => yards.pot,
            Self::Bench => yards.bench,
        };
        Outcome { paid, ..Outcome::default() }
    }
}

/// What an owner puts in the way.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Barrier {
    /// Benches, side by side. A fast bike breaks through them, and pays.
    Bench,
    /// A rope across the way.
    Rope,
    /// A rope, and the dog behind it. It only barks.
    Dog,
}

impl Barrier {
    /// Every barrier, in the order in which an owner takes them.
    pub const ALL: [Self; 3] = [Self::Rope, Self::Bench, Self::Dog];

    fn at_turn(turn: u8) -> Self {
        Self::ALL[usize::from(turn) % Self::ALL.len()]
    }
}

/// What the owner shouts after the driver.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Reaction {
    /// Surprise, and they step aside.
    Shouts,
    /// The only warning: the next time, the way is closed.
    Warns,
    /// This was too much: the way is closed from now on.
    Closes(Barrier),
    /// The driver came in although the way is closed. It stays closed for longer.
    StaysClosed(Barrier),
}

/// How an owner feels about the driver. The game keeps it from one day to the next.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Temper {
    /// How much patience is gone.
    lost: u8,
    warned: bool,
    /// For how many more days the way stays closed.
    closed: u8,
    /// How many times the way was closed: the owner takes another barrier each time.
    times: u8,
}

impl Temper {
    /// The driver rides through, and knocks over this many things. `patience` is that of the owner.
    pub fn pass(&mut self, patience: u8, knocked: u8) -> Reaction {
        if let Some(barrier) = self.barrier() {
            self.closed = CLOSED_FOR;
            return Reaction::StaysClosed(barrier);
        }
        let loses = PASSES.saturating_add(knocked.saturating_mul(KNOCKS));
        self.lost = self.lost.saturating_add(loses).min(patience);
        if self.warned {
            self.closed = CLOSED_FOR;
            self.times = self.times.wrapping_add(1);
            return Reaction::Closes(Barrier::at_turn(self.times.wrapping_sub(1)));
        }
        if self.lost >= patience {
            self.warned = true;
            return Reaction::Warns;
        }
        Reaction::Shouts
    }

    /// A night goes by. The owner calms down, and a closed way opens again after some days, as if
    /// nothing had happened.
    pub fn sleep(&mut self) {
        if self.closed > 0 {
            self.closed -= 1;
            if self.closed == 0 {
                *self = Self { times: self.times, ..Self::default() };
            }
            return;
        }
        self.lost = self.lost.saturating_sub(CALMS_DOWN);
        self.warned &= self.lost > 0;
    }

    /// What closes the way now, if anything does.
    #[must_use]
    pub fn barrier(&self) -> Option<Barrier> {
        (self.closed > 0).then(|| Barrier::at_turn(self.times.wrapping_sub(1)))
    }

    /// Whether the owner has warned the driver, and closes the way the next time.
    #[must_use]
    pub fn has_warned(&self) -> bool {
        self.warned && self.closed == 0
    }

    /// The four numbers that the game saves.
    #[must_use]
    pub fn to_numbers(&self) -> [u8; 4] {
        [self.lost, u8::from(self.warned), self.closed, self.times]
    }

    /// Reads what [`Self::to_numbers`] wrote. A damaged text never closes a way for ever.
    #[must_use]
    pub fn from_numbers([lost, warned, closed, times]: [u8; 4]) -> Self {
        let closed = closed.min(CLOSED_FOR);
        // Nobody closes a way without a warning.
        Self { lost: lost.min(PATIENCE.1), warned: warned > 0 || closed > 0, closed, times }
    }
}

#[cfg(test)]
mod tests {
    use fastrand::Rng;

    use super::*;
    use crate::comfort::{Comfort, Mood};

    const PATIENT: u8 = PATIENCE.1;

    fn pass_until_closed(temper: &mut Temper) -> Barrier {
        loop {
            if let Reaction::Closes(barrier) = temper.pass(PATIENCE.0, 0) {
                return barrier;
            }
        }
    }

    /// The longest shortcut of the first map is about 120 m long.
    #[test]
    fn a_slow_client_stays_calm_and_a_fast_one_gets_off() {
        let mood = |speed| {
            let mut client = Comfort::default();
            (0..(120.0 / SHAKES_EVERY) as u8).for_each(|_| client.jolt(shake(speed)));
            client.mood()
        };
        assert_eq!([4.0, 9.5, 14.0].map(mood), [Mood::Calm, Mood::Worried, Mood::WantsOff]);
    }

    #[test]
    fn the_owner_shouts_then_warns_once_then_closes_the_way() {
        let mut temper = Temper::default();
        let said: Vec<_> = (0..4).map(|_| temper.pass(3, 0)).collect();
        let rope = Reaction::Closes(Barrier::Rope);
        assert_eq!(said, [Reaction::Shouts, Reaction::Shouts, Reaction::Warns, rope]);
        assert_eq!(temper.barrier(), Some(Barrier::Rope));
    }

    #[test]
    fn a_broken_pot_uses_more_patience_than_a_pass() {
        let passes = |knocked| {
            let mut temper = Temper::default();
            (1..).find(|_| temper.pass(PATIENT, knocked) == Reaction::Warns)
        };
        assert_eq!((passes(0), passes(1)), (Some(5), Some(2)));
    }

    #[test]
    fn no_way_is_closed_without_a_warning_whatever_happens() {
        let mut rng = Rng::with_seed(82);
        for _ in 0..2_000 {
            let patience = rng.u8(PATIENCE.0..=PATIENCE.1);
            let (mut temper, mut warned) = (Temper::default(), false);
            for _ in 0..40 {
                if rng.f32() < 0.3 {
                    temper.sleep();
                    warned &= temper.has_warned() || temper.barrier().is_some();
                    continue;
                }
                match temper.pass(patience, rng.u8(0..4)) {
                    Reaction::Warns => {
                        assert!(!warned, "warned twice");
                        warned = true;
                    }
                    Reaction::Closes(_) => assert!(warned, "closed without a warning"),
                    Reaction::Shouts | Reaction::StaysClosed(_) => {}
                }
            }
        }
    }

    #[test]
    fn a_closed_way_opens_again_after_some_days_and_the_owner_has_forgotten() {
        let mut temper = Temper::default();
        pass_until_closed(&mut temper);
        for day in 1..=CLOSED_FOR {
            assert!(temper.barrier().is_some(), "open on day {day}");
            temper.sleep();
        }
        assert_eq!(temper.barrier(), None);
        assert_eq!(temper.pass(PATIENCE.0, 0), Reaction::Shouts);
    }

    #[test]
    fn who_comes_in_although_it_is_closed_waits_longer() {
        let mut temper = Temper::default();
        let barrier = pass_until_closed(&mut temper);
        temper.sleep();
        assert_eq!(temper.pass(PATIENCE.0, 0), Reaction::StaysClosed(barrier));
        (1..CLOSED_FOR).for_each(|_| temper.sleep());
        assert_eq!(temper.barrier(), Some(barrier));
        temper.sleep();
        assert_eq!(temper.barrier(), None);
    }

    #[test]
    fn days_without_a_visit_give_the_patience_back() {
        let mut temper = Temper::default();
        while temper.pass(PATIENT, 0) != Reaction::Warns {}
        (0..PATIENT).for_each(|_| temper.sleep());
        assert!(!temper.has_warned());
        assert_eq!(temper.to_numbers(), Temper::default().to_numbers());
    }

    #[test]
    fn the_owner_takes_another_barrier_each_time() {
        let mut temper = Temper::default();
        let seen = [(); 4].map(|()| {
            let barrier = pass_until_closed(&mut temper);
            (0..CLOSED_FOR).for_each(|_| temper.sleep());
            barrier
        });
        assert_eq!(seen[..3], Barrier::ALL);
        assert_eq!(seen[3], seen[0]);
    }

    #[test]
    fn a_temper_comes_back_from_its_numbers_and_a_damaged_one_opens_again() {
        let mut temper = Temper::default();
        pass_until_closed(&mut temper);
        assert_eq!(Temper::from_numbers(temper.to_numbers()), temper);
        let mut damaged = Temper::from_numbers([u8::MAX; 4]);
        (0..CLOSED_FOR).for_each(|_| damaged.sleep());
        assert_eq!(damaged.barrier(), None);
        let _ = damaged.pass(PATIENT, u8::MAX);
    }
}
