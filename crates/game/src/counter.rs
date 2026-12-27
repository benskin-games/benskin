//! The counter of the repair shop: the driver stands there on foot, repairs the bike or buys something for
//! it, and pays in cash or by phone. The rules are in `benskin_sim::shop` and
//! `benskin_sim::parts`, and `counter_page.rs` shows the counter.

use avian3d::prelude::*;
use benskin_sim::{
    Outcome,
    parts::Broken,
    shop::{self, Item, Kit},
    tariffs::Tariffs,
    theft::loan::Loan,
    wallet::{Pays, Wallet},
};
use bevy::prelude::*;

use crate::{
    bike::{Bike, Fitted},
    busy::Paid,
    client::Client,
    ground::Town,
    on_foot::OnFoot,
    parts::Damage,
    purse::{self, Purse, Stop},
    runaway::Prices,
    theft::Lent,
};

/// The driver stands at the counter.
#[derive(Message, Debug, Clone, Copy, PartialEq, Eq)]
pub struct AtTheCounter;

/// What the player can choose at the counter.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Goods {
    /// The repair of the broken parts.
    Repair,
    /// The driver's own bike, which a thief sold to the scrapyard.
    OwnBike,
    /// Something for the bike.
    Object(Item),
}

impl Goods {
    /// Everything, in the order of the screen.
    pub const ALL: [Self; 10] = [
        Self::Repair,
        Self::OwnBike,
        Self::Object(Item::Umbrella),
        Self::Object(Item::Padlock),
        Self::Object(Item::Finish),
        Self::Object(Item::TrailBike),
        Self::Object(Item::Scooter),
        Self::Object(Item::Giant),
        Self::Object(Item::Keke),
        Self::Object(Item::Cargo),
    ];

    /// Whether it always shows, as a card. The others are a line, only while there is something to
    /// do.
    #[must_use]
    pub fn is_a_card(self) -> bool {
        matches!(self, Self::Object(_))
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

/// The player paid, and has it.
#[derive(Message, Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Served {
    /// What they got.
    pub(crate) goods: Goods,
    /// What it took from their money, in FCFA.
    pub(crate) paid: i64,
}

/// What the counter can change of the bike, and who sits on it.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(crate) struct OnTheBike {
    pub(crate) broken: Broken,
    pub(crate) kit: Kit,
    pub(crate) loan: Loan,
    /// How many clients wait on the bike. The counter never changes that.
    pub(crate) clients: usize,
}

impl OnTheBike {
    /// Whether everybody on board has a seat.
    fn seats_everybody(&self) -> bool {
        self.clients <= self.kit.rides().seats()
    }
}

/// What a visit costs, when the driver can pay for it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Visit {
    paid: i64,
    delay: u32,
}

impl Order {
    /// Takes the price and does the work. Nothing changes when the counter refuses, and it refuses a
    /// bike that has no seat for everybody on board.
    fn fill(
        self,
        on_the_bike: &mut OnTheBike,
        wallet: &mut Wallet,
        tariffs: &Tariffs,
    ) -> Option<Visit> {
        let (mut after, mut left) = (*on_the_bike, *wallet);
        let visit = self.work(&mut after, &mut left, tariffs)?;
        if !after.seats_everybody() {
            return None;
        }
        (*on_the_bike, *wallet) = (after, left);
        Some(visit)
    }

    /// The same, whoever sits on the bike.
    fn work(
        self,
        on_the_bike: &mut OnTheBike,
        wallet: &mut Wallet,
        tariffs: &Tariffs,
    ) -> Option<Visit> {
        let OnTheBike { broken, kit, loan, .. } = on_the_bike;
        let outcome = match self.goods {
            Goods::Repair => broken.repair(self.pays, wallet, tariffs)?,
            Goods::OwnBike => {
                let outcome = loan.buy_back(self.pays, kit, wallet, tariffs)?;
                // The broken parts were those of the old bike.
                *broken = Broken::default();
                outcome
            }
            // He has it already: he leaves on it or on his taxi, and keeps his money.
            Goods::Object(item) if item.bike().is_some() && kit.has(item) => {
                *kit = kit.swapped(item)?;
                Outcome { delay: tariffs.time.shop_visit, ..Outcome::default() }
            }
            // It waits at the scrapyard, and he never pays for a second one.
            Goods::Object(item) if item.bike().is_some() && loan.keeps(item) => return None,
            Goods::Object(item) => shop::buy(item, self.pays, kit, wallet, tariffs).ok()?,
        };
        Some(Visit { paid: outcome.paid + outcome.repair, delay: outcome.delay })
    }

    /// What the player would pay now, in FCFA, or `None` when the counter would refuse.
    pub(crate) fn price_now(
        self,
        mut on_the_bike: OnTheBike,
        mut wallet: Wallet,
        tariffs: &Tariffs,
    ) -> Option<i64> {
        self.fill(&mut on_the_bike, &mut wallet, tariffs).map(|visit| visit.paid)
    }

