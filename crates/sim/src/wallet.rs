//! Cash can be stolen, mobile money cannot.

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

    /// Takes all cash and returns the loss. A thief never pays a debt.
    pub fn rob(&mut self) -> i64 {
        let loss = self.cash.max(0);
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
    fn a_deposit_costs_its_fee() {
        let mut wallet = Wallet { cash: 900, mobile: 2_000 };
        wallet.deposit_all(50);
        assert_eq!(wallet, Wallet { cash: 0, mobile: 2_850 });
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
