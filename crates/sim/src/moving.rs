//! Someone who moves house by moto-taxi: their things on the rack, and a long ride. So does someone
//! who brings a large pig home from the market.
//!
//! The ropes come loose with each hard jolt. The load leans first, and then the thing on top falls.
//! A stop ties the ropes again. Whoever stops next to a thing that fell picks it up.
//! A pig never lies still for long. When it struggles, it pulls the bike to one side and works its way
//! out of the ropes. A slow bike calms it.

use std::f32::consts::TAU;

use crate::{
    comfort::is_felt,
    hurry::careful_ride,
    map::{Life, Map, STRIP},
    passenger::RIDE_LENGTH,
    riding::Handling,
    tariffs::{Costs, Income, MovingTariffs},
};

/// Of all the clients that the driver knows, this share moves house. Beside a market, as many more
/// bring a pig home.
pub const SHARE: f32 = 0.15;
/// The driver picks up what fell from this far, in metres.
pub const REACH: f32 = 3.5;
/// How many times the patience of anyone else someone has who sits next to all they own: they get off
/// last, for nobody else would take their things along.
pub const PATIENCE: f32 = 3.0;
/// A market reaches this far around the middle of its place, in metres.
const MARKET: f32 = 90.0;
/// What the driver does before and after each ride, in seconds. It is in every fare.
const BETWEEN_RIDES: f32 = 40.0;
/// The hard jolts that new ropes bear before something falls.
const HOLDS: f32 = 5.0;
/// The load leans once this share of it is used up.
const LEANS: f32 = 0.5;
/// What is left on the rack is still loose after something fell.
const AFTER_A_FALL: f32 = 0.4;
/// How long the driver stands still to tie loose ropes again, in seconds.
const TIES: f32 = 3.0;
/// A pig struggles once in this many seconds, for this long.
const STRUGGLES_EVERY: f32 = 14.0;
const STRUGGLES_FOR: f32 = 2.5;
/// How often it throws itself from side to side in that time.
const SWINGS: f32 = 2.5;
/// How far it turns the handlebar, as a share of a full turn.
const PULL: f32 = 0.3;
/// How much of new ropes it uses up while it struggles, per second, on a fast and on a slow bike.
const WRIGGLES: (f32, f32) = (0.1, 0.03);
/// A bike slower than this calms it, in metres per second.
pub const CALMS: f32 = 5.0;
/// What the bike loses of its brakes, its pull and its grip for each thing on the rack.
const HEAVIER: f32 = 0.05;

/// One thing on the rack.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Piece {
    /// A hard suitcase.
    Suitcase,
    /// A large checked bag with a zip.
    Bag,
    /// A mattress, rolled up and tied.
    Mattress,
    /// A large pig, alive.
    Pig,
}

/// What someone takes along to their new home.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Luggage {
    /// Two suitcases.
    Suitcases,
    /// A student with a mattress and a bag.
    Student,
    /// Everything that one room holds.
    Household,
    /// A large pig from the market. It lies across the rack.
    Pig,
}

impl Luggage {
    /// Every kind.
    pub const ALL: [Self; 4] = [Self::Suitcases, Self::Student, Self::Household, Self::Pig];
    /// The kinds that people take along everywhere.
    const OF_A_MOVE: [Self; 3] = [Self::Suitcases, Self::Student, Self::Household];

    /// The things, from the bottom to the top.
    #[must_use]
    pub fn pieces(self) -> &'static [Piece] {
        use Piece::{Bag, Mattress, Suitcase};
        match self {
            Self::Suitcases => &[Suitcase, Suitcase],
            Self::Student => &[Bag, Mattress],
            Self::Household => &[Suitcase, Suitcase, Bag, Mattress],
            Self::Pig => &[Piece::Pig],
        }
    }

    /// What someone with this `roll`, between 0 and 1, takes along. Most clients have nothing.
    #[must_use]
    pub fn of(roll: f32, beside_a_market: bool) -> Option<Self> {
        if (SHARE..2.0 * SHARE).contains(&roll) && beside_a_market {
            return Some(Self::Pig);
        }
        let turn = (roll / SHARE * Self::OF_A_MOVE.len() as f32) as usize;
        Self::OF_A_MOVE.get(turn).copied()
    }
}

