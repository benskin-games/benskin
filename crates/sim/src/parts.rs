//! Parts of the bike that break. Each one changes the ride until the driver repairs it. What
//! breaks them is in [`crash`](crate::crash).
//!
//! A bike with every part broken still rides: bad luck costs money and time, never the day.

use crate::{
    Outcome,
    riding::TOP_SPEED,
    tariffs::{RepairTariffs, Tariffs},
    wallet::{Pays, Wallet},
};

/// Share of the top speed with a mudguard that rubs on the wheel.
const RUBBING: f32 = 0.85;
/// How far a bent wheel turns the handlebar at top speed, between 0 and 1.
const PULL: f32 = 0.12;
/// Share of a client's patience on a torn seat.
const TORN: f32 = 0.7;
/// How much more often the police stop a driver without a mirror.
const NOTICED: f32 = 1.5;
/// Share of its pull that a tired engine still has.
const WEAK: f32 = 0.55;
/// A worn chain jumps over the teeth this often, and pulls nothing for so long, in seconds.
const SLIPS: (f32, f32) = (2.5, 0.5);
/// Share of the braking that is left without good brakes.
const POOR_BRAKES: f32 = 0.55;
/// How much more often the driver hits a hole when the bike stops late.
const STOPS_LATE: f32 = 1.3;
/// How much harder a client feels each jolt over dead springs.
const HARD_SPRINGS: f32 = 1.3;
/// How much more often the police stop a bike without a tail lamp in the dark.
const UNSEEN: f32 = 1.5;
/// Share of the average speed of a day with a weak engine or a chain that slips.
const LATE: f32 = 0.95;
/// How far the driver sees the road at night, in metres.
const HEADLAMP: f32 = 45.0;
/// The same with a broken headlamp: later, but always in time to brake.
const NO_HEADLAMP: f32 = 22.0;

/// A part that can break.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Part {
    /// The driver sees the road later at night.
    Headlamp,
    /// A bent wheel pulls the bike to the right.
    Wheel,
    /// A bent mudguard rubs on the wheel, so the bike is slower.
    Mudguard,
    /// Clients lose patience sooner on a torn seat.
    Seat,
    /// The police stop a driver without a mirror more often.
    Mirror,
    /// A tired engine smokes, and gains speed slowly.
    Engine,
    /// A worn chain slips: the bike does not pull for a moment.
    Chain,
    /// The bike needs more room to stop.
    Brakes,
    /// Clients feel every hole more over dead springs.
    Shocks,
    /// The police stop a bike without a tail lamp more often, but only in the dark.
    TailLamp,
}

impl Part {
    /// Every part that can break.
    pub const ALL: [Self; 10] = [
        Self::Headlamp,
        Self::Wheel,
        Self::Mudguard,
        Self::Seat,
        Self::Mirror,
        Self::Engine,
        Self::Chain,
        Self::Brakes,
        Self::Shocks,
        Self::TailLamp,
    ];

    /// Price of the repair, in FCFA.
    #[must_use]
    pub fn price(self, tariffs: &RepairTariffs) -> i64 {
        match self {
            Self::Headlamp => tariffs.headlamp,
            Self::Wheel => tariffs.wheel,
            Self::Mudguard => tariffs.mudguard,
            Self::Seat => tariffs.seat,
            Self::Mirror => tariffs.mirror,
            Self::Engine => tariffs.engine,
            Self::Chain => tariffs.chain,
            Self::Brakes => tariffs.brakes,
            Self::Shocks => tariffs.shocks,
            Self::TailLamp => tariffs.tail_lamp,
        }
    }

    /// Whether the driver mends it himself at the roadside, with his own tools and for free. The
    /// others need the repair shop.
    #[must_use]
    pub fn is_small(self) -> bool {
        matches!(self, Self::Mudguard | Self::Seat | Self::Mirror | Self::Chain | Self::TailLamp)
    }
}

/// The parts of one bike that are broken.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Broken([bool; Part::ALL.len()]);

impl Broken {
    /// Every part is broken.
    pub const ALL: Self = Self([true; Part::ALL.len()]);

