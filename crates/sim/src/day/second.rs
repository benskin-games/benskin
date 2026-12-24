//! The second client of a simulated ride, who waves while the first one is on board.

use fastrand::Rng;

use super::CLUE_READING_CHANCE;
use crate::{
    comfort::Comfort,
    hurry::{Deadline, Hurry, careful_ride},
    pair::{Offer, Order, Ways},
    passenger::RIDE_LENGTH,
};

/// How often someone waves during a ride.
const WAVES: f32 = 0.35;
/// The shortest and the longest way of the second client, in metres.
const WAY: (f32, f32) = (90.0, 160.0);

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
}

impl Pair {
    /// How much longer the driver is busy, in seconds.
    pub(super) fn delay(&self) -> u32 {
        self.offer.takes(self.order, self.board).max(0.0) as u32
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
fn someone_waves(rng: &mut Rng) -> Offer {
    let ridden = RIDE_LENGTH * between((0.1, 0.7), rng.f32());
    let (first, second) = (RIDE_LENGTH - ridden, between(WAY, rng.f32()));
    let apart = ((first - second).abs(), first + second);
    let ways = Ways { first, second, between: between(apart, rng.f32()) };
    let mut deadline = Deadline::new(Hurry::ALL[rng.usize(..Hurry::ALL.len())], RIDE_LENGTH);
    deadline.pass(careful_ride(ridden), &mut Comfort::default());
    Offer { ways, first: deadline, second: Hurry::ALL[rng.usize(..Hurry::ALL.len())] }
}

impl SecondClient {
    /// The second client of the next ride, when someone waves and the driver takes them along.
    pub(super) fn next(self, rng: &mut Rng, board: u32) -> Option<Pair> {
        if rng.f32() >= WAVES {
            return None;
        }
        let offer = someone_waves(rng);
        let reads = rng.f32() < CLUE_READING_CHANCE;
        let order = match self {
            Self::Never => None,
            Self::WhenItFits if reads => offer.worth_it(board),
            Self::Always | Self::WhenItFits => Some(offer.shorter(board)),
        };
        order.map(|order| Pair { offer, order, board })
    }
}
