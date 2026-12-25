//! Who shops at a stall, and what they do there: they look at one heap, go to the next one, and come
//! back. Some only talk.
//!
//! Each of them has a part of the front of one stall to themselves, so nobody walks into anybody.
//! Places are in metres along the front, from its middle. The same numbers always give the same people.

use fastrand::Rng;

/// How far in front of the goods they stand.
pub const BEFORE_THE_GOODS: f32 = 0.45;
/// Someone who makes room for a bike goes this near to the goods.
pub const MAKES_ROOM: f32 = 0.2;
/// How fast they go from heap to heap, in metres per second.
const STROLLS: f32 = 0.9;
/// How long they look at a heap, at least and at most, in seconds.
const LOOKS: (f32, f32) = (5.0, 16.0);
/// From the end of the front to the first of them, and between two.
const EDGE: f32 = 0.3;
const APART: f32 = 0.75;
/// Between two people who talk.
const TALKING: f32 = 0.9;
/// A front this long has room for more than one person.
const IS_LONG: f32 = 3.0;
/// The share of the small stalls where someone stands.
const AT_A_SMALL_ONE: f32 = 0.6;
/// The hours when most people shop, and when the last ones go home.
const DAY: (f32, f32) = (6.5, 19.5);
const LAST: f32 = 21.5;
/// The share of them who come after dark, and in the night.
const EVENING: f32 = 0.6;
const NIGHT: f32 = 0.03;

/// Someone in front of a stall.
#[derive(Debug, Clone, PartialEq)]
pub struct Shopper {
    /// Where they stop, and for how long.
    stops: Vec<(f32, f32)>,
    /// Which way they look when they talk to someone: -1 or 1 along the front.
    talks: Option<f32>,
    /// How far they are in their round, in seconds.
    since: f32,
    /// Below the share of [`share_at`], they come.
    keen: f32,
}

/// What someone in front of a stall does.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Doing {
    /// Where they are along the front.
    pub along: f32,
    /// Which way they look along the front: -1 or 1, or 0 at the goods.
    pub looks: f32,
}

/// The share of the shoppers who are there at this hour.
#[must_use]
pub fn share_at(hour: f32) -> f32 {
    match hour {
        hour if (DAY.0..DAY.1).contains(&hour) => 1.0,
        hour if (DAY.1..LAST).contains(&hour) => EVENING,
        _ => NIGHT,
    }
}

/// Those who shop at a stall with a front of this length.
#[must_use]
pub fn shoppers(front: f32, seed: u64) -> Vec<Shopper> {
    let mut rng = Rng::with_seed(seed);
    let half = front / 2.0 - EDGE;
    if front < IS_LONG {
        let comes = rng.f32() < AT_A_SMALL_ONE;
        return comes.then(|| strolls(-half, half, &mut rng)).into_iter().collect();
    }
    match rng.u8(..10) {
        0 => Vec::new(),
        1 | 2 => vec![strolls(-half, half, &mut rng)],
        3..=6 => {
            let split = half * (0.6 * rng.f32() - 0.3);
            let (left, right) = (split - APART / 2.0, split + APART / 2.0);
            vec![strolls(-half, left, &mut rng), strolls(right, half, &mut rng)]
        }
        // Two talk at one end, and someone buys at the other.
        _ => {
            let side = if rng.bool() { 1.0 } else { -1.0 };
            let (outer, inner) = (side * half, side * (half - TALKING));
            let keen = rng.f32();
            let talks = |at: f32, looks: f32| Shopper {
                stops: vec![(at, 1.0)],
                talks: Some(looks),
                since: 0.0,
                keen,
            };
            let other = side * (half - TALKING - APART);
            let buys = strolls(other.min(-side * half), other.max(-side * half), &mut rng);
            vec![talks(outer, -side), talks(inner, side), buys]
        }
    }
}

/// Someone who goes from heap to heap between these two places.
fn strolls(from: f32, to: f32, rng: &mut Rng) -> Shopper {
    let mut stop = |share: f32| {
        let looks = LOOKS.0 + (LOOKS.1 - LOOKS.0) * rng.f32();
        (from + (to - from) * share, looks)
    };
    let stops = vec![stop(0.0), stop(0.5), stop(1.0)];
    let mut one = Shopper { stops, talks: None, since: 0.0, keen: rng.f32() };
    one.since = one.round() * rng.f32();
    one
}