impl Piece {
    /// Whether it lives, and pulls at the ropes.
    #[must_use]
    pub fn is_alive(self) -> bool {
        self == Self::Pig
    }

    /// Half of its width on the rack, in metres: a pig sticks out on both sides.
    #[must_use]
    pub fn half_width(self) -> f32 {
        match self {
            Self::Suitcase | Self::Bag => 0.3,
            Self::Mattress => 0.45,
            Self::Pig => 0.62,
        }
    }

    /// How many ordinary things it weighs.
    fn weight(self) -> f32 {
        if self.is_alive() { 4.0 } else { 1.0 }
    }

    /// What the client adds to the fare for it, in FCFA.
    fn price(self, moving: &MovingTariffs) -> i64 {
        if self.is_alive() { moving.animal } else { moving.piece }
    }

    /// What the client keeps back when it stays on the road, in FCFA.
    fn worth(self, moving: &MovingTariffs) -> i64 {
        if self.is_alive() { moving.lost_animal } else { moving.lost }
    }
}

/// How the player's bike rides with these things on the rack.
#[must_use]
pub fn loaded(ride: Handling, pieces: &[Piece]) -> Handling {
    let share = 1.0 - HEAVIER * pieces.iter().map(|it| it.weight()).sum::<f32>();
    ride.with_braking(share).with_pickup(share).with_grip(share)
}

/// The ropes around the load.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Ropes {
    /// From 0, tied well, to 1, when something falls.
    loose: f32,
}

impl Ropes {
    /// Shakes the load. `speed_change` is the sudden speed change in any direction, in metres per
    /// second. Returns whether the thing on top falls.
    pub fn jolt(&mut self, speed_change: f32) -> bool {
        if !is_felt(speed_change) {
            return false;
        }
        self.loosen(speed_change * speed_change / (HOLDS * HOLDS))
    }

    fn loosen(&mut self, share: f32) -> bool {
        self.loose += share;
        let falls = self.loose >= 1.0;
        if falls {
            self.loose = AFTER_A_FALL;
        }
        falls
    }

    /// Lets the driver tie them while the bike stands still. Returns whether they just got tight.
    pub fn tie(&mut self, seconds: f32) -> bool {
        let before = self.loose;
        self.loose = (before - seconds / TIES).max(0.0);
        before > 0.0 && self.loose == 0.0
    }

    /// Whether the load leans: the last warning.
    #[must_use]
    pub fn lean(&self) -> bool {
        self.loose >= LEANS
    }

    /// How loose they are, from 0 to 1.
    #[must_use]
    pub fn loose(&self) -> f32 {
        self.loose
    }
}

/// An animal on the rack, which struggles from time to time.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Struggle {
    /// How long it has been on the rack, in seconds.
    since: f32,
}

impl Struggle {
    /// Lets it ride along for a moment, on a bike with this speed in metres per second. Returns
    /// whether it falls.
    pub fn pass(&mut self, seconds: f32, speed: f32, ropes: &mut Ropes) -> bool {
        self.since += seconds;
        let share = if speed.abs() < CALMS { WRIGGLES.1 } else { WRIGGLES.0 };
        self.is_on() && ropes.loosen(share * seconds)
    }

    /// Whether it struggles now.
    #[must_use]
    pub fn is_on(&self) -> bool {
        self.since % STRUGGLES_EVERY > STRUGGLES_EVERY - STRUGGLES_FOR
    }

