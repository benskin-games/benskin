//! How a car, a taxi or a minibus drives on the main roads. Free of any engine.
//!
//! A driver keeps to the right, never overtakes and never leaves their line. They stop for whatever
//! is in front of them, and wait until it is gone. Lengths are in metres, times in seconds and
//! speeds in metres per second.

use fastrand::Rng;

use crate::{
    crossing::Who,
    map::{Life, Map, Street, VehicleKind},
};

/// What drives, one of each. Each one leaves half of the road free.
pub const DRIVES: [VehicleKind; 3] = [VehicleKind::Taxi, VehicleKind::Minibus, VehicleKind::Car];

/// From the middle of the road to the middle of a car.
pub const LINE: f32 = 2.2;
/// How far in front of the car a driver looks.
pub const SEES: f32 = 30.0;
/// Free way on each side of the car that a driver wants.
pub const BESIDE: f32 = 0.25;
/// The same beside a person or an animal in front of the car, who may still take a step.
const BESIDE_A_PERSON: f32 = 1.0;
/// The same beside one who waits next to the car until it has passed.
const BESIDE_WHO_WAITS: f32 = 0.1;

/// The speed on the worst road and on the best one.
const PACE: (f32, f32) = (4.0, 7.5);
/// How fast a car gains speed.
const GAINS: f32 = 1.5;
/// How hard a driver brakes when they plan it.
const PLANNED_BRAKING: f32 = 4.0;
/// The hardest a car brakes, for something that comes from the side.
const HARDEST_BRAKING: f32 = 9.0;
/// Room left between a car and what it waits for.
const WAITS_AT: f32 = 2.0;

/// How far before the middle of a crossroads a car gives way.
const GIVES_WAY_AT: f32 = 6.5;
/// Someone on the main street who gets to the crossroads sooner than this goes first.
const GOES_FIRST: f32 = 3.0;
/// Who is this close to the middle of the crossroads is on it.
const ON_THE_CROSSING: f32 = 5.0;
/// Slower than this, someone stands still.
const STANDS: f32 = 1.0;

/// How far from the player a car appears.
pub const APPEARS: f32 = 155.0;
/// How far from the player it goes away.
pub const LOST: f32 = 180.0;
/// The same for a car that something holds up for [`PATIENCE`].
const LOST_WHEN_STUCK: f32 = 90.0;
/// How long a car waits before it may go away sooner.
const PATIENCE: f32 = 20.0;
/// Two cars never appear closer to each other than this.
const APART: f32 = 40.0;
/// No car drives this close to the end of a road.
const BEFORE_THE_END: f32 = 10.0;

/// The way of the cars in one direction of a main road.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Lane {
    /// Whether the road goes along `x`. If not, it goes along `z`.
    pub is_across: bool,
    /// The way the cars go along that axis: 1 or -1.
    pub towards: f32,
    /// The middle of the lane, on the other axis.
    line: f32,
    /// The lowest and the highest place, on the axis of the road.
    ends: (f32, f32),
}

impl Lane {
    /// The point of the lane at this place on the axis of its road.
    #[must_use]
    pub fn at(&self, along: f32) -> (f32, f32) {
        if self.is_across { (along, self.line) } else { (self.line, along) }
    }

    /// Which way the cars look.
    #[must_use]
    pub fn ahead(&self) -> (f32, f32) {
        if self.is_across { (self.towards, 0.0) } else { (0.0, self.towards) }
    }

    /// The place of a point along the axis of the road, and how far it is from the lane.
    #[must_use]
    pub fn locate(&self, (x, z): (f32, f32)) -> (f32, f32) {
        let (along, across) = if self.is_across { (x, z) } else { (z, x) };
        (along, across - self.line)
    }

    /// Whether the road goes on there.
    #[must_use]
    pub fn goes_on(&self, along: f32) -> bool {
        (self.ends.0..=self.ends.1).contains(&along)
    }
}

/// Whether a street goes along `x`. The main roads are straight: along `x` or along `z`.
fn is_across(street: &Street) -> bool {
    street.ahead().1.abs() < street.ahead().0.abs()
}