    /// Whether this part is broken.
    #[must_use]
    pub fn has(self, part: Part) -> bool {
        self.0[part as usize]
    }

    /// The same bike with this part broken too.
    #[must_use]
    pub fn with(mut self, part: Part) -> Self {
        self.0[part as usize] = true;
        self
    }

    /// The same bike with this part whole again.
    #[must_use]
    pub fn without(mut self, part: Part) -> Self {
        self.0[part as usize] = false;
        self
    }

    /// The next broken part that the driver can mend himself.
    #[must_use]
    pub fn by_hand(self) -> Option<Part> {
        self.parts().find(|part| part.is_small())
    }

    /// The same bike with all of these parts broken too.
    #[must_use]
    pub fn and(self, more: Self) -> Self {
        more.parts().fold(self, Self::with)
    }

    /// The broken parts.
    pub fn parts(self) -> impl Iterator<Item = Part> {
        Part::ALL.into_iter().filter(move |&part| self.has(part))
    }

    /// Whether the bike is whole.
    #[must_use]
    pub fn is_empty(self) -> bool {
        self == Self::default()
    }

    /// Share of the top speed that the bike still reaches.
    #[must_use]
    pub fn top_speed(self) -> f32 {
        if self.has(Part::Mudguard) { RUBBING } else { 1.0 }
    }

    /// How far the bike turns the handlebar by itself at this speed, between -1 and 1. Left is
    /// positive, so it pulls to the right.
    #[must_use]
    pub fn pull(self, speed: f32) -> f32 {
        if self.has(Part::Wheel) { -PULL * (speed / TOP_SPEED).clamp(-1.0, 1.0) } else { 0.0 }
    }

    /// Share of a client's patience that is left.
    #[must_use]
    pub fn patience(self) -> f32 {
        if self.has(Part::Seat) { TORN } else { 1.0 }
    }

    /// Chance that the police stop this driver, from the chance for a whole bike.
    #[must_use]
    pub fn checkpoint_chance(self, whole: f32, is_dark: bool) -> f32 {
        let mirror = if self.has(Part::Mirror) { NOTICED } else { 1.0 };
        let tail = if is_dark && self.has(Part::TailLamp) { UNSEEN } else { 1.0 };
        (whole * mirror * tail).min(1.0)
    }

    /// Share of its usual pull with which the bike gains speed.
    #[must_use]
    pub fn pickup(self) -> f32 {
        if self.has(Part::Engine) { WEAK } else { 1.0 }
    }

    /// Whether the chain turns the wheel at this moment, in seconds since any start.
    #[must_use]
    pub fn chain_holds(self, moment: f32) -> bool {
        let (every, long) = SLIPS;
        !self.has(Part::Chain) || moment.rem_euclid(every) >= long
    }

    /// Share of the usual braking.
    #[must_use]
    pub fn braking(self) -> f32 {
        if self.has(Part::Brakes) { POOR_BRAKES } else { 1.0 }
    }

    /// What a client feels of this jolt.
    #[must_use]
    pub fn felt(self, jolt: f32) -> f32 {
        if self.has(Part::Shocks) { jolt * HARD_SPRINGS } else { jolt }
    }

    /// Share of the average speed of a whole bike, over a day.
    #[must_use]
    pub fn pace(self) -> f32 {
        let late = |part| if self.has(part) { LATE } else { 1.0 };
        self.top_speed() * late(Part::Engine) * late(Part::Chain)
    }

    /// How far the driver sees the road at night, in metres.
    #[must_use]
    pub fn sees_at_night(self) -> f32 {
        if self.has(Part::Headlamp) { NO_HEADLAMP } else { HEADLAMP }
    }

    /// How much more often the driver hits a hole in the road, from 1 for a whole bike. Without a
    /// headlamp, the driver has less road to see it on, but only when it is dark. With poor brakes,
    /// the driver stops too late for some.
    #[must_use]
    pub fn holes_hit(self, is_dark: bool) -> f32 {
        let late = if self.has(Part::Brakes) { STOPS_LATE } else { 1.0 };
        if is_dark { late * HEADLAMP / self.sees_at_night() } else { late }
    }

