//! Two clients on one bike: more money, a heavier bike, and a detour for one of them.
//!
//! Each client has a destination, a fare and a patience of their own. The driver chooses which
//! one gets off first, and whether the second one is worth the detour.

use crate::{
    comfort::{Comfort, Mood},
    hurry::{Deadline, Hurry, careful_ride},
};

/// How many clients the bike carries behind the driver.
pub const SEATS: usize = 2;
/// With a client on board, the driver stands next to someone for this long before they get on, in
/// seconds. So a short stop in the traffic takes nobody along.
pub const STANDS: f32 = 1.0;
/// Share of the braking that is lost with each client after the first.
const HEAVIER: f32 = 0.2;
/// How much harder a hole shakes everyone, for each client after the first.
const SHAKEN: f32 = 0.15;
/// Share of the patience that is left when two clients squeeze onto one seat.
const SQUEEZED: f32 = 0.6;

/// How many clients there are after the first.
pub(crate) fn more_than_one(clients: usize) -> f32 {
    clients.saturating_sub(1) as f32
}

/// Whether one more client finds a seat.
#[must_use]
pub fn has_a_free_seat(clients: usize) -> bool {
    clients < SEATS
}

/// Share of its braking that the bike keeps with this many clients.
#[must_use]
pub fn braking(clients: usize) -> f32 {
    (1.0 - HEAVIER * more_than_one(clients)).max(HEAVIER)
}

/// Share of a client's patience that is left on a bike with this many clients.
#[must_use]
pub fn patience(clients: usize) -> f32 {
    if clients > 1 { SQUEEZED } else { 1.0 }
}

/// What each client feels of a sudden speed change on a bike with this many clients, in metres per
/// second.
#[must_use]
pub fn felt(speed_change: f32, clients: usize) -> f32 {
    speed_change * (1.0 + SHAKEN * more_than_one(clients))
}

/// Who gets off first.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Order {
    /// The one who was there first.
    FirstOnBoard,
    /// The one who got on during the ride.
    SecondOnBoard,
}

/// The ways of a ride with two clients, along the streets, in metres.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Ways {
    /// From the bike to where the first client goes.
    pub first: f32,
    /// From the bike to where the second client goes.
    pub second: f32,
    /// Between both places.
    pub between: f32,
}

/// Someone waves while a client is already on board.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Offer {
    /// How far everyone goes.
    pub ways: Ways,
    /// The time that the client on board still gives the driver.
    pub first: Deadline,
    /// How much the time matters to the one who waves.
    pub second: Hurry,
}

impl Offer {
    /// When the first and the second client arrive, in seconds from now. A careful driver needs
    /// `board` seconds until the second one sits.
    #[must_use]
    pub fn arrivals(&self, order: Order, board: u32) -> (f32, f32) {
        let Ways { first, second, between } = self.ways;
        let next = careful_ride(between);
        let start = board as f32;
        match order {
            Order::FirstOnBoard => {
                let arrives = start + careful_ride(first);
                (arrives, arrives + next)
            }
            Order::SecondOnBoard => {
                let arrives = start + careful_ride(second);
                (arrives + next, arrives)
            }
        }
    }

    /// How much longer the driver is busy than with the first client alone, in seconds.
    #[must_use]
    pub fn takes(&self, order: Order, board: u32) -> f32 {
        let (first, second) = self.arrivals(order, board);
        first.max(second) - careful_ride(self.ways.first)
    }

    /// How much further the driver rides than with the first client alone, in metres.
    #[must_use]
    pub fn further(&self, order: Order) -> f32 {
        let Ways { first, second, between } = self.ways;
        match order {
            Order::FirstOnBoard => between,
            Order::SecondOnBoard => second + between - first,
        }
    }

    /// Lets both clients sit through the whole ride.
    pub fn ride(&self, order: Order, board: u32, first: &mut Comfort, second: &mut Comfort) {
        let (first_arrives, second_arrives) = self.arrivals(order, board);
        first.wait(board);
        let mut deadline = self.first;
        deadline.pass(first_arrives, first);
        // The time of the second one starts once they sit.
        let mut deadline = Deadline::new(self.second, self.ways.second);
        deadline.pass(second_arrives - board as f32, second);
    }

    /// The order that brings the driver through sooner.
    #[must_use]
    pub fn shorter(&self, board: u32) -> Order {
        let [first, second] =
            [Order::FirstOnBoard, Order::SecondOnBoard].map(|order| self.takes(order, board));
        if second < first { Order::SecondOnBoard } else { Order::FirstOnBoard }
    }