/// The lanes of the main roads: two for the main street with the road out, two for each heavy axis.
#[must_use]
pub fn lanes(map: &Map) -> Vec<Lane> {
    let mut roads: Vec<(bool, f32, (f32, f32))> = Vec::new();
    let drives = |it: &&Street| it.main || it.life == Life::Axis;
    for street in map.streets.iter().filter(drives) {
        let is_across = is_across(street);
        let (from, to) = (street.from, street.to);
        let (middle, one, other) =
            if is_across { (from.1, from.0, to.0) } else { (from.0, from.1, to.1) };
        let ends = (one.min(other), one.max(other));
        // Streets that follow each other are one road.
        let joined = roads.iter_mut().find(|(across, line, it)| {
            (*across, *line) == (is_across, middle) && it.0 <= ends.1 && ends.0 <= it.1
        });
        match joined {
            Some((.., it)) => *it = (it.0.min(ends.0), it.1.max(ends.1)),
            None => roads.push((is_across, middle, ends)),
        }
    }
    let both_ways = roads.into_iter().flat_map(|(is_across, middle, (low, high))| {
        [1.0, -1.0].map(|towards| Lane {
            is_across,
            towards,
            // The right of someone who looks towards +z is at -x, and towards +x it is at +z.
            line: middle + if is_across { towards } else { -towards } * LINE,
            ends: (low + BEFORE_THE_END, high - BEFORE_THE_END),
        })
    });
    both_ways.collect()
}

/// Where a car appears next: a lane, and the place along it. It is always [`APPEARS`] from the
/// player, on the road that the player is on or near, and away from the other cars. `None` when no
/// place is good now.
#[must_use]
pub fn appears(
    lanes: &[Lane],
    player: (f32, f32),
    others: &[(f32, f32)],
    rng: &mut Rng,
) -> Option<(usize, f32)> {
    let lane = rng.choice(0..lanes.len())?;
    let (along, across) = lanes[lane].locate(player);
    let reach = (APPEARS * APPEARS - across * across).sqrt();
    // Three out of four come towards the player.
    let before = if rng.f32() < 0.75 { -1.0 } else { 1.0 };
    let place = along + before * lanes[lane].towards * reach;
    let at = lanes[lane].at(place);
    let is_free = others.iter().all(|other| (other.0 - at.0).hypot(other.1 - at.1) >= APART);
    (reach.is_finite() && lanes[lane].goes_on(place) && is_free).then_some((lane, place))
}

/// Something in front of a car.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct InFront {
    /// From the front of the car to it.
    pub gap: f32,
    /// How fast it goes the same way as the car. Negative when it comes closer by itself.
    pub speed: f32,
}

impl InFront {
    /// The fastest that a car may go behind it and still stop in time.
    fn allows(&self) -> f32 {
        let room = (self.gap - WAITS_AT).max(0.0);
        self.speed.max(0.0) + (2.0 * PLANNED_BRAKING * room).sqrt()
    }
}

/// A person or an animal on the road, if a car has to stop for them. `gap` is how far they are from
/// its front, and `aside` how far from its side.
#[must_use]
pub fn stops_for(who: Who, gap: f32, aside: f32) -> Option<InFront> {
    // Who stands next to the car waits for it: if it waited too, nobody would ever move.
    let waits = gap < who.stands_off();
    let room = if waits { BESIDE_WHO_WAITS } else { BESIDE_A_PERSON };
    let is_near = aside < room && (-who.size()[2]..SEES).contains(&gap);
    is_near.then_some(InFront { gap, speed: 0.0 })
}

/// Someone on the main street, as a car that waits at the crossroads sees them.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Crosses {
    /// How far before the crossroads they are. Negative when they passed it.
    pub before: f32,
    /// How fast they come closer to it.
    pub speed: f32,
}

impl Crosses {
    /// Whether they go first. Someone who stands still does not hold anyone up.
    fn goes_first(&self) -> bool {
        self.speed > STANDS
            && self.before > -ON_THE_CROSSING
            && self.before < ON_THE_CROSSING + self.speed * GOES_FIRST
    }
}

