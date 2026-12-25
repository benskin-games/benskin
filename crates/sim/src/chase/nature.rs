//! Which animals run from people, which attack, and which are calm because someone looks after them.

use fastrand::Rng;

use super::{
    Beast, Home,
    homes::is_on_a_road,
    plane::{distance, plus, times, unit},
};
use crate::map::{BuildingKind, Lot, Map};

/// How an animal takes people.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Nature {
    /// Nobody looks after it, and it runs from people and from bikes that come too close. Most
    /// animals are like this.
    Shy,
    /// Nobody looks after it, and it attacks.
    Cross,
    /// Nobody looks after it, and it lets the player come near. Then it is a friend, and comes along.
    Friendly,
    /// Its owner is beside it. It is used to people, and leaves them in peace.
    Owned,
}

impl Nature {
    /// All of them.
    pub const ALL: [Self; 4] = [Self::Shy, Self::Cross, Self::Friendly, Self::Owned];

    /// How many of twelve households are like this.
    const fn share(self) -> usize {
        match self {
            Self::Shy => 6,
            Self::Cross => 3,
            Self::Friendly => 1,
            Self::Owned => 2,
        }
    }
}

/// From the side of a stall to the middle of the animal of its owner, without half its length.
const BESIDE_A_STALL: f32 = 0.45;
/// How far behind the middle of a stall its owner stands, and the animal beside her.
const BEHIND_THE_TABLE: f32 = 0.5;
/// Free ground around an animal that belongs to someone, beyond its own size.
const ROOM: f32 = 0.1;

/// The natures of the households, one after the other. Each kind of animal has its own pile of
/// twelve, so that a friend is rare and still somewhere.
pub(super) struct Natures {
    rng: Rng,
    piles: [Vec<Nature>; Beast::ALL.len()],
}

impl Natures {
    pub(super) fn new(seed: u64) -> Self {
        Self { rng: Rng::with_seed(seed), piles: Default::default() }
    }

    pub(super) fn next(&mut self, beast: Beast) -> Nature {
        let pile = &mut self.piles[beast as usize];
        if pile.is_empty() {
            let several = |nature: Nature| std::iter::repeat_n(nature, nature.share());
            pile.extend(Nature::ALL.into_iter().flat_map(several));
            self.rng.shuffle(pile);
        }
        pile.pop().unwrap_or(Nature::Shy)
    }
}

/// Brings each animal that belongs to someone to the nearest seller without one, beside her stall.
/// Without a free place, nobody looks after it.
pub(super) fn bring_to_their_owners(homes: &mut [Home], map: &Map, taken: &[Lot]) {
    let stalls = map.buildings().into_iter().filter(|it| it.kind == BuildingKind::Stall);
    let mut stalls: Vec<_> = stalls.collect();
    let mut lots: Vec<Lot> = homes.iter().map(Home::ground).collect();
    for number in 0..homes.len() {
        let Home { beast, at: from, nature, .. } = homes[number];
        if nature != Nature::Owned {
            continue;
        }
        let mut found: Vec<_> = (0..)
            .zip(&stalls)
            .flat_map(|(stall, building)| {
                let ahead = building.towards;
                let (width, ..) = building.kind.size();
                let out = width / 2.0 + BESIDE_A_STALL + beast.size()[2] / 2.0;
                [1.0, -1.0].map(|side| {
                    let aside = times((ahead.1, -ahead.0), side * out);
                    let back = times(ahead, -BEHIND_THE_TABLE);
                    let at = plus(building.area.middle(), plus(aside, back));
                    (stall, Home { beast, at, towards: ahead, nature })
                })
            })
            .collect();
        found.sort_by(|one, other| distance(one.1.at, from).total_cmp(&distance(other.1.at, from)));
        let place = found.into_iter().find(|(_, home)| {
            let ground = home.ground();
            ground.corners().into_iter().all(|(x, z)| map.has_ground(x, z))
                && !is_on_a_road(map, home.at)
                && !taken.iter().any(|it| it.overlaps(ground))
                && !(0..).zip(&lots).any(|(other, it)| other != number && it.overlaps(ground))
        });
        homes[number] = match place {
            Some((stall, home)) => {
                stalls.remove(stall);
                home
            }
            None => Home { nature: Nature::Shy, ..homes[number] },
        };
        lots[number] = homes[number].ground();
    }
}

impl Home {
    /// The ground under the animal at rest, with a little room.
    fn ground(&self) -> Lot {
        let [long, _, wide] = self.beast.size();
        let ahead = unit(self.towards).unwrap_or((0.0, 1.0));
        Lot::around(self.at, (long / 2.0 + ROOM, wide / 2.0 + ROOM), ahead)
    }
}