    /// The shortest order that keeps two calm clients calm, or `None` when each order makes one of
    /// them complain.
    #[must_use]
    pub fn worth_it(&self, board: u32) -> Option<Order> {
        let keeps_calm = |order: &Order| {
            let [mut first, mut second] = [(); 2].map(|()| Comfort::with_patience(patience(SEATS)));
            self.ride(*order, board, &mut first, &mut second);
            first.mood() == Mood::Calm && second.mood() == Mood::Calm
        };
        [Order::FirstOnBoard, Order::SecondOnBoard]
            .into_iter()
            .filter(keeps_calm)
            .min_by(|&one, &other| self.takes(one, board).total_cmp(&self.takes(other, board)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        checkpoint::{Fault, Officer, Response, resolve},
        comfort::is_felt,
        fare::Fare,
        passenger::RIDE_LENGTH,
        tariffs::Tariffs,
    };

    const BOARD: u32 = 10;
    const FARE: Fare = Fare { price: 300, tip: 100 };

    /// The client on board goes 80 m further, after a third of their ride.
    fn offer(first: Hurry, second: Hurry, to_the_second: f32, between: f32) -> Offer {
        let mut deadline = Deadline::new(first, RIDE_LENGTH);
        deadline.pass(careful_ride(RIDE_LENGTH - 80.0), &mut Comfort::default());
        let ways = Ways { first: 80.0, second: to_the_second, between };
        Offer { ways, first: deadline, second }
    }

    fn moods(offer: &Offer, order: Order) -> [Mood; 2] {
        let (mut first, mut second) = (Comfort::default(), Comfort::default());
        offer.ride(order, BOARD, &mut first, &mut second);
        [first.mood(), second.mood()]
    }

    #[test]
    fn the_bike_has_a_seat_for_the_second_client_and_none_for_a_third() {
        assert_eq!([0, 1, 2, 3].map(has_a_free_seat), [true, true, false, false]);
    }

    #[test]
    fn one_client_changes_nothing_and_the_second_one_does() {
        assert_eq!([0, 1].map(braking), [1.0, 1.0]);
        assert_eq!([0, 1].map(|clients| felt(2.0, clients)), [2.0, 2.0]);
        assert!(braking(2) < 1.0 && braking(2) > 0.5);
        assert!(felt(2.0, 2) > 2.0);
        assert!(!is_felt(felt(1.0, 2)), "a small bump stays bearable");
    }

    #[test]
    fn an_honest_officer_fines_two_clients_on_one_bike_but_bad_papers_come_first() {
        let tariffs = Tariffs::shipped().unwrap().checkpoint;
        let paid = |papers_valid, clients| {
            let fault = Fault::found(papers_valid, clients, false, crate::drink::Drunk::SOBER);
            resolve(Officer::Honest, Response::Stop, fault, false, &tariffs).paid
        };
        assert_eq!((paid(true, 1), paid(true, 2)), (0, tariffs.crowd_fine));
        assert_eq!(paid(false, 2), tariffs.fine);
    }

    #[test]
    fn an_honest_officer_fines_each_client_after_the_first() {
        let tariffs = Tariffs::shipped().unwrap().checkpoint;
        for clients in 1..=crate::bike_kind::MOST_SEATS {
            let fault = Fault::found(true, clients, false, crate::drink::Drunk::SOBER);
            let paid = resolve(Officer::Honest, Response::Stop, fault, false, &tariffs).paid;
            assert_eq!(paid, tariffs.crowd_fine * (clients as i64 - 1), "{clients} clients");
        }
    }

    #[test]
    fn who_gets_off_first_arrives_first() {
        let offer = offer(Hurry::Ordinary, Hurry::Ordinary, 120.0, 50.0);
        let (first, second) = offer.arrivals(Order::FirstOnBoard, BOARD);
        assert!(first < second);
        let (first, second) = offer.arrivals(Order::SecondOnBoard, BOARD);
        assert!(second < first);
    }

    #[test]
    fn someone_who_goes_further_the_same_way_is_worth_it() {
        let offer = offer(Hurry::Ordinary, Hurry::Ordinary, 130.0, 50.0);
        assert_eq!(offer.worth_it(BOARD), Some(Order::FirstOnBoard));
        assert_eq!(moods(&offer, Order::FirstOnBoard), [Mood::Calm; 2]);
    }

    #[test]
    fn the_order_of_the_stops_decides_who_complains() {
        let offer = offer(Hurry::Busy, Hurry::Busy, 100.0, 170.0);
        let [first, second] = moods(&offer, Order::FirstOnBoard);
        assert!(first == Mood::Calm && second != Mood::Calm, "{first:?}, {second:?}");
        let [first, second] = moods(&offer, Order::SecondOnBoard);
        assert!(first != Mood::Calm && second == Mood::Calm, "{first:?}, {second:?}");
        assert_eq!(offer.worth_it(BOARD), None);
    }

    #[test]
    fn a_client_in_a_hurry_gets_off_while_the_other_one_stays_and_pays() {
        let offer = offer(Hurry::Rushed, Hurry::Unhurried, 110.0, 180.0);
        let [first, second] = moods(&offer, Order::SecondOnBoard);
        assert_eq!([first, second], [Mood::WantsOff, Mood::Calm]);
        assert_eq!(first.payment(FARE) + second.payment(FARE), FARE.price + FARE.tip);
    }

    #[test]
    fn the_shorter_order_never_takes_longer() {
        for (second, between) in [(130.0, 50.0), (20.0, 60.0), (90.0, 170.0)] {
            let offer = offer(Hurry::Busy, Hurry::Busy, second, between);
            let shorter = offer.takes(offer.shorter(BOARD), BOARD);
            assert!(offer.further(offer.shorter(BOARD)) >= 0.0, "nobody rides less for more");
            for order in [Order::FirstOnBoard, Order::SecondOnBoard] {
                assert!(shorter <= offer.takes(order, BOARD), "{second} m, {between} m");
            }
        }
    }
}
