//! What the clients of a quarter look for. Whoever waits in front of an office or a villa looks at
//! the bike first, and has heard how its driver rides. They pay more for a clean bike and a careful
//! driver, on top of the [price of the way](crate::fare).
//!
//! The player keeps the bike clean and rides well. The quarter, the hour and how many people need a
//! ride today are not theirs to choose. Nobody ever pays less for a dirty bike.

use std::ops::Range;

use fastrand::Rng;

use crate::{
    comfort::Mood,
    fare::Fare,
    map::{Life, Map},
    tariffs::Income,
};

/// Up to this much mud a bike is clean, and from the other on it is dirty.
const MUD: (f32, f32) = (0.1, 0.4);
/// Up to this record nobody trusts the driver, and from the other on everyone does.
const TRUST: (f32, f32) = (0.2, 0.8);
/// How much one ride counts in the record of a driver.
const ONE_RIDE: f32 = 0.2;
/// What a new driver starts with: a bit is said for them.
const NEW: f32 = 0.6;
/// On the day with the fewest people who need a ride, clients still add this share.
const QUIET_DAY: f32 = 0.4;

/// A quarter whose clients look at the bike.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Quarter {
    /// Around the ministries.
    Offices,
    /// A housing estate with villas.
    Villas,
    /// A heavy axis with banks.
    Banks,
}

impl Quarter {
    /// Every one of them.
    pub const ALL: [Self; 3] = [Self::Offices, Self::Villas, Self::Banks];

    /// The quarter of someone who waits here, or nothing where nobody minds the mud.
    #[must_use]
    pub fn at(map: &Map, (x, z): (f32, f32)) -> Option<Self> {
        let away = |street: &crate::map::Street| {
            let (at_x, at_z) = street.nearest(x, z);
            (at_x - x).hypot(at_z - z)
        };
        let nearest = map.streets.iter().min_by(|one, other| away(one).total_cmp(&away(other)))?;
        match nearest.life {
            Life::Ministries => Some(Self::Offices),
            Life::Estate => Some(Self::Villas),
            Life::Axis => Some(Self::Banks),
            _ => None,
        }
    }

    /// When people there look for a ride that suits them, as hours of the day.
    fn open(self) -> Range<f32> {
        match self {
            Self::Offices => 7.0..17.0,
            Self::Villas => 6.0..21.0,
            Self::Banks => 8.0..16.0,
        }
    }

    /// What they add at most, as a share of the price.
    fn most(self, income: &Income) -> f32 {
        let most = &income.standards;
        match self {
            Self::Offices => most.offices,
            Self::Villas => most.villas,
            Self::Banks => most.banks,
        }
    }

    /// How busy the quarter is on this day of a game, from 0 to 1. Nobody knows it before.
    #[must_use]
    pub fn busy(self, seed: u64, day: u32) -> f32 {
        let number = u64::from(day) * Self::ALL.len() as u64 + self as u64;
        Rng::with_seed(seed ^ number.wrapping_mul(0x9E37_79B9_7F4A_7C15)).f32()
    }

    /// How many people there need a ride at this hour, from 0 to 1. `day` is between 0 and 1, and
    /// says how busy the whole day is.
    #[must_use]
    pub fn demand(self, hour: f32, day: f32) -> f32 {
        if self.open().contains(&hour) {
            QUIET_DAY + (1.0 - QUIET_DAY) * day.clamp(0.0, 1.0)
        } else {
            0.0
        }
    }
}

/// How well a driver rode with the last clients, from 0 to 1. People talk.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Record(f32);

impl Default for Record {
    fn default() -> Self {
        Self(NEW)
    }
}

impl Record {
    /// A record of this share.
    #[must_use]
    pub fn of(share: f32) -> Self {
        Self(share.clamp(0.0, 1.0))
    }

    /// The share, from 0 to 1.
    #[must_use]
    pub fn share(self) -> f32 {
        self.0
    }

    /// A ride ends, and the client tells others how it was.
    pub fn ends(&mut self, mood: Mood) {
        let told = match mood {
            Mood::Calm => 1.0,
            Mood::Worried => 0.4,
            Mood::WantsOff => 0.0,
        };
        self.0 += (told - self.0) * ONE_RIDE;
    }
}

/// What keeps clients from paying more.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Lacks {
    /// The bike is dirty.
    CleanBike,
    /// The last clients complained.
    GoodRecord,
}

/// What a client adds to the price.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Bonus {
    /// As a share of the price.
    pub share: f32,
    /// What the driver can do about it, when half or more of the bonus is lost.
    pub lacks: Option<Lacks>,
}

