//! How a town changes over the days of a game: some lanes get better, others get worse, and so do
//! the buildings beside them. It is left to chance, and the same seed gives the same town again.

use std::collections::BTreeMap;

use fastrand::Rng;

use super::{Building, Life, Map, Street};

mod steps;

/// A lane gets a new turn after this many nights.
const TURN: u32 = 10;
/// How much worse a road gets in one night, at least and at most.
const WEAR: (f32, f32) = (0.025, 0.045);
/// How much better a road is after the night when workers come, at least and at most.
const WORKS: (f32, f32) = (0.25, 0.4);
/// How much of the last two a road that is only used gets.
const HARDLY: f32 = 0.1;
/// The best and the worst road that this makes. The state looks after the main ones a little.
const BEST: f32 = 0.95;
const WORST: (f32, f32) = (0.05, 0.25);
/// The share of the buildings that change in one turn, with the turn of their lane and against it.
const CHANGES: (f32, f32) = (0.35, 0.05);
/// The same, for the better and for the worse, where the lane stays as it is.
const CHANGES_ANYWAY: f32 = 0.1;

/// After this many nights, a town stays as it is. A damaged saved game may claim billions of them, and
/// each one takes time.
const MOST_NIGHTS: u32 = 365;

/// How many nights a game has seen, and its luck.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Days {
    /// How many nights are over. After none, a town is as it was drawn.
    pub nights: u32,
    /// The seed of everything that changes.
    pub seed: u64,
}

/// Which way something goes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Way {
    Better,
    Worse,
}

/// What happens to a lane from one night on.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Turn {
    /// The night before it starts.
    from: u32,
    way: Option<Way>,
}

/// One building that changes.
struct Change {
    night: u32,
    building: usize,
    way: Way,
}

/// A number of its own for each of `parts`.
fn mixed(parts: [u64; 3]) -> u64 {
    parts.into_iter().fold(0x51_7c_c1_b7_27_22_0a_95, |sum, part| {
        (sum ^ part).wrapping_mul(0x9E37_79B9_7F4A_7C15).rotate_left(29)
    })
}

fn between((least, most): (f32, f32), roll: f32) -> f32 {
    least + (most - least) * roll
}

impl Street {
    /// Whether its road changes. Nobody asphalts a path, and nobody forgets the ministries.
    fn has_a_road_that_changes(&self) -> bool {
        !self.paving
            && !self.is_path()
            && !matches!(self.life, Life::Ministries | Life::Stilts | Life::Hamlet | Life::Forest)
    }

    /// The state of its road once it changed by this much. Nothing makes a road better than the best or
    /// worse than the worst, but one that was so from the start stays so.
    fn changed(&self, by: f32) -> f32 {
        let worst = if self.main { WORST.1 } else { WORST.0 };
        (self.quality + by).clamp(worst.min(self.quality), BEST.max(self.quality))
    }
}

impl Days {
    /// The nights that change something.
    fn counted(self) -> u32 {
        self.nights.min(MOST_NIGHTS)
    }

    /// The turns of the lane of this street, and how much its road has changed after them. A road that is
    /// much better than it was is more likely to get worse, and the other way round: the town never
    /// becomes all mud or all asphalt.
    fn lane(self, street: &Street) -> (Vec<Turn>, f32) {
        let own = |turn: u32| {
            Rng::with_seed(mixed([self.seed, u64::from(street.lane) << 1 | 1, u64::from(turn)]))
        };
        // The lanes do not change in step.
        let first = own(u32::MAX).u32(0..TURN);
        let (mut turns, mut by) = (Vec::new(), 0.0_f32);
        for turn in 0.. {
            let from = (turn * TURN).saturating_sub(first);
            if from >= self.counted() {
                break;
            }
            let mut rng = own(turn);
            let is = street.changed(by) - street.quality;
            let (roll, share) = (rng.f32(), 1.0 / 3.0);
            let way = if roll < share - is {
                Some(Way::Better)
            } else if roll > 1.0 - share - is {
                Some(Way::Worse)
            } else {
                None
            };
            let until = ((turn + 1) * TURN).saturating_sub(first);
            let nights = until.min(self.counted()) - from;
            let wear = between(WEAR, rng.f32());
            let (works, comes) = (between(WORKS, rng.f32()), rng.u32(0..until - from));
            by = is
                + match way {
                    Some(Way::Better) if comes < nights => works,
                    Some(Way::Better) => 0.0,
                    Some(Way::Worse) => -wear * nights as f32,
                    None => -wear * HARDLY * nights as f32,
                };
            turns.push(Turn { from, way });
        }
        (turns, by)
    }
}