/// The line where a car of the heavy axis stops for the main street, if it has to. `before` is how
/// far its front is from the middle of the crossroads.
#[must_use]
pub fn gives_way(before: f32, others: impl IntoIterator<Item = Crosses>) -> Option<InFront> {
    let gap = before - GIVES_WAY_AT + WAITS_AT;
    let is_near = (0.0..SEES).contains(&gap);
    let waits = is_near && others.into_iter().any(|it| it.goes_first());
    waits.then_some(InFront { gap, speed: 0.0 })
}

/// Someone who drives a car.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Driver {
    speed: f32,
    waited: f32,
}

impl Driver {
    /// A driver on the way, on a road of this quality.
    #[must_use]
    pub fn on_the_way(quality: f32) -> Self {
        Self { speed: pace(quality), waited: 0.0 }
    }

    /// How fast the car goes.
    #[must_use]
    pub fn speed(&self) -> f32 {
        self.speed
    }

    /// Drives for some `seconds` on a road of this `quality`, and returns the new speed.
    pub fn drive(
        &mut self,
        quality: f32,
        in_front: impl IntoIterator<Item = InFront>,
        seconds: f32,
    ) -> f32 {
        let wanted = in_front.into_iter().map(|it| it.allows()).fold(pace(quality), f32::min);
        let least = (self.speed - HARDEST_BRAKING * seconds).max(0.0);
        self.speed = wanted.clamp(least, self.speed + GAINS * seconds);
        self.waited = if self.speed < STANDS { self.waited + seconds } else { 0.0 };
        self.speed
    }

    /// Whether the car goes away, so far from the player.
    #[must_use]
    pub fn is_lost(&self, distance: f32) -> bool {
        distance > if self.waited > PATIENCE { LOST_WHEN_STUCK } else { LOST }
    }
}

