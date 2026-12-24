//! The second bike: it rides where the driver rode, a little behind him.
//!
//! A friend of the bandit stays there. Someone who is there by chance turns off after a while.

use std::collections::VecDeque;

use super::ride::aside;
use crate::map::Map;

/// Along the way of the driver, it keeps this far behind him, in metres. The player sees it at the
/// edge of the picture.
const BEHIND: f32 = 3.6;
/// It rides this far to the side of his line, in metres: two bikes fit there.
const BESIDE: f32 = 1.7;
/// It first shows this far behind, in metres, and it is gone there too.
const OUT_OF_SIGHT: f32 = 45.0;
/// How much faster than the driver it comes, and how much slower it leaves, in metres per second.
const COMES: f32 = 7.0;
const LEAVES: f32 = 5.0;
/// How fast it changes sides, in metres per second.
const CHANGES_SIDES: f32 = 1.5;
/// One point of the way for each of these metres.
const EVERY: f32 = 0.5;

/// Places are in metres, as `(x, z)` on the ground.
type Place = (f32, f32);

/// A bike behind the driver.
#[derive(Debug, Clone, PartialEq)]
pub struct Follower {
    /// Where the driver rode, the newest place last.
    way: VecDeque<Place>,
    /// How far behind the driver it is along this way, in metres. `None` before it comes.
    behind: Option<f32>,
    beside: f32,
    /// How long it stays, in seconds. `None` for one who does not turn off.
    stays: Option<f32>,
}

impl Follower {
    /// Nobody is behind the driver yet. `stays` is in seconds, for someone there by chance.
    #[must_use]
    pub fn new(stays: Option<f32>) -> Self {
        Self { way: VecDeque::new(), behind: None, beside: 0.0, stays }
    }

    /// It comes up behind the driver.
    pub fn comes(&mut self) {
        self.behind.get_or_insert(OUT_OF_SIGHT);
    }

    /// It turns off now.
    pub fn leaves(&mut self) {
        self.stays = Some(0.0);
    }

    /// Whether it came and turned off again.
    #[must_use]
    pub fn is_gone(&self) -> bool {
        self.stays.is_some_and(|left| left <= 0.0)
            && self.behind.is_none_or(|behind| behind >= OUT_OF_SIGHT)
    }

    /// The driver is at `driver` after some seconds.
    pub fn go(&mut self, map: &Map, driver: Place, seconds: f32) {
        if self.way.back().is_none_or(|last| apart(*last, driver) >= EVERY) {
            self.way.push_back(driver);
        }
        while self.way.len() as f32 * EVERY > 2.0 * OUT_OF_SIGHT {
            self.way.pop_front();
        }
        let Some(behind) = self.behind else { return };
        let is_there = behind <= BEHIND;
        if let Some(stays) = &mut self.stays
            && (is_there || *stays <= 0.0)
        {
            *stays -= seconds;
        }
        let turns_off = self.stays.is_some_and(|left| left <= 0.0);
        let behind = if turns_off {
            (behind + LEAVES * seconds).min(OUT_OF_SIGHT)
        } else {
            (behind - COMES * seconds).max(BEHIND)
        };
        self.behind = Some(behind);
        // The side with the middle of the road has more room.
        if let Some((at, ahead)) = self.on_the_way(behind) {
            let [left, right] = [-BESIDE, BESIDE].map(|by| aside(map, beside(at, ahead, by)));
            let wanted = if left < right { -BESIDE } else { BESIDE };
            let most = CHANGES_SIDES * seconds;
            self.beside += (wanted - self.beside).clamp(-most, most);
        }
    }

    /// Where it is, and the direction it looks to. `None` while nobody can see it.
    #[must_use]
    pub fn place(&self) -> Option<(Place, Place)> {
        let behind = self.behind.filter(|behind| *behind < OUT_OF_SIGHT)?;
        let (at, ahead) = self.on_the_way(behind)?;
        Some((beside(at, ahead, self.beside), ahead))
    }