    /// Price of the repair of every broken part, in FCFA.
    #[must_use]
    pub fn price(self, tariffs: &RepairTariffs) -> i64 {
        self.parts().map(|part| part.price(tariffs)).sum()
    }

    /// Repairs every part that the driver can pay for this way, in one visit. Nothing happens, and
    /// it costs nothing, when no part is broken or he can pay for none.
    ///
    /// The outcome reports what was paid. The caller must not take it from the wallet again.
    pub fn repair(
        &mut self,
        pays: Pays,
        wallet: &mut Wallet,
        tariffs: &Tariffs,
    ) -> Option<Outcome> {
        let mut paid = 0;
        for part in self.parts() {
            let price = part.price(&tariffs.repairs);
            if wallet.spend(price, pays) {
                paid += price;
                self.0[part as usize] = false;
            }
        }
        let visit = Outcome { repair: paid, delay: tariffs.time.repair, ..Outcome::default() };
        (paid > 0).then_some(visit)
    }

    /// Repairs everything overnight, even if it leaves a debt. Returns the price, in FCFA.
    pub fn repair_overnight(&mut self, wallet: &mut Wallet, tariffs: &Tariffs) -> i64 {
        let price = self.price(&tariffs.repairs);
        wallet.pay(price);
        *self = Self::default();
        price
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        comfort::{Comfort, Mood},
        hazard::pothole_kick,
        riding::{ACCELERATION, turn_rate},
        weather::Weather,
    };

    /// A driver who holds 30% of the throttle.
    const CAREFUL: f32 = 0.3 * TOP_SPEED;

    fn tariffs() -> Tariffs {
        Tariffs::shipped().unwrap()
    }

    fn only(part: Part) -> Broken {
        Broken::default().with(part)
    }

    #[test]
    fn the_driver_mends_the_small_parts_and_leaves_the_others_to_the_shop() {
        let mut broken = Broken::ALL;
        while let Some(part) = broken.by_hand() {
            broken = broken.without(part);
        }
        let left = [Part::Headlamp, Part::Wheel, Part::Engine, Part::Brakes, Part::Shocks];
        assert_eq!(broken.parts().collect::<Vec<_>>(), left);
    }

    #[test]
    fn each_broken_part_changes_only_its_own_effect() {
        let effects = |bike: Broken| {
            [
                bike.sees_at_night(),
                bike.pull(TOP_SPEED),
                bike.top_speed(),
                bike.patience(),
                bike.checkpoint_chance(0.2, false),
                bike.pickup(),
                f32::from(u8::from(bike.chain_holds(0.1))),
                bike.braking(),
                bike.felt(1.0),
                bike.checkpoint_chance(0.2, true) - bike.checkpoint_chance(0.2, false),
            ]
        };
        let whole = effects(Broken::default());
        for (at, part) in Part::ALL.into_iter().enumerate() {
            for (effect, (now, before)) in effects(only(part)).iter().zip(whole).enumerate() {
                assert_eq!(*now != before, effect == at, "{part:?} and effect {effect}");
            }
        }
    }

    #[test]
    fn two_broken_parts_work_at_the_same_time() {
        let bike = only(Part::Seat).with(Part::Mudguard);
        assert_eq!(bike.patience(), only(Part::Seat).patience());
        assert_eq!(bike.top_speed(), only(Part::Mudguard).top_speed());
        assert_eq!(bike.parts().collect::<Vec<_>>(), [Part::Mudguard, Part::Seat]);
    }

    /// Steering a little to the left holds a bent bike straight, at any speed.
    #[test]
    fn a_bike_with_every_part_broken_still_goes_where_the_driver_wants() {
        for speed in [2.0, CAREFUL, TOP_SPEED] {
            let pull = Broken::ALL.pull(speed);
            assert!(pull.abs() < 0.2, "{pull}");
            assert_eq!(turn_rate(speed, pull - pull), 0.0);
            assert!(turn_rate(speed, 1.0 + pull) > 0.0 && turn_rate(speed, -1.0 + pull) < 0.0);
        }
        assert!(Broken::ALL.top_speed() > 0.5);
    }

