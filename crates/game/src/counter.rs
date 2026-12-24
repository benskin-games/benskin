//! The counter of the repair shop: the driver stands there on foot, repairs the bike or buys something for
//! it, and pays in cash or by phone. The rules are in `benskin_sim::shop` and
//! `benskin_sim::parts`, and `counter_page.rs` shows the counter.

use avian3d::prelude::*;
use benskin_sim::{
    parts::Broken,
    shop::{self, Item, Kit},
    tariffs::Tariffs,
    wallet::{Pays, Wallet},
};
use bevy::prelude::*;

use crate::{
    bike::{Bike, Fitted},
    busy::Paid,
    client::Client,
    on_foot::OnFoot,
    parts::{Damage, WORKSHOP},
    purse::{self, Purse, Stop},
    runaway::Prices,
};

/// The driver stands at the counter.
#[derive(Message, Debug, Clone, Copy, PartialEq, Eq)]
pub struct AtTheCounter;

/// What the player can choose at the counter.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Goods {
    /// The repair of the broken parts.
    Repair,
    /// Something for the bike.
    Object(Item),
}

impl Goods {
    /// Everything, in the order of the screen.
    pub const ALL: [Self; 4] = [
        Self::Repair,
        Self::Object(Item::Umbrella),
        Self::Object(Item::Padlock),
        Self::Object(Item::Finish),
    ];

    /// Whether the counter has it today. Nobody can steal a parked bike yet, so a padlock would do
    /// nothing for its price: it comes with that rule.
    #[must_use]
    pub fn is_for_sale(self) -> bool {
        self != Self::Object(Item::Padlock)
    }
}

/// The player pays for something.
#[derive(Message, Debug, Clone, Copy, PartialEq, Eq)]
pub struct Order {
    /// What they want.
    pub goods: Goods,
    /// What they pay with.
    pub pays: Pays,
}

/// What a visit costs, when the driver can pay for it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Visit {
    paid: i64,
    delay: u32,
}

impl Order {
    /// Takes the price and does the work. Nothing changes when the counter refuses.
    fn fill(
        self,
        broken: &mut Broken,
        kit: &mut Kit,
        wallet: &mut Wallet,
        tariffs: &Tariffs,
    ) -> Option<Visit> {
        if !self.goods.is_for_sale() {
            return None;
        }
        let outcome = match self.goods {
            Goods::Repair => broken.repair(self.pays, wallet, tariffs)?,
            Goods::Object(item) => shop::buy(item, self.pays, kit, wallet, tariffs).ok()?,
        };
        Some(Visit { paid: outcome.paid + outcome.repair, delay: outcome.delay })
    }

    /// What the player would pay now, in FCFA, or `None` when the counter would refuse.
    pub(crate) fn price_now(
        self,
        mut broken: Broken,
        mut kit: Kit,
        mut wallet: Wallet,
        tariffs: &Tariffs,
    ) -> Option<i64> {
        self.fill(&mut broken, &mut kit, &mut wallet, tariffs).map(|visit| visit.paid)
    }
}

/// Serves the driver at the counter.
pub struct CounterPlugin;

impl Plugin for CounterPlugin {
    fn build(&self, app: &mut App) {
        app.add_message::<AtTheCounter>()
            .add_message::<Order>()
            .add_systems(FixedUpdate, stop_there.after(purse::end_the_day))
            // Not at the rate of the rules: they rest while the counter shows.
            .add_systems(Update, serve);
    }
}

fn stop_there(
    time: Res<Time>,
    walker: Option<Single<(&Transform, &LinearVelocity), With<OnFoot>>>,
    mut stop: Local<Stop>,
    mut there: MessageWriter<AtTheCounter>,
) {
    if stop.is_served(walker.map(|walker| *walker), WORKSHOP, time.delta_secs()) {
        there.write(AtTheCounter);
    }
}

/// A client on board waits, as at the kiosk.
pub(crate) fn serve(
    mut orders: MessageReader<Order>,
    prices: Res<Prices>,
    bike: Single<(&mut Damage, &mut Fitted), With<Bike>>,
    mut purse: ResMut<Purse>,
    mut clients: Query<&mut Client>,
    mut handed: MessageWriter<Paid>,
) {
    let (mut damage, mut fitted) = bike.into_inner();
    for order in orders.read() {
        let (mut broken, mut kit, mut visit) = (damage.0, fitted.0, None);
        purse.update(|wallet| visit = order.fill(&mut broken, &mut kit, wallet, &prices.0));
        let Some(Visit { paid, delay }) = visit else { continue };
        damage.set_if_neq(Damage(broken));
        fitted.set_if_neq(Fitted(kit));
        handed.write(Paid);
        clients.iter_mut().for_each(|mut client| client.comfort_mut().wait(delay));
        info!("the counter took {paid} FCFA for {:?}", order.goods);
    }
}

#[cfg(test)]
mod tests {
    use benskin_sim::parts::Part;

    use super::*;

    #[test]
    fn the_price_shown_is_the_price_paid() {
        let tariffs = Tariffs::shipped().unwrap();
        let broken = Broken::default().with(Part::Wheel).with(Part::Mirror);
        let rich = Wallet { cash: 90_000, mobile: 90_000 };
        for goods in Goods::ALL.into_iter().filter(|goods| goods.is_for_sale()) {
            for pays in [Pays::Cash, Pays::Phone] {
                let order = Order { goods, pays };
                let shown = order.price_now(broken, Kit::default(), rich, &tariffs);
                let mut wallet = rich;
                order.fill(&mut broken.clone(), &mut Kit::default(), &mut wallet, &tariffs);
                assert!(shown.is_some_and(|price| price > 0), "{goods:?}");
                assert_eq!(shown, Some(rich.total() - wallet.total()), "{goods:?}");
            }
        }
    }

    #[test]
    fn a_padlock_is_not_for_sale_while_nobody_steals_a_bike() {
        let tariffs = Tariffs::shipped().unwrap();
        let mut wallet = Wallet { cash: 90_000, mobile: 0 };
        let order = Order { goods: Goods::Object(Item::Padlock), pays: Pays::Cash };
        let (mut broken, mut kit) = (Broken::default(), Kit::default());
        assert_eq!(order.fill(&mut broken, &mut kit, &mut wallet, &tariffs), None);
        assert_eq!((kit, wallet.cash), (Kit::default(), 90_000));
    }
}