    /// The place this far back along the way, and the direction of the way there.
    fn on_the_way(&self, behind: f32) -> Option<(Place, Place)> {
        let mut left = behind;
        let newest = self.way.iter().rev();
        for (&to, &from) in newest.clone().zip(newest.skip(1)) {
            let length = apart(from, to);
            if left <= length {
                let share = left / length;
                let ahead = ((to.0 - from.0) / length, (to.1 - from.1) / length);
                return Some((
                    (to.0 + (from.0 - to.0) * share, to.1 + (from.1 - to.1) * share),
                    ahead,
                ));
            }
            left -= length;
        }
        None
    }
}

fn apart(one: Place, other: Place) -> f32 {
    (one.0 - other.0).hypot(one.1 - other.1)
}

/// This far to the right of a place, for someone who looks `ahead`.
fn beside((x, z): Place, ahead: Place, by: f32) -> Place {
    (x - ahead.1 * by, z + ahead.0 * by)
}

#[cfg(test)]
mod tests {
    use super::*;

    const STEP: f32 = 1.0 / 64.0;

    /// Rides along the main street at 8 m/s for some seconds, from `z`. Returns how far the other
    /// bike was behind at each step, and where the driver is at the end.
    fn ride(it: &mut Follower, z: f32, seconds: f32) -> (Vec<Option<f32>>, f32) {
        let (map, mut z) = (Map::first(1), z);
        let steps = (0..(seconds / STEP) as u32).map(|_| {
            z -= 8.0 * STEP;
            it.go(&map, (2.0, z), STEP);
            it.place().map(|((x, at), _)| (x - 2.0).hypot(at - z))
        });
        (steps.collect(), z)
    }

    #[test]
    fn nobody_is_there_before_it_comes() {
        assert!(ride(&mut Follower::new(None), 80.0, 5.0).0.iter().all(Option::is_none));
    }

    #[test]
    fn a_friend_of_the_bandit_comes_close_and_stays() {
        let mut it = Follower::new(None);
        let (_, z) = ride(&mut it, 80.0, 5.0);
        it.comes();
        let (away, _) = ride(&mut it, z, 30.0);
        let first = away.iter().flatten().next().unwrap();
        assert!(*first > 25.0, "it shows {first} m behind the driver");
        assert!(
            away[away.len() / 2..].iter().all(|it| it.is_some_and(|m| (3.0..4.5).contains(&m)))
        );
        assert!(!it.is_gone());
    }

    #[test]
    fn someone_there_by_chance_turns_off() {
        let mut it = Follower::new(Some(8.0));
        let (_, z) = ride(&mut it, 80.0, 5.0);
        it.comes();
        let (away, z) = ride(&mut it, z, 12.0);
        assert!(away.last().unwrap().is_some_and(|metres| metres < 5.0) && !it.is_gone());
        ride(&mut it, z, 15.0);
        assert!(it.is_gone() && it.place().is_none());
    }

    #[test]
    fn it_never_jumps() {
        let (map, mut it) = (Map::first(1), Follower::new(None));
        ride(&mut it, 80.0, 5.0);
        it.comes();
        let mut last: Option<Place> = None;
        // Straight on, then a turn onto the axis.
        for step in 0..1_500_u16 {
            let ridden = f32::from(step) * 8.0 * STEP;
            let driver =
                if ridden < 150.0 { (2.0, 40.0 - ridden) } else { (152.0 - ridden, -110.0) };
            it.go(&map, driver, STEP);
            let place = it.place().map(|it| it.0);
            if let (Some(last), Some(place)) = (last, place) {
                assert!(apart(last, place) < 2.5, "{last:?} to {place:?}");
            }
            last = place;
        }
    }

    #[test]
    fn it_rides_on_the_side_of_the_middle_of_the_road() {
        let mut it = Follower::new(None);
        let (_, z) = ride(&mut it, 80.0, 5.0);
        it.comes();
        ride(&mut it, z, 15.0);
        let ((x, _), _) = it.place().unwrap();
        assert!((0.0..1.0).contains(&x), "the driver is at 2, and it is at {x}");
    }
}