impl Shopper {
    /// Whether they come at an hour with this share of the shoppers.
    #[must_use]
    pub fn comes(&self, share: f32) -> bool {
        self.keen < share
    }

    /// Time goes on for them, by this many seconds.
    pub fn step(&mut self, seconds: f32) {
        self.since = (self.since + seconds) % self.round();
    }

    /// Where they are, and where they look.
    #[must_use]
    pub fn does(&self) -> Doing {
        let mut left = self.since;
        for (at, looks, next) in self.legs() {
            if left < looks {
                return Doing { along: at, looks: self.talks.unwrap_or_default() };
            }
            left -= looks;
            let (way, gone) = (next - at, left * STROLLS);
            if gone < way.abs() {
                return Doing { along: at + gone * way.signum(), looks: way.signum() };
            }
            left -= way.abs() / STROLLS;
        }
        Doing { along: self.stops[0].0, looks: self.talks.unwrap_or_default() }
    }

    /// Each stop, how long they stay there, and the next stop.
    fn legs(&self) -> impl Iterator<Item = (f32, f32, f32)> {
        let next = self.stops.iter().cycle().skip(1);
        self.stops.iter().zip(next).map(|(&(at, looks), &(next, _))| (at, looks, next))
    }

    /// How long one round takes, in seconds.
    fn round(&self) -> f32 {
        self.legs().map(|(at, looks, next)| looks + (next - at).abs() / STROLLS).sum()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Everyone at the stalls of a day, with the length of the front.
    fn crowds() -> impl Iterator<Item = (f32, Vec<Shopper>)> {
        [1.9, 4.4, 6.0]
            .into_iter()
            .flat_map(|front| (0..60).map(move |it| (front, shoppers(front, it))))
    }

    #[test]
    fn nobody_walks_into_anybody_or_past_the_end_of_the_stall() {
        for (front, mut crowd) in crowds() {
            for _ in 0..400 {
                crowd.iter_mut().for_each(|it| it.step(0.25));
                let mut places: Vec<f32> = crowd.iter().map(|it| it.does().along).collect();
                places.sort_by(f32::total_cmp);
                assert!(places.windows(2).all(|two| two[1] - two[0] > 0.6), "{places:?}");
                assert!(places.iter().all(|at| at.abs() <= front / 2.0), "{places:?}");
            }
        }
    }

    #[test]
    fn most_stalls_have_someone_and_a_long_one_has_more() {
        let mean =
            |front: f32| (0..200).map(|it| shoppers(front, it).len() as f32).sum::<f32>() / 200.0;
        assert!(mean(1.9) > 0.4 && mean(4.4) > 1.6, "{} and {}", mean(1.9), mean(4.4));
    }

    #[test]
    fn someone_who_buys_stops_and_walks_on_but_never_jumps() {
        let mut one = strolls(-1.5, 1.5, &mut Rng::with_seed(3));
        let (mut stood, mut walked, mut before) = (0, 0, one.does().along);
        for _ in 0..4000 {
            one.step(1.0 / 64.0);
            let step = (one.does().along - before).abs();
            before = one.does().along;
            assert!(step < STROLLS / 64.0 + 0.001, "{step} m at once");
            if step > 0.0 { walked += 1 } else { stood += 1 }
        }
        assert!(stood > walked && walked > 100, "{stood} and {walked}");
    }

    #[test]
    fn two_who_talk_look_at_each_other_and_come_together() {
        let pairs = crowds().map(|it| it.1).filter(|it| it.iter().any(|one| one.talks.is_some()));
        for crowd in pairs {
            let two: Vec<_> = crowd.iter().filter(|it| it.talks.is_some()).collect();
            let [one, other] = two[..] else { panic!("{two:?}") };
            let way = other.does().along - one.does().along;
            assert!(one.does().looks * way > 0.0 && other.does().looks * way < 0.0);
            assert!(one.comes(0.5) == other.comes(0.5));
        }
    }

    #[test]
    fn the_market_empties_after_dark() {
        let there = |hour| {
            let share = share_at(hour);
            crowds().flat_map(|it| it.1).filter(|it| it.comes(share)).count()
        };
        assert!(there(12.0) > there(20.0) && there(20.0) > there(2.0) && there(2.0) > 0);
    }
}