    #[test]
    fn a_bent_wheel_does_not_turn_a_bike_that_stands_still() {
        assert_eq!(only(Part::Wheel).pull(0.0), 0.0);
    }

    #[test]
    fn a_broken_headlamp_hides_holes_only_in_the_dark() {
        let bike = only(Part::Headlamp);
        assert_eq!((bike.holes_hit(false), Broken::default().holes_hit(true)), (1.0, 1.0));
        assert!(bike.holes_hit(true) > 1.5);
    }

    /// Night hides some clues, but never the road.
    #[test]
    fn without_a_headlamp_the_driver_still_sees_the_road_in_time_to_stop() {
        let to_stop = TOP_SPEED * TOP_SPEED / (2.0 * ACCELERATION);
        assert!(only(Part::Headlamp).sees_at_night() > 2.0 * to_stop);
    }

    #[test]
    fn without_good_brakes_the_driver_still_stops_within_sight() {
        let to_stop = TOP_SPEED * TOP_SPEED / (2.0 * ACCELERATION * Broken::ALL.braking());
        assert!(Broken::ALL.sees_at_night() > to_stop);
    }

    #[test]
    fn a_worn_chain_pulls_most_of_the_time() {
        let holds = |bike: Broken| {
            (0..1_000u16).filter(|&it| bike.chain_holds(f32::from(it) / 100.0)).count()
        };
        assert_eq!(holds(Broken::default()), 1_000);
        assert!((700..900).contains(&holds(only(Part::Chain))));
    }

    #[test]
    fn a_torn_seat_never_loses_the_client_of_a_careful_driver() {
        for weather in [Weather::Dry, Weather::StrongSun, Weather::Rain] {
            let share = weather.patience(false) * Broken::ALL.patience();
            let mut client = Comfort::with_patience(share);
            (0..200).for_each(|_| client.jolt(Broken::ALL.felt(pothole_kick(CAREFUL))));
            assert_eq!(client.mood(), Mood::Calm, "{weather:?}");
        }
    }

    #[test]
    fn a_visit_repairs_everything_that_the_wallet_can_pay() {
        let tariffs = tariffs();
        let all: i64 = Part::ALL.iter().map(|part| part.price(&tariffs.repairs)).sum();
        let (mut bike, mut wallet) = (Broken::ALL, Wallet { cash: all, mobile: 10 });
        let visit = bike.repair(Pays::Both, &mut wallet, &tariffs);
        let expected = Outcome { repair: all, delay: tariffs.time.repair, ..Outcome::default() };
        assert_eq!(visit, Some(expected));
        assert!(bike.is_empty());
        assert_eq!(wallet, Wallet { cash: 0, mobile: 10 });
    }

    #[test]
    fn a_poor_driver_repairs_what_they_can_and_never_goes_into_debt() {
        let tariffs = tariffs();
        let price = Part::Mirror.price(&tariffs.repairs);
        let (mut bike, mut wallet) = (Broken::ALL, Wallet { cash: price, mobile: 0 });
        assert!(bike.repair(Pays::Both, &mut wallet, &tariffs).is_some());
        assert_eq!(wallet.total(), 0);
        assert!(!bike.has(Part::Mirror) && bike.parts().count() == Part::ALL.len() - 1);
        let before = bike;
        assert_eq!(bike.repair(Pays::Both, &mut wallet, &tariffs), None);
        assert_eq!((bike, wallet.total()), (before, 0));
    }

    #[test]
    fn a_whole_bike_costs_nothing_to_repair() {
        let (mut bike, mut wallet) = (Broken::default(), Wallet { cash: 9_000, mobile: 0 });
        assert_eq!(bike.repair(Pays::Both, &mut wallet, &tariffs()), None);
        assert_eq!(bike.repair_overnight(&mut wallet, &tariffs()), 0);
        assert_eq!(wallet.total(), 9_000);
    }

    #[test]
    fn the_night_repairs_everything_even_on_credit() {
        let (mut bike, mut wallet) = (Broken::ALL, Wallet::default());
        let price = bike.repair_overnight(&mut wallet, &tariffs());
        assert!(price > 0 && bike.is_empty());
        assert_eq!(wallet.total(), -price);
    }
}