    /// How far it throws itself to one side now, between -1 and 1. Left is positive.
    #[must_use]
    pub fn swing(&self) -> f32 {
        let into = self.since % STRUGGLES_EVERY - (STRUGGLES_EVERY - STRUGGLES_FOR);
        if into > 0.0 { (into / STRUGGLES_FOR * SWINGS * TAU).sin() } else { 0.0 }
    }

    /// How far it turns the handlebar now, as for `steer`.
    #[must_use]
    pub fn pull(&self) -> f32 {
        self.swing() * PULL
    }
}

/// Whether someone who waits at `at` comes from any market of the town, or from a street of traders.
#[must_use]
pub fn is_beside_a_market(map: &Map, at: (f32, f32)) -> bool {
    map.markets().any(|it| (it.at.0 - at.0).hypot(it.at.1 - at.1) < MARKET)
        || map
            .streets
            .iter()
            .filter(|street| street.life == Life::Trade)
            .any(|street| street.area(STRIP).contains(at.0, at.1))
}

/// What a ride of this many metres costs, in FCFA, next to the fare of an ordinary one. It grows
/// with the time that a careful driver needs.
///
/// The fare by distance and risk replaces it.
#[must_use]
pub fn long_fare(metres: f32, income: &Income) -> i64 {
    let lasts = |metres| careful_ride(metres) + BETWEEN_RIDES;
    (income.fare as f32 * lasts(metres) / lasts(RIDE_LENGTH)).round() as i64
}

/// The fuel for a ride of this many metres, in FCFA.
#[must_use]
pub fn fuel(metres: f32, costs: &Costs) -> i64 {
    (costs.fuel_per_ride as f32 * metres / RIDE_LENGTH) as i64
}

/// The agreed price of a move: the ride, and something for each thing.
#[must_use]
pub fn price(luggage: Luggage, metres: f32, income: &Income, moving: &MovingTariffs) -> Income {
    let things: i64 = luggage.pieces().iter().map(|it| it.price(moving)).sum();
    Income { fare: long_fare(metres, income) + things, tip: income.tip }
}