/// The speed that a driver likes on a road of this quality.
fn pace(quality: f32) -> f32 {
    PACE.0 + (PACE.1 - PACE.0) * quality
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{map::HALF_WIDTH, riding::TOP_SPEED};

    const STEP: f32 = 1.0 / 64.0;

    /// Drives towards something that stands `gap` in front, for some seconds. Returns the way left.
    fn drives_up_to(mut gap: f32, seconds: u16) -> (f32, Driver) {
        let mut driver = Driver::on_the_way(1.0);
        for _ in 0..seconds * 64 {
            gap -= driver.drive(1.0, [InFront { gap, speed: 0.0 }], STEP) * STEP;
        }
        (gap, driver)
    }

    #[test]
    fn cars_drive_on_the_right_of_the_main_street_and_the_axis() {
        let map = Map::first(21);
        let lanes = lanes(&map);
        assert_eq!(lanes.len(), 4);
        let straight = |it: &Street| it.ahead().0 == 0.0 || it.ahead().1 == 0.0;
        assert!(map.streets.iter().filter(|it| it.main || it.life == Life::Axis).all(straight));
        assert!(lanes.iter().any(|it| it.goes_on(-840.0) && !it.is_across), "{lanes:?}");
        for lane in &lanes {
            let (x, z) = lane.at(-150.0);
            let (ahead_x, ahead_z) = lane.ahead();
            // The middle of the road is on the left.
            let (left_x, left_z) = (x + ahead_z * LINE, z - ahead_x * LINE);
            let on_a_road = |street: &Street| {
                let place = street.locate(left_x, left_z);
                place.across.abs() < 1e-3 && place.beyond == 0.0
            };
            assert!(map.streets.iter().any(on_a_road), "{lane:?}");
        }
    }

    #[test]
    fn half_of_the_road_is_free_beside_every_car() {
        for kind in DRIVES {
            let (_, width, _) = kind.size();
            assert!(LINE - width / 2.0 > 0.9, "{kind:?} is over the middle");
            assert!(LINE + width / 2.0 < HALF_WIDTH, "{kind:?} is beside the road");
        }
    }

    #[test]
    fn a_car_is_slower_than_a_bike() {
        assert!(pace(0.0) > 3.0 && pace(1.0) < TOP_SPEED * 0.6);
    }

    #[test]
    fn a_car_stops_before_what_stands_in_front_of_it() {
        let (left, driver) = drives_up_to(25.0, 20);
        assert!((WAITS_AT - 0.1..WAITS_AT + 0.5).contains(&left), "{left}");
        assert!(driver.speed() < 0.1);
    }

    #[test]
    fn a_car_stops_for_someone_who_steps_in_front_of_it_at_four_metres() {
        let (left, _) = drives_up_to(4.0, 5);
        assert!(left > 0.5, "{left}");
    }

    #[test]
    fn a_car_leaves_room_in_front_of_it_and_passes_who_waits_beside_it() {
        for who in [Who::Zebu, Who::Child] {
            assert!(stops_for(who, 5.0, 0.8).is_some(), "{who:?}");
            assert_eq!(stops_for(who, 5.0, 1.2), None, "{who:?}");
            assert_eq!(stops_for(who, -0.3, 0.4), None, "{who:?} waits beside the car");
            assert!(stops_for(who, -0.3, 0.0).is_some(), "{who:?} is under the front of the car");
        }
    }

    #[test]
    fn a_car_goes_on_once_the_way_is_free() {
        let (_, mut driver) = drives_up_to(10.0, 10);
        for _ in 0..64 * 5 {
            driver.drive(1.0, [], STEP);
        }
        assert_eq!(driver.speed(), pace(1.0));
    }

    #[test]
    fn a_car_follows_a_slower_one() {
        let mut driver = Driver::on_the_way(1.0);
        let mut gap = 20.0;
        for _ in 0..64 * 30 {
            gap += (3.0 - driver.drive(1.0, [InFront { gap, speed: 3.0 }], STEP)) * STEP;
        }
        assert!((driver.speed() - 3.0).abs() < 0.2 && gap > 1.9, "{gap}");
    }

    #[test]
    fn a_car_of_the_axis_lets_the_main_street_go_first() {
        let comes = Crosses { before: 20.0, speed: 10.0 };
        assert!(gives_way(12.0, [comes]).is_some());
        for free in [
            Crosses { before: 60.0, speed: 10.0 },
            Crosses { before: -8.0, speed: 10.0 },
            Crosses { before: 3.0, speed: 0.0 },
        ] {
            assert_eq!(gives_way(12.0, [free]), None, "{free:?}");
        }
        assert_eq!(gives_way(2.0, [comes]), None, "it is already on the crossing");
    }

    #[test]
    fn a_car_that_gives_way_stops_before_the_crossing() {
        let mut driver = Driver::on_the_way(1.0);
        let mut before = 30.0;
        for _ in 0..64 * 20 {
            let line = gives_way(before, [Crosses { before: 5.0, speed: 5.0 }]);
            before -= driver.drive(1.0, line, STEP) * STEP;
        }
        assert!(before > HALF_WIDTH + 1.0, "{before}");
    }

    #[test]
    fn cars_appear_out_of_sight_and_apart() {
        let lanes = lanes(&Map::first(21));
        let mut rng = Rng::with_seed(3);
        for player in [(0.0, 0.0), (0.0, -150.0), (150.0, -150.0), (0.0, -700.0), (-120.0, 0.0)] {
            let other = (-LINE, player.1 - 150.0);
            let places: Vec<_> =
                (0..200).filter_map(|_| appears(&lanes, player, &[other], &mut rng)).collect();
            assert!(places.len() > 20, "{} places at {player:?}", places.len());
            for (lane, along) in places {
                let at = lanes[lane].at(along);
                let away = |from: (f32, f32)| (from.0 - at.0).hypot(from.1 - at.1);
                assert!((away(player) - APPEARS).abs() < 0.1 && away(other) >= APART);
            }
        }
    }

    #[test]
    fn a_car_that_cannot_go_on_goes_away_sooner() {
        let (_, stuck) = drives_up_to(5.0, 30);
        assert!(stuck.is_lost(100.0) && !stuck.is_lost(80.0));
        assert!(!Driver::on_the_way(1.0).is_lost(100.0));
    }
}
