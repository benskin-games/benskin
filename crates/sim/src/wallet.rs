//! Cash can be stolen, mobile money cannot.

use crate::{Outcome, tariffs::Tariffs};

/// The rider's money, in FCFA.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Wallet {
    /// Carried by the rider.
    pub cash: i64,
    /// Safe on the phone.
    pub mobile: i64,
}

impl Wallet {
    /// Everything the rider owns.
    #[must_use]
    pub fn total(self) -> i64 {
        self.cash + self.mobile
    }

    /// Pays from cash first, then from mobile money. The balance may become a debt.
    pub fn pay(&mut self, amount: i64) {
        let from_cash = amount.min(self.cash.max(0));
        self.cash -= from_cash;
        self.mobile -= amount - from_cash;
    }

    /// Moves all cash to mobile money, unless the fee would eat it.
    pub fn deposit_all(&mut self, fee: i64) {
        if self.cash > fee {
            self.mobile += self.cash - fee;
            self.cash = 0;
        }
    }

    /// Deposits all cash at a kiosk, for a fee and a detour. Nothing happens, and it costs
    /// nothing, when the fee would eat the cash.
    ///
    /// The outcome reports what was paid. The caller must not take it from the wallet again.
    pub fn deposit(&mut self, tariffs: &Tariffs) -> Option<Outcome> {
        let fee = tariffs.costs.deposit_fee;
        let before = self.total();
        if self.cash <= fee {
            return None;
        }
        self.deposit_all(fee);
        let paid = before - self.total();
        Some(Outcome { paid, delay: tariffs.time.deposit, ..Outcome::default() })
    }

    /// What a thief would take now.
    #[must_use]
    pub fn at_risk(self) -> i64 {
        self.cash.max(0)
    }

    /// Ends the day: the owner of the bike takes their fee, even if it leaves a debt. Returns it.
    pub fn end_the_day(&mut self, tariffs: &Tariffs) -> i64 {
        self.pay(tariffs.costs.owner_fee);
        tariffs.costs.owner_fee
    }

    /// Takes what an encounter cost. Whoever steals the cash comes before whoever wants to be paid.
    pub fn settle(&mut self, outcome: Outcome) {
        if outcome.robbed {
            self.rob();
        }
        self.pay(outcome.paid + outcome.repair);
    }

    /// Takes all cash and returns the loss. A thief never pays a debt.
    pub fn rob(&mut self) -> i64 {
        let loss = self.at_risk();
        self.cash -= loss;
        loss
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn robbery_leaves_mobile_money_untouched() {
        let mut wallet = Wallet { cash: 900, mobile: 2_000 };
        wallet.rob();
        assert_eq!(wallet, Wallet { cash: 0, mobile: 2_000 });
    }

    #[test]
    fn robbery_does_not_erase_a_debt() {
        let mut wallet = Wallet { cash: -100, mobile: 0 };
        assert_eq!(wallet.rob(), 0);
        assert_eq!(wallet, Wallet { cash: -100, mobile: 0 });
    }

    #[test]
    fn an_encounter_takes_the_stolen_cash_and_what_is_owed() {
        let mut wallet = Wallet { cash: 900, mobile: 2_000 };
        wallet.settle(Outcome { paid: 300, ..Outcome::default() });
        assert_eq!(wallet, Wallet { cash: 600, mobile: 2_000 });
        wallet.settle(Outcome { repair: 100, robbed: true, ..Outcome::default() });
        assert_eq!(wallet, Wallet { cash: 0, mobile: 1_900 });
    }

    #[test]
    fn a_deposit_costs_its_fee() {
        let mut wallet = Wallet { cash: 900, mobile: 2_000 };
        wallet.deposit_all(50);
        assert_eq!(wallet, Wallet { cash: 0, mobile: 2_850 });
    }

    #[test]
    fn a_visit_to_the_kiosk_costs_a_fee_and_a_detour() {
        let tariffs = Tariffs::shipped().unwrap();
        let fee = tariffs.costs.deposit_fee;
        let mut wallet = Wallet { cash: fee + 900, mobile: 2_000 };
        let visit = wallet.deposit(&tariffs);
        let expected = Outcome { paid: fee, delay: tariffs.time.deposit, ..Outcome::default() };
        assert_eq!(visit, Some(expected));
        assert!(expected.paid > 0 && expected.delay > 0);
        assert_eq!(wallet, Wallet { cash: 0, mobile: 2_900 });
    }

    #[test]
    fn a_visit_without_enough_cash_costs_nothing() {
        let tariffs = Tariffs::shipped().unwrap();
        let mut wallet = Wallet { cash: tariffs.costs.deposit_fee, mobile: 100 };
        let before = wallet;
        assert_eq!(wallet.deposit(&tariffs), None);
        assert_eq!(wallet, before);
    }

    #[test]
    fn a_thief_takes_what_was_at_risk() {
        for cash in [-100, 0, 900] {
            let mut wallet = Wallet { cash, mobile: 2_000 };
            let at_risk = wallet.at_risk();
            assert_eq!(wallet.rob(), at_risk);
            assert_eq!(wallet.at_risk(), 0);
        }
    }

    #[test]
    fn the_evening_fee_can_leave_a_debt() {
        let tariffs = Tariffs::shipped().unwrap();
        let mut wallet = Wallet { cash: 100, mobile: 0 };
        let fee = wallet.end_the_day(&tariffs);
        assert_eq!(fee, tariffs.costs.owner_fee);
        assert_eq!(wallet.total(), 100 - fee);
    }

    #[test]
    fn payment_uses_cash_before_mobile_money() {
        let mut wallet = Wallet { cash: 300, mobile: 1_000 };
        wallet.pay(500);
        assert_eq!(wallet, Wallet { cash: 0, mobile: 800 });
    }

    #[test]
    fn deposit_is_skipped_when_the_fee_would_eat_it() {
        let mut wallet = Wallet { cash: 40, mobile: 0 };
        wallet.deposit_all(50);
        assert_eq!(wallet, Wallet { cash: 40, mobile: 0 });
    }
}
