//! The second client of a simulated ride, who waves while the first one is on board.

use fastrand::Rng;

use super::{CLUE_READING_CHANCE, ways::Wish};
use crate::{
    comfort::Comfort,
    destination::Way,
    fare::Fare,
    hurry::{Deadline, careful_ride},
    pair::{Offer, Order, Ways},
    tariffs::Durations,
};

/// To brake for the second place, and to set off again, in seconds.
const STOP: f32 = 15.0;
/// How often someone waves during a usual ride.
const WAVES: f32 = 0.35;

/// What a driver does when someone waves during a ride.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum SecondClient {
    /// Rides on.
    #[default]
    Never,
    /// Takes everyone along.
    Always,
    /// Looks at who is in a hurry and at where both go, and is wrong one time in five.
    WhenItFits,
}

/// A ride with two clients.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Pair {
    offer: Offer,
    order: Order,
    board: u32,
    /// What the second client pays.
    fare: Fare,
}

impl Pair {
    /// What the second client pays.
    pub(super) fn fare(&self) -> Fare {
        self.fare
    }

    /// How much longer the driver is busy, in seconds.
    pub(super) fn delay(&self) -> u32 {
        let ride = Way::usual_metres(self.offer.further(self.order)).seconds;
        self.board + (ride + STOP) as u32
    }

    /// Both clients sit through the ride.
    pub(super) fn ride(&self, first: &mut Comfort, second: &mut Comfort) {
        self.offer.ride(self.order, self.board, first, second);
    }
}

fn between((least, most): (f32, f32), roll: f32) -> f32 {
    least + (most - least) * roll
}

/// Someone who waves after a part of the ride, and who goes anywhere around.
fn someone_waves(rng: &mut Rng, first: &Wish, second: &Wish) -> Offer {
    let whole = first.way.metres;
    let ridden = whole * between((0.1, 0.7), rng.f32());
    let mut deadline = Deadline::new(first.hurry, whole);
    let (first, hurry) = (whole - ridden, second.hurry);
    let second = second.way.metres;
    let apart = ((first - second).abs(), first + second);
    let ways = Ways { first, second, between: between(apart, rng.f32()) };
    deadline.pass(careful_ride(ridden), &mut Comfort::default());
    Offer { ways, first: deadline, second: hurry }
}

impl SecondClient {
    /// The second client of the next ride, when someone waves and the driver takes them along.
    pub(super) fn next(
        self,
        rng: &mut Rng,
        (first, exposure): (&Wish, f32),
        pays: impl Fn(&Wish) -> Fare,
        time: &Durations,
    ) -> Option<Pair> {
        if rng.f32() >= WAVES * exposure {
            return None;
        }
        let second = Wish::rolled(rng);
        let offer = someone_waves(rng, first, &second);
        let fare = pays(&second);
        let pair = |order| Pair { offer, order, board: time.board, fare };
        let reads = rng.f32() < CLUE_READING_CHANCE;
        let order = match self {
            Self::Never => None,
            Self::WhenItFits if reads => offer.worth_it(time.board),
            Self::Always | Self::WhenItFits => Some(offer.shorter(time.board)),
        };
        order.map(pair)
    }
}