impl Bonus {
    /// What the clients of this quarter add, for this much `mud` on the bike, from 0 to 1.
    #[must_use]
    pub fn of(quarter: Quarter, demand: f32, mud: f32, record: Record, income: &Income) -> Self {
        let within =
            |(from, to): (f32, f32), value: f32| ((value - from) / (to - from)).clamp(0.0, 1.0);
        let clean = 1.0 - within(MUD, mud);
        let trust = within(TRUST, record.0);
        let share = quarter.most(income) * demand * clean * trust;
        let lacks = if demand <= 0.0 || clean.min(trust) > 0.5 {
            None
        } else if clean <= trust {
            Some(Lacks::CleanBike)
        } else {
            Some(Lacks::GoodRecord)
        };
        Self { share, lacks }
    }

    /// The fare with the bonus, in whole coins. The tip stays the same.
    #[must_use]
    pub fn on(self, fare: Fare, income: &Income) -> Fare {
        let coins = (fare.price as f32 * self.share / income.coin as f32).round() as i64;
        Fare { price: fare.price + coins * income.coin, ..fare }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{region::Region, tariffs::Tariffs, waiting::WaitingPlaces};

    const FARE: Fare = Fare { price: 500, tip: 100 };

    fn income() -> Income {
        Tariffs::shipped().unwrap().income
    }

    fn price(quarter: Quarter, hour: f32, mud: f32, record: f32) -> i64 {
        let demand = quarter.demand(hour, 1.0);
        Bonus::of(quarter, demand, mud, Record::of(record), &income()).on(FARE, &income()).price
    }

    #[test]
    fn a_clean_bike_and_a_good_driver_earn_more_in_front_of_an_office() {
        assert_eq!(price(Quarter::Offices, 10.0, 0.0, 1.0), 800);
        assert!(price(Quarter::Villas, 10.0, 0.0, 1.0) > price(Quarter::Banks, 10.0, 0.0, 1.0));
        assert!(price(Quarter::Banks, 10.0, 0.0, 1.0) > FARE.price);
    }

    #[test]
    fn it_takes_both_and_nobody_ever_pays_less() {
        for quarter in Quarter::ALL {
            assert_eq!(price(quarter, 10.0, 1.0, 1.0), FARE.price);
            assert_eq!(price(quarter, 10.0, 0.0, 0.0), FARE.price);
        }
    }

    #[test]
    fn the_hour_and_the_day_are_not_for_the_player_to_choose() {
        assert_eq!(price(Quarter::Offices, 20.0, 0.0, 1.0), FARE.price);
        let on = |day| Quarter::Offices.demand(10.0, day);
        assert!(0.0 < on(0.0) && on(0.0) < on(0.5) && on(0.5) < on(1.0));
    }

    #[test]
    fn each_day_and_each_quarter_is_as_busy_as_it_likes() {
        let days: Vec<_> = (0..200).map(|day| Quarter::Offices.busy(7, day)).collect();
        let mean = days.iter().sum::<f32>() / 200.0;
        assert!((0.4..0.6).contains(&mean), "{mean}");
        assert!(days.windows(2).all(|it| it[0] != it[1]));
        assert_ne!(Quarter::Villas.busy(7, 3), Quarter::Offices.busy(7, 3));
        assert_eq!(Quarter::Villas.busy(7, 3), Quarter::Villas.busy(7, 3));
    }

    #[test]
    fn the_client_says_what_is_missing() {
        let lacks = |mud, record| {
            Bonus::of(Quarter::Offices, 1.0, mud, Record::of(record), &income()).lacks
        };
        assert_eq!(lacks(0.0, 1.0), None);
        assert_eq!(lacks(0.5, 1.0), Some(Lacks::CleanBike));
        assert_eq!(lacks(0.0, 0.4), Some(Lacks::GoodRecord));
        let closed = Bonus::of(Quarter::Offices, 0.0, 1.0, Record::default(), &income());
        assert_eq!(closed, Bonus::default());
    }

    #[test]
    fn a_record_takes_some_good_rides_and_one_lost_client_hurts() {
        let mut record = Record::default();
        (0..8).for_each(|_| record.ends(Mood::Calm));
        assert!(record.share() > TRUST.1, "{record:?}");
        let before = record;
        record.ends(Mood::Worried);
        let worried = record;
        record = before;
        record.ends(Mood::WantsOff);
        assert!(record.share() < worried.share() && worried.share() < before.share());
    }

    #[test]
    fn such_quarters_are_worth_a_way_and_most_clients_wait_elsewhere() {
        let map = Map::of(Region::LargeTown, 21);
        let places = WaitingPlaces::of(&map).beside_the_lanes().to_vec();
        for quarter in Quarter::ALL {
            let there = places.iter().filter(|at| Quarter::at(&map, **at) == Some(quarter)).count();
            let share = there as f32 / places.len() as f32;
            println!("{quarter:?}: {share}");
            assert!((0.005..0.25).contains(&share), "{quarter:?}: {share} of {}", places.len());
        }
    }
}