impl Map {
    /// The same map after these days. It must be the map as it was drawn, and not one that changed.
    #[must_use]
    pub fn after(mut self, days: Days) -> Self {
        for street in self.streets.iter_mut().filter(|it| it.has_a_road_that_changes()) {
            street.quality = street.changed(days.lane(street).1);
        }
        self.days = days;
        self
    }

    /// What these buildings have become. Each one stays where it is.
    pub(super) fn aged(&self, mut buildings: Vec<Building>) -> Vec<Building> {
        if self.days.nights == 0 {
            return buildings;
        }
        let mut turns: BTreeMap<u16, Vec<Turn>> = BTreeMap::new();
        for street in &self.streets {
            turns.entry(street.lane).or_insert_with(|| self.days.lane(street).0);
        }
        let mut changes: Vec<Change> = Vec::new();
        for (number, building) in buildings.iter().enumerate() {
            let Some(lane) = self.lane_of(building).and_then(|lane| turns.get(&lane)) else {
                continue;
            };
            changes.extend(self.days.changes(number, building, lane));
        }
        // What happens first can leave room for something else, or take it.
        changes.sort_by_key(|it| (it.night, it.building));
        let mut is_gone = vec![false; buildings.len()];
        for Change { building, way, .. } in changes {
            if !is_gone[building] {
                self.step(building, way, &mut buildings, &mut is_gone);
            }
        }
        let mut gone = is_gone.into_iter();
        buildings.retain(|_| !gone.next().unwrap_or(false));
        buildings
    }

    /// The lane that the front of a building looks at.
    fn lane_of(&self, building: &Building) -> Option<u16> {
        let (x, z) = building.area.middle();
        let beside = self.streets.iter().filter_map(|street| {
            let place = street.locate(x, z);
            let far = place.across.abs() - building.area.size().1 / 2.0 - street.setback();
            (place.beyond < 1.0 && (-1.0..4.0).contains(&far)).then_some((far, street.lane))
        });
        beside.min_by(|one, other| one.0.total_cmp(&other.0)).map(|it| it.1)
    }
}

impl Days {
    /// When this building changes, beside a lane with these turns.
    fn changes(self, number: usize, building: &Building, turns: &[Turn]) -> Vec<Change> {
        let (x, z) = building.area.middle();
        // Its place is its name: a new building elsewhere changes nothing here.
        let own = u64::from(x.to_bits()) << 32 | u64::from(z.to_bits());
        let change = |turn: &Turn| {
            let mut rng = Rng::with_seed(mixed([self.seed, own, u64::from(turn.from)]));
            let (roll, night) = (rng.f32(), turn.from + rng.u32(1..=TURN));
            let (better, worse) = match turn.way {
                Some(Way::Better) => CHANGES,
                Some(Way::Worse) => (CHANGES.1, CHANGES.0),
                None => (CHANGES_ANYWAY, CHANGES_ANYWAY),
            };
            let way = if roll < better {
                Way::Better
            } else if roll < better + worse {
                Way::Worse
            } else {
                return None;
            };
            (night <= self.counted()).then_some(Change { night, building: number, way })
        };
        turns.iter().filter_map(change).collect()
    }
}

#[cfg(test)]
mod tests;
