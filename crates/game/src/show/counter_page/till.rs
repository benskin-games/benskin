//! What the player chose at the counter, what it costs, and how they pay.

use benskin_sim::{
    bike_kind::BikeKind,
    shop::{Item, Kit},
    wallet::Pays,
};
use bevy::{ecs::system::SystemParam, prelude::*};

use crate::{
    bike::{Bike, Fitted},
    client::Client,
    counter::{Goods, OnTheBike, Order},
    parts::Damage,
    purse::Purse,
    runaway::Prices,
    settings::beside,
    theft::Lent,
};

/// What the player chose at the counter, and which way to pay has the light edge.
#[derive(Resource, Debug, Clone, Copy, PartialEq, Eq)]
pub struct Chosen {
    /// What they look at.
    pub goods: Goods,
    /// What Enter pays with.
    pub pays: Pays,
}

impl Default for Chosen {
    fn default() -> Self {
        Self { goods: Goods::Repair, pays: Pays::Cash }
    }
}

type Things = (&'static Damage, &'static Fitted, &'static Lent);

/// What the bike is like, the money and the prices: all that the counter needs to know.
#[derive(SystemParam)]
pub(super) struct Account<'w, 's> {
    bike: Query<'w, 's, Things, With<Bike>>,
    clients: Query<'w, 's, (), With<Client>>,
    pub(super) purse: Res<'w, Purse>,
    prices: Res<'w, Prices>,
}

impl Account<'_, '_> {
    pub(super) fn bike(&self) -> OnTheBike {
        let clients = self.clients.iter().count();
        self.bike.single().map_or_else(
            |_| default(),
            |(damage, fitted, lent)| {
                let (broken, kit, loan) = (damage.0, fitted.0, lent.0);
                OnTheBike { broken, kit, loan, clients }
            },
        )
    }

    /// Whether the bike has it already, or needs no repair.
    pub(super) fn is_done(&self, goods: Goods) -> bool {
        let bike = self.bike();
        match goods {
            Goods::Repair => bike.broken.is_empty(),
            Goods::OwnBike => !bike.loan.is_old(),
            // There is always another bike to take, unless it waits at the scrapyard.
            Goods::Object(item) if item.bike().is_some() => {
                !bike.kit.has(item) && bike.loan.keeps(item)
            }
            Goods::Object(item) => bike.kit.has(item),
        }
    }

    /// The bike that the player would leave on, when they look at one that they have.
    pub(super) fn swaps_to(&self, goods: Goods) -> Option<BikeKind> {
        let Goods::Object(item) = goods else { return None };
        self.bike().kit.swapped(item).map(Kit::rides)
    }

    /// The whole price, in FCFA.
    pub(super) fn price(&self, goods: Goods) -> i64 {
        let tariffs = &self.prices.0;
        match goods {
            Goods::Repair => self.bike().broken.price(&tariffs.repairs),
            Goods::OwnBike => tariffs.theft.buy_back,
            Goods::Object(_) if self.swaps_to(goods).is_some() => 0,
            Goods::Object(item) => item.price(&tariffs.shop),
        }
    }

    /// What the player would pay now, or `None` when they cannot.
    pub(super) fn price_now(&self, goods: Goods, pays: Pays) -> Option<i64> {
        Order { goods, pays }.price_now(self.bike(), self.purse.wallet(), &self.prices.0)
    }

    /// Whether some clients have to get off before the player can leave on that bike.
    pub(super) fn lacks_seats(&self, goods: Goods, pays: Pays) -> bool {
        Order { goods, pays }.lacks_seats(self.bike(), self.purse.wallet(), &self.prices.0)
    }
}

/// The hands of the player at the counter.
#[derive(SystemParam)]
pub(crate) struct Till<'w, 's> {
    chosen: ResMut<'w, Chosen>,
    account: Account<'w, 's>,
    orders: MessageWriter<'w, Order>,
}

impl Till<'_, '_> {
    /// Starts with what the bike needs most.
    pub(crate) fn open(&mut self) {
        let wanted = |goods: &Goods| !self.account.is_done(*goods);
        let goods = Goods::ALL.into_iter().find(wanted).unwrap_or(Goods::Object(Item::Umbrella));
        self.choose(goods);
    }

    /// Looks at `goods`, and marks the cash unless only the phone can pay for them.
    pub(crate) fn choose(&mut self, goods: Goods) {
        let can = |pays| self.account.price_now(goods, pays).is_some();
        let pays = if !can(Pays::Cash) && can(Pays::Phone) { Pays::Phone } else { Pays::Cash };
        self.chosen.set_if_neq(Chosen { goods, pays });
    }

    /// Goes to the next card, or to the one before it.
    pub(crate) fn turn(&mut self, forward: bool) {
        let is_shown = |goods: &Goods| goods.is_a_card() || !self.account.is_done(*goods);
        let shown: Vec<_> = Goods::ALL.into_iter().filter(is_shown).collect();
        self.choose(beside(&shown, self.chosen.goods, forward));
    }

    pub(crate) fn pay_the_other_way(&mut self) {
        self.chosen.pays = beside(&[Pays::Cash, Pays::Phone], self.chosen.pays, true);
    }

    pub(crate) fn pay_as_marked(&mut self) {
        self.pay(self.chosen.pays);
    }

    pub(crate) fn pay(&mut self, pays: Pays) {
        self.orders.write(Order { goods: self.chosen.goods, pays });
    }
}