    /// Whether the counter refuses only because the other bike has no seat for everybody on board.
    pub(crate) fn lacks_seats(
        self,
        on_the_bike: OnTheBike,
        wallet: Wallet,
        tariffs: &Tariffs,
    ) -> bool {
        let empty = OnTheBike { clients: 0, ..on_the_bike };
        self.price_now(on_the_bike, wallet, tariffs).is_none()
            && self.price_now(empty, wallet, tariffs).is_some()
    }
}

/// Serves the driver at the counter.
pub struct CounterPlugin;

impl Plugin for CounterPlugin {
    fn build(&self, app: &mut App) {
        app.add_message::<AtTheCounter>()
            .add_message::<Order>()
            .add_message::<Served>()
            .add_systems(FixedUpdate, stop_there.after(purse::end_the_day))
            // Not at the rate of the rules: they rest while the counter shows.
            .add_systems(Update, serve);
    }
}

fn stop_there(
    (time, town): (Res<Time>, Res<Town>),
    walker: Option<Single<(&Transform, &LinearVelocity), With<OnFoot>>>,
    mut stop: Local<Stop>,
    mut there: MessageWriter<AtTheCounter>,
) {
    let walker = walker.map(|walker| *walker);
    // No two counters are so near that one stop could be at both.
    let nearest = walker.and_then(|(place, _)| {
        town.0.nearest_repair_shop(place.translation.x, place.translation.z)
    });
    // Without a walker or a shop, the last stop is over.
    let (walker, counter) = nearest.map_or((None, Vec2::ZERO), |at| (walker, at.into()));
    if stop.is_served(walker, counter, time.delta_secs()) {
        there.write(AtTheCounter);
    }
}

