//! Where the animals of a puddle wait.

use fastrand::Rng;

use super::Guest;
use crate::{
    chase::{
        Place,
        plane::{length, minus, side, times},
    },
    crossing::taken,
    map::{Area, HALF_WIDTH, Life, Map, Street},
};

/// From the edge of the road to the middle of an animal that waits, without half its length.
const BESIDE_THE_ROAD: f32 = 0.9;
/// Free ground around an animal, beyond its own length.
const ROOM: f32 = 0.3;
/// No animal waits this close to where the player starts.
const CLEAR: f32 = 25.0;
/// How far along the road from its puddle an animal may wait, the nearest first.
const ALONG: [f32; 7] = [0.0, 1.5, -1.5, 3.0, -3.0, 4.5, -4.5];
/// How many of ten puddles each animal has. The others have nobody.
const SHARES: [(Guest, u8); 4] =
    [(Guest::Pig, 3), (Guest::Goat, 2), (Guest::Dog, 2), (Guest::Zebu, 1)];

/// The place beside the road from which an animal goes to its puddle.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Bank {
    /// Which animal.
    pub guest: Guest,
    /// The middle of the puddle.
    pub water: Place,
    /// Where the animal waits.
    pub at: Place,
    /// From the puddle straight to the side of the road where the animal waits. The length is 1.
    pub out: Place,
}

/// The ground of a map where an animal can wait.
#[derive(Debug, Clone)]
pub struct Grounds {
    streets: Vec<Street>,
    taken: Vec<Area>,
}

impl Grounds {
    /// The ground of this map, without what stands there and these `others`.
    #[must_use]
    pub fn of(map: &Map, others: impl IntoIterator<Item = Area>) -> Self {
        let mut taken = taken(map);
        taken.extend(others);
        let busy = |street: &&Street| street.life != Life::OpenRoad;
        Self { streets: map.streets.iter().filter(busy).copied().collect(), taken }
    }

    /// Who comes to the puddle with this middle, and from where. The same seed always gives the
    /// same answer. Some puddles have nobody.
    #[must_use]
    pub fn bank(&self, water: Place, seed: u64) -> Option<Bank> {
        let place = (u64::from(water.0.to_bits()) << 32) | u64::from(water.1.to_bits());
        let mut left = Rng::with_seed(seed ^ place).u8(0..10);
        let guest = SHARES.into_iter().find_map(|(guest, share)| {
            let is_it = left < share;
            left = left.saturating_sub(share);
            is_it.then_some(guest)
        })?;
        self.bank_of(guest, water)
    }

    /// Where this animal waits near this puddle: on the nearer side of the road if it can.
    #[must_use]
    pub fn bank_of(&self, guest: Guest, water: Place) -> Option<Bank> {
        let (street, on_it) = self
            .streets
            .iter()
            .map(|street| (street, street.locate(water.0, water.1)))
            .find(|(_, on_it)| on_it.beyond == 0.0 && on_it.across.abs() < HALF_WIDTH)?;
        let half = guest.size()[0] / 2.0;
        let near = side(on_it.across);
        [near, -near].into_iter().find_map(|side| {
            ALONG.into_iter().find_map(|along| {
                let across = side * (HALF_WIDTH + BESIDE_THE_ROAD + half);
                let (at, out) = if street.is_across() {
                    ((on_it.along + along, street.from.1 + across), (0.0, side))
                } else {
                    ((street.from.0 + across, on_it.along + along), (side, 0.0))
                };
                let ground = Area::around(at, (half + ROOM, half + ROOM));
                let is_free =
                    length(at) > CLEAR && !self.taken.iter().any(|area| area.overlaps(&ground));
                is_free.then_some(Bank { guest, water, at, out })
            })
        })
    }
}

impl Bank {
    /// Where the animal stands while it drinks, `shore` metres from the middle of the puddle to its
    /// edge: the muzzle is in the water and the hooves are not.
    pub(super) fn drinking_place(&self, shore: f32) -> Place {
        /// From the edge of the water to the muzzle.
        const INTO_THE_WATER: f32 = 0.3;
        let from_the_middle = (shore - INTO_THE_WATER).max(0.0) + self.guest.muzzle();
        let way = times(self.out, from_the_middle);
        (self.water.0 + way.0, self.water.1 + way.1)
    }

    /// Where an animal that waits looks: to the water.
    pub(super) fn towards(&self) -> Place {
        minus(self.water, self.at)
    }
}
