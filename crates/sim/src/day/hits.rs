//! What a driver of a simulated day does after a hit on someone on foot.

use super::apply;
use crate::{
    crash::{Crash, Obstacle},
    tariffs::Tariffs,
    wallet::{Pays, Wallet},
    witnesses::{Answer, Witnesses, resolve},
};

/// What a simulated driver does about the people around someone who fell.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum AfterAHit {
    /// Pays, unless the money is not enough.
    #[default]
    Pays,
    /// Rides away.
    Flees,
}

impl AfterAHit {
    /// One crash of the day. Only a person has someone who asks for money.
    pub(super) fn crash(
        self,
        crash: Crash,
        seen: &mut Witnesses,
        tariffs: &Tariffs,
        wallet: &mut Wallet,
        elapsed: &mut u32,
    ) {
        if crash.obstacle != Obstacle::Person {
            return;
        }
        seen.see_a_hit((0.0, 0.0));
        let can_pay = wallet.holds(Pays::Both) >= tariffs.hits.crowd;
        let answer = if can_pay && self == Self::Pays { Answer::Pay } else { Answer::Flee };
        apply(resolve(answer, tariffs), wallet, elapsed);
        match answer {
            Answer::Pay => seen.take_the_money(),
            Answer::Flee => _ = seen.flee(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn after(plan: AfterAHit, obstacle: Obstacle, cash: i64) -> (i64, bool) {
        let (mut seen, mut wallet) = (Witnesses::default(), Wallet { cash, mobile: 0 });
        let crash = Crash { obstacle, closing: 12.0, clients: 1 };
        plan.crash(crash, &mut seen, &Tariffs::shipped().unwrap(), &mut wallet, &mut 0);
        (cash - wallet.total(), seen.is_wanted())
    }

    #[test]
    fn only_a_driver_with_the_money_can_pay() {
        let price = Tariffs::shipped().unwrap().hits.crowd;
        assert_eq!(after(AfterAHit::Pays, Obstacle::Person, price), (price, false));
        assert_eq!(after(AfterAHit::Pays, Obstacle::Person, price - 1), (0, true));
        assert_eq!(after(AfterAHit::Flees, Obstacle::Person, price), (0, true));
        assert_eq!(after(AfterAHit::Flees, Obstacle::Animal, price), (0, false));
    }
}