type Things = (&'static mut Damage, &'static mut Fitted, &'static mut Lent);

/// A client on board waits, as at the kiosk.
pub(crate) fn serve(
    mut orders: MessageReader<Order>,
    prices: Res<Prices>,
    bike: Single<Things, With<Bike>>,
    mut purse: ResMut<Purse>,
    mut clients: Query<&mut Client>,
    (mut handed, mut served): (MessageWriter<Paid>, MessageWriter<Served>),
) {
    let (mut damage, mut fitted, mut lent) = bike.into_inner();
    let on_board = clients.iter().count();
    for order in orders.read() {
        let (broken, kit, loan) = (damage.0, fitted.0, lent.0);
        let mut now = OnTheBike { broken, kit, loan, clients: on_board };
        let mut visit = None;
        purse.update(|wallet| visit = order.fill(&mut now, wallet, &prices.0));
        let Some(Visit { paid, delay }) = visit else { continue };
        damage.set_if_neq(Damage(now.broken));
        fitted.set_if_neq(Fitted(now.kit));
        lent.set_if_neq(Lent(now.loan));
        handed.write(Paid);
        served.write(Served { goods: order.goods, paid });
        clients.iter_mut().for_each(|mut client| client.comfort_mut().wait(delay));
        info!("the counter took {paid} FCFA for {:?}", order.goods);
    }
}

#[cfg(test)]
mod tests {
    use benskin_sim::{bike_kind::BikeKind, parts::Part};

    use super::*;

    #[test]
    fn the_keyboard_reaches_everything_that_has_a_card() {
        let cards = Goods::ALL.into_iter().filter(|goods| goods.is_a_card());
        assert!(cards.eq(Item::ALL.map(Goods::Object)));
    }

    #[test]
    fn the_price_shown_is_the_price_paid() {
        let tariffs = Tariffs::shipped().unwrap();
        let broken = Broken::default().with(Part::Wheel).with(Part::Mirror);
        let loan = Loan::OldBike { waits: Kit::default() };
        let bike = OnTheBike { broken, loan, ..OnTheBike::default() };
        let rich = Wallet { cash: 90_000, mobile: 90_000 };
        for goods in Goods::ALL {
            for pays in [Pays::Cash, Pays::Phone] {
                let order = Order { goods, pays };
                let shown = order.price_now(bike, rich, &tariffs);
                let mut wallet = rich;
                order.fill(&mut bike.clone(), &mut wallet, &tariffs);
                assert!(shown.is_some_and(|price| price > 0), "{goods:?}");
                assert_eq!(shown, Some(rich.total() - wallet.total()), "{goods:?}");
            }
        }
    }

    #[test]
    fn the_own_bike_comes_back_whole_and_only_once() {
        let tariffs = Tariffs::shipped().unwrap();
        let waits = Kit::default().with(Item::Padlock);
        let mut bike = OnTheBike {
            broken: Broken::default().with(Part::Wheel),
            loan: Loan::OldBike { waits },
            ..OnTheBike::default()
        };
        let mut wallet = Wallet { cash: 90_000, mobile: 0 };
        let order = Order { goods: Goods::OwnBike, pays: Pays::Cash };
        assert!(order.fill(&mut bike, &mut wallet, &tariffs).is_some());
        assert_eq!(bike, OnTheBike { kit: waits, ..OnTheBike::default() });
        assert_eq!(wallet.cash, 90_000 - tariffs.theft.buy_back);
        assert_eq!(order.fill(&mut bike, &mut wallet, &tariffs), None);
    }

    #[test]
    fn nobody_pays_twice_for_a_bike_that_waits_at_the_scrapyard() {
        for item in [Item::TrailBike, Item::Scooter, Item::Giant, Item::Keke, Item::Cargo] {
            waits_at_the_scrapyard(item);
        }
    }

    fn waits_at_the_scrapyard(item: Item) {
        let tariffs = Tariffs::shipped().unwrap();
        let rich = Wallet { cash: 900_000, mobile: 0 };
        let (mut bike, mut wallet) = (OnTheBike::default(), rich);
        bike.kit = Kit::default().with(item);
        bike.loan.lose_the_bike(&mut bike.kit, &mut wallet, &tariffs);
        let before = wallet.cash;
        let mut fill =
            |goods| Order { goods, pays: Pays::Cash }.fill(&mut bike, &mut wallet, &tariffs);
        let other = Goods::Object(item);
        assert_eq!(fill(other), None);
        assert!(fill(Goods::OwnBike).is_some());
        assert_eq!(fill(other).map(|visit| visit.paid), Some(0), "he swaps his two bikes again");
        assert_eq!(wallet.cash, before - tariffs.theft.buy_back);
    }

    #[test]
    fn a_driver_with_two_bikes_swaps_them_for_nothing_without_any_money() {
        let shop = Tariffs::shipped().unwrap().shop;
        swaps_for_nothing(Item::TrailBike, BikeKind::Trail, shop.trail_bike);
        swaps_for_nothing(Item::Scooter, BikeKind::Scooter, shop.scooter);
        swaps_for_nothing(Item::Giant, BikeKind::Giant, shop.giant);
        swaps_for_nothing(Item::Keke, BikeKind::Keke, shop.keke);
        swaps_for_nothing(Item::Cargo, BikeKind::Cargo, shop.cargo);
    }

    #[test]
    fn three_clients_may_move_from_the_giant_to_the_tricycle_but_not_four() {
        let tariffs = Tariffs::shipped().unwrap();
        let kit = Kit::default().with(Item::Keke).with(Item::Giant);
        let order = Order { goods: Goods::Object(Item::Keke), pays: Pays::Cash };
        for (clients, expected) in [(3, BikeKind::Keke), (4, BikeKind::Giant)] {
            let mut bike = OnTheBike { kit, clients, ..default() };
            order.fill(&mut bike, &mut Wallet { cash: 900_000, mobile: 0 }, &tariffs);
            assert_eq!(bike.kit.rides(), expected, "{clients} clients");
        }
    }

    #[test]
    fn nobody_swaps_the_giant_for_a_bike_without_a_seat_for_every_client() {
        let tariffs = Tariffs::shipped().unwrap();
        let rich = Wallet { cash: 900_000, mobile: 0 };
        let kit = Kit::default().with(Item::Scooter).with(Item::Giant);
        // Swaps to the taxi and the scooter, and buys the trail bike.
        for item in [Item::Giant, Item::Scooter, Item::TrailBike] {
            let order = Order { goods: Goods::Object(item), pays: Pays::Cash };
            for clients in 0..=BikeKind::Giant.seats() {
                let (before, mut wallet) = (OnTheBike { kit, clients, ..default() }, rich);
                let mut bike = before;
                let is_served = order.fill(&mut bike, &mut wallet, &tariffs).is_some();
                assert_eq!(is_served, clients <= 2, "{item:?} with {clients} clients");
                assert_eq!(order.lacks_seats(before, rich, &tariffs), clients > 2);
                assert!(is_served || (bike, wallet) == (before, rich), "nothing changes");
            }
        }
        let padlock = Order { goods: Goods::Object(Item::Padlock), pays: Pays::Cash };
        let mut full = OnTheBike { kit, clients: 6, ..default() };
        assert!(padlock.fill(&mut full, &mut rich.clone(), &tariffs).is_some());
    }

    fn swaps_for_nothing(item: Item, other: BikeKind, price: i64) {
        let tariffs = Tariffs::shipped().unwrap();
        let order = Order { goods: Goods::Object(item), pays: Pays::Cash };
        let (mut bike, mut wallet) = (OnTheBike::default(), Wallet { cash: price, mobile: 0 });
        assert_eq!(
            order.fill(&mut bike, &mut wallet, &tariffs).map(|visit| visit.paid),
            Some(price)
        );
        for kind in [BikeKind::Taxi, other] {
            assert_eq!(order.price_now(bike, wallet, &tariffs), Some(0));
            assert!(order.fill(&mut bike, &mut wallet, &tariffs).is_some());
            assert_eq!((bike.kit.rides(), wallet), (kind, Wallet::default()));
        }
    }
}