/// What someone pays at their new home, when the `missing` things fell on the way and stayed there.
/// They never ask the driver for money.
#[must_use]
pub fn paid(promised: i64, missing: &[Piece], moving: &MovingTariffs) -> i64 {
    (promised - missing.iter().map(|it| it.worth(moving)).sum::<i64>()).max(0)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::map::PlaceKind;
    use crate::tariffs::Tariffs;

    fn falls(ropes: &mut Ropes, jolts: usize, speed_change: f32) -> usize {
        (0..jolts).filter(|_| ropes.jolt(speed_change)).count()
    }

    #[test]
    fn a_careful_ride_never_loosens_the_ropes() {
        let mut ropes = Ropes::default();
        assert_eq!(falls(&mut ropes, 1_000, 1.1), 0);
        assert_eq!(ropes, Ropes::default());
    }

    #[test]
    fn the_load_leans_before_anything_falls() {
        let mut ropes = Ropes::default();
        let warned = (0..100).find(|_| ropes.jolt(2.0) || ropes.lean());
        assert!(warned.is_some() && ropes.lean() && ropes.loose() < 1.0);
        assert_eq!(falls(&mut ropes, 4, 2.0), 1);
    }

    #[test]
    fn a_short_stop_ties_the_ropes_again() {
        let mut ropes = Ropes::default();
        falls(&mut ropes, 5, 2.0);
        assert!(!ropes.tie(0.5) && ropes.loose() > 0.0);
        assert!(ropes.tie(TIES), "the driver hears it once");
        assert!(!ropes.tie(1.0));
    }

    #[test]
    fn a_crash_throws_something_off_at_once() {
        assert!(Ropes::default().jolt(8.0));
    }

    #[test]
    fn a_pig_gets_free_on_the_best_road_and_a_stop_in_time_holds_it() {
        let (mut pig, mut ropes) = (Struggle::default(), Ropes::default());
        assert!((0..700).any(|_| pig.pass(0.1, 10.0, &mut ropes)));
        let (mut pig, mut ropes) = (Struggle::default(), Ropes::default());
        for _ in 0..6_000 {
            assert!(!pig.pass(0.1, 10.0, &mut ropes));
            if ropes.lean() {
                ropes.tie(TIES);
            }
        }
    }

    #[test]
    fn a_pig_pulls_to_both_sides_then_rests_and_a_slow_bike_calms_it() {
        let mut pig = Struggle::default();
        let (mut fast, mut slow) = (Ropes::default(), Ropes::default());
        let pulls: Vec<_> = (0..140)
            .map(|_| {
                pig.pass(0.1, 10.0, &mut fast);
                pig.pull()
            })
            .collect();
        assert!(pulls[..110].iter().all(|&it| it == 0.0), "it rests first");
        assert!(pulls.iter().any(|&it| it > 0.2) && pulls.iter().any(|&it| it < -0.2));
        let mut pig = Struggle::default();
        (0..140).for_each(|_| assert!(!pig.pass(0.1, CALMS - 1.0, &mut slow)));
        assert!(0.0 < slow.loose() && slow.loose() < 0.5 * fast.loose());
    }

    fn of_1_000(beside_a_market: bool, wanted: impl Fn(Luggage) -> bool) -> usize {
        let all = (0..1_000_u16).map(|it| f32::from(it) / 1_000.0);
        all.filter_map(|roll| Luggage::of(roll, beside_a_market)).filter(|&it| wanted(it)).count()
    }

    #[test]
    fn a_few_clients_move_house_and_pigs_only_come_from_the_market() {
        for luggage in Luggage::OF_A_MOVE {
            for market in [false, true] {
                let count = of_1_000(market, |it| it == luggage);
                assert!((45..=55).contains(&count), "{luggage:?}: {count} of 1,000");
            }
        }
        assert_eq!(of_1_000(false, |it| it == Luggage::Pig), 0);
        assert!((145..=155).contains(&of_1_000(true, |it| it == Luggage::Pig)));
    }

    #[test]
    fn the_market_has_its_street_and_its_place_and_the_main_street_has_none() {
        let map = Map::first(1);
        assert!(is_beside_a_market(&map, (70.7, -80.0)) && is_beside_a_market(&map, (66.0, 448.0)));
        assert!(!is_beside_a_market(&map, (5.0, 0.0)));
    }

    #[test]
    fn people_bring_a_pig_from_every_market() {
        let map = Map::first(1);
        assert!(map.markets().any(|it| it.kind == PlaceKind::CattleMarket));
        assert!(map.markets().all(|it| is_beside_a_market(&map, it.at)));
    }

    #[test]
    fn each_thing_makes_the_bike_heavier() {
        let braking = |luggage: Luggage| loaded(Handling::PLAYER, luggage.pieces()).braking;
        assert_eq!(loaded(Handling::PLAYER, &[]), Handling::PLAYER);
        assert!(braking(Luggage::Household) < braking(Luggage::Suitcases));
        assert!(braking(Luggage::Pig) > 0.7 * Handling::PLAYER.braking);
    }

    #[test]
    fn a_longer_move_pays_more_and_each_lost_thing_costs() {
        let Tariffs { income, moving, .. } = Tariffs::shipped().unwrap();
        let fare = |metres| price(Luggage::Suitcases, metres, &income, &moving).fare;
        assert_eq!(long_fare(RIDE_LENGTH, &income), income.fare);
        assert!(fare(900.0) > fare(400.0) && fare(400.0) > income.fare);
        assert_eq!(paid(5_000, &[], &moving), 5_000);
        assert_eq!(paid(5_000, &[Piece::Bag], &moving), 5_000 - moving.lost);
        assert_eq!(paid(5_000, &[Piece::Pig], &moving), 5_000 - moving.lost_animal);
        assert_eq!(paid(100, &[Piece::Bag; 4], &moving), 0);
    }
}
