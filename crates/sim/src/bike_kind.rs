//! The kinds of bike that the player rides, and how each of them rides.

use crate::{pair, riding::Handling, slip::DRY, suspension::Springs};

/// Share of the top speed and of the grip on a dry road that the tall bike with coarse tyres has.
const TRAIL_TOP_SPEED: f32 = 0.8;
const TRAIL_GRIP: f32 = 0.85;
/// How much its tyres still feel of high grass and of wet ground, from 0 to 1.
const TRAIL_FEELS_GRASS: f32 = 0.5;
const TRAIL_FEELS_WET: f32 = 0.55;
/// Share of the top speed that the light scooter has, and how much quicker it starts and turns.
const SCOOTER_TOP_SPEED: f32 = 0.7;
const SCOOTER_PICKUP: f32 = 1.2;
const SCOOTER_HANDS: f32 = 1.4;
/// How much more its small, smooth wheels feel of short grass and of wet ground. High grass
/// holds back the taxi just as much.
const SCOOTER_FEELS_GRASS: f32 = 1.4;
const SCOOTER_FEELS_WET: f32 = 1.3;
/// Share of the top speed that the long bike has, and how much slower it starts and turns.
const GIANT_TOP_SPEED: f32 = 0.65;
const GIANT_PICKUP: f32 = 0.6;
const GIANT_HANDS: f32 = 0.6;
const GIANT_TURNING: f32 = 0.6;
/// How many clients sit on it, one behind the other.
const GIANT_SEATS: usize = 6;
/// Share of its braking that it loses with each client after the first.
const GIANT_HEAVIER: f32 = 0.08;
/// How much harder a hole shakes everyone on it, for each client after the first.
const GIANT_SHAKEN: f32 = 0.05;
/// Share of the patience that is left when its clients share the long seat.
const GIANT_SHARED: f32 = 0.85;
/// How much further back its rear wheel is than on the usual bike, in metres.
const GIANT_LONGER: f32 = 1.2;

/// The most clients that any bike of the player carries.
pub const MOST_SEATS: usize = GIANT_SEATS;

/// Which bike the player rides.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
pub enum BikeKind {
    /// The usual moto-taxi of a town: fast on a road.
    #[default]
    Taxi,
    /// A tall bike with coarse tyres and long springs: slower on a road, at home beside it.
    Trail,
    /// A light scooter with small wheels: quick in a town, weak on holes, grass and wet ground.
    Scooter,
    /// A bike of 3.2 m that welders made longer: slow and wide in a bend, with six places.
    Giant,
}

impl BikeKind {
    /// Every kind of bike.
    pub const ALL: [Self; 4] = [Self::Taxi, Self::Trail, Self::Scooter, Self::Giant];

    /// The name of the kind, as the command line and the saved game write it.
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Self::Taxi => "taxi",
            Self::Trail => "trail",
            Self::Scooter => "scooter",
            Self::Giant => "giant",
        }
    }

    /// The kind with this name.
    #[must_use]
    pub fn named(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|kind| kind.name() == name)
    }

    /// The springs of its two wheels.
    #[must_use]
    pub fn springs(self) -> Springs {
        match self {
            Self::Taxi => Springs::TAXI,
            Self::Trail => Springs::OFF_ROAD,
            Self::Scooter => Springs::SMALL_WHEELS,
            Self::Giant => Springs::LONG,
        }
    }

    /// How many clients it carries behind the driver.
    #[must_use]
    pub fn seats(self) -> usize {
        if self == Self::Giant { GIANT_SEATS } else { pair::SEATS }
    }

    /// Whether one more client finds a seat.
    #[must_use]
    pub fn has_a_free_seat(self, clients: usize) -> bool {
        clients < self.seats()
    }

    /// Share of its braking that it keeps with this many clients.
    #[must_use]
    pub fn braking(self, clients: usize) -> f32 {
        if self == Self::Giant {
            1.0 - GIANT_HEAVIER * pair::more_than_one(clients)
        } else {
            pair::braking(clients)
        }
    }

    /// Share of a client's patience that is left with this many clients on it.
    #[must_use]
    pub fn patience(self, clients: usize) -> f32 {
        if self == Self::Giant && clients > 1 { GIANT_SHARED } else { pair::patience(clients) }
    }

    /// What each of this many clients feels of a sudden speed change, in metres per second.
    #[must_use]
    pub fn felt(self, speed_change: f32, clients: usize) -> f32 {
        if self == Self::Giant {
            speed_change * (1.0 + GIANT_SHAKEN * pair::more_than_one(clients))
        } else {
            pair::felt(speed_change, clients)
        }
    }

    /// How much further back its rear wheel is than on the usual bike, in metres. The driver and the
    /// front wheel are where they always are.
    #[must_use]
    pub const fn longer(self) -> f32 {
        match self {
            Self::Taxi | Self::Trail | Self::Scooter => 0.0,
            Self::Giant => GIANT_LONGER,
        }
    }

    /// How a bike of this kind answers a rider who would ride the usual one like this.
    #[must_use]
    pub fn tunes(self, usual: Handling) -> Handling {
        match self {
            Self::Taxi => usual,
            Self::Trail => usual.with_top_speed(TRAIL_TOP_SPEED).with_grip(TRAIL_GRIP),
            Self::Scooter => usual
                .with_top_speed(SCOOTER_TOP_SPEED)
                .with_pickup(SCOOTER_PICKUP)
                .with_hands(SCOOTER_HANDS),
            Self::Giant => usual
                .with_top_speed(GIANT_TOP_SPEED)
                .with_pickup(GIANT_PICKUP)
                .with_hands(GIANT_HANDS)
                .with_turning(GIANT_TURNING),
        }
    }

    /// How thick grass of this thickness feels to its tyres, from 0 to 1.
    #[must_use]
    pub fn feels_grass(self, thickness: f32) -> f32 {
        match self {
            Self::Taxi | Self::Giant => thickness,
            Self::Trail => thickness * TRAIL_FEELS_GRASS,
            Self::Scooter => (thickness * SCOOTER_FEELS_GRASS).min(1.0),
        }
    }

    /// The grip of its tyres on ground that leaves the usual ones this share of theirs.
    #[must_use]
    pub fn bites(self, grip: f32) -> f32 {
        match self {
            Self::Taxi | Self::Giant => grip,
            Self::Trail => DRY - (DRY - grip) * TRAIL_FEELS_WET,
            Self::Scooter => DRY - (DRY - grip) * SCOOTER_FEELS_WET,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{riding::TOP_SPEED, soil::Soil};

    const STEP: f32 = 1.0 / 64.0;

    /// The speed after ten seconds at full throttle.
    fn gets_to(ride: Handling) -> f32 {
        (0..640).fold(0.0, |speed, _| ride.next_speed(speed, 1.0, STEP))
    }

    fn in_grass(kind: BikeKind) -> Handling {
        kind.tunes(Handling::PLAYER).through_grass(kind.feels_grass(1.0))
    }

    #[test]
    fn every_kind_has_a_name_of_its_own() {
        for kind in BikeKind::ALL {
            assert_eq!(BikeKind::named(kind.name()), Some(kind));
        }
        assert_eq!(BikeKind::named("boat"), None);
    }

    #[test]
    fn the_usual_bike_rides_as_before() {
        let taxi = BikeKind::default();
        assert_eq!(taxi.tunes(Handling::PLAYER), Handling::PLAYER);
        assert_eq!((taxi.feels_grass(0.7), taxi.bites(0.6)), (0.7, 0.6));
    }

    #[test]
    fn the_trail_bike_wins_in_grass_and_loses_on_an_open_road() {
        let [taxi, trail, ..] = BikeKind::ALL.map(|kind| gets_to(in_grass(kind)));
        assert!(trail > 1.2 * taxi, "{trail} against {taxi} m/s in grass");
        let [taxi, trail, ..] = BikeKind::ALL.map(|kind| kind.tunes(Handling::PLAYER).top_speed);
        assert!(trail < taxi && trail > 2.0 * TOP_SPEED, "{trail} against {taxi} m/s");
    }

    #[test]
    fn coarse_tyres_hold_better_on_wet_earth_and_never_better_than_on_dry_ground() {
        for soil in Soil::ALL {
            let wet = soil.grip(1.0);
            let bites = BikeKind::Trail.bites(wet);
            assert!(bites >= wet && bites <= DRY, "{soil:?}: {bites} against {wet}");
        }
        assert_eq!(BikeKind::Trail.bites(DRY), DRY);
    }

    #[test]
    fn coarse_tyres_turn_wider_on_a_dry_road() {
        let [taxi, trail, ..] =
            BikeKind::ALL.map(|kind| kind.tunes(Handling::PLAYER).turn_rate(TOP_SPEED, 1.0));
        assert!(trail < taxi);
    }

    #[test]
    fn the_scooter_wins_in_a_town_and_loses_everywhere_else() {
        let kinds = [BikeKind::Taxi, BikeKind::Scooter];
        let after = |seconds: u8, ride: Handling| {
            (0..64 * u32::from(seconds)).fold(0.0, |speed, _| ride.next_speed(speed, 1.0, STEP))
        };
        let [taxi, scooter] = kinds.map(|kind| kind.tunes(Handling::PLAYER));
        assert!(after(1, scooter) > after(1, taxi), "it leaves the lights first");
        assert!(after(20, scooter) < after(20, taxi), "it stays behind on an open road");
        assert!(scooter.top_speed > 1.8 * TOP_SPEED, "it keeps the pace of a town");
        assert!(scooter.next_steer(0.0, 1.0, STEP) > taxi.next_steer(0.0, 1.0, STEP));
        assert!(BikeKind::Scooter.feels_grass(0.3) > 1.3 * BikeKind::Taxi.feels_grass(0.3));
        assert_eq!(kinds.map(|kind| kind.feels_grass(1.0)), [1.0; 2], "nothing is thicker");
        let [taxi, scooter] = kinds.map(|kind| gets_to(in_grass(kind)));
        assert!(scooter > 1.0 && scooter <= taxi, "{scooter} against {taxi} m/s in grass");
    }

    #[test]
    fn small_wheels_slip_first_on_wet_ground_but_never_lose_all_grip() {
        for soil in Soil::ALL {
            let wet = soil.grip(1.0);
            let bites = BikeKind::Scooter.bites(wet);
            assert!(bites <= wet && bites > 0.1, "{soil:?}: {bites} against {wet}");
        }
        assert_eq!(BikeKind::Scooter.bites(DRY), DRY);
    }

    #[test]
    fn six_clients_fit_on_the_giant_and_two_on_every_other_bike() {
        for kind in BikeKind::ALL {
            let seats = if kind == BikeKind::Giant { 6 } else { 2 };
            let free = (0..=MOST_SEATS).filter(|&clients| kind.has_a_free_seat(clients)).count();
            assert_eq!(free, seats, "{kind:?}");
        }
    }

    #[test]
    fn a_full_giant_brakes_as_a_full_taxi_at_worst_and_shakes_its_clients_a_little_more() {
        let giant = BikeKind::Giant;
        assert_eq!((giant.braking(1), giant.patience(1), giant.felt(2.0, 1)), (1.0, 1.0, 2.0));
        assert!(giant.braking(6) < giant.braking(2) && giant.braking(6) >= 0.6);
        assert!(giant.felt(2.0, 6) > giant.felt(2.0, 2) && giant.felt(2.0, 6) < 3.0);
        assert!(giant.patience(6) > BikeKind::Taxi.patience(2), "the seat is long enough");
    }

    #[test]
    fn the_giant_keeps_the_pace_of_a_town_but_starts_slowly_and_turns_wide() {
        let [taxi, giant] =
            [BikeKind::Taxi, BikeKind::Giant].map(|kind| kind.tunes(Handling::PLAYER));
        assert!(giant.top_speed > 1.5 * TOP_SPEED && giant.top_speed < taxi.top_speed);
        assert!(giant.next_speed(0.0, 1.0, STEP) < taxi.next_speed(0.0, 1.0, STEP));
        assert!(giant.next_speed(0.0, 1.0, STEP) > 0.0);
        let turns = |ride: Handling| ride.turn_rate(TOP_SPEED / 3.0, 1.0);
        assert!(turns(giant) < 0.7 * turns(taxi), "{} and {}", turns(giant), turns(taxi));
    }
}
