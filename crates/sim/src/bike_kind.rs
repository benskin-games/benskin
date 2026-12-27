//! The kinds of bike that the player rides, and how each of them rides.

use crate::{riding::Handling, slip::DRY, suspension::Springs};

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
}

impl BikeKind {
    /// Every kind of bike.
    pub const ALL: [Self; 3] = [Self::Taxi, Self::Trail, Self::Scooter];

    /// The name of the kind, as the command line and the saved game write it.
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Self::Taxi => "taxi",
            Self::Trail => "trail",
            Self::Scooter => "scooter",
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
        }
    }

    /// How thick grass of this thickness feels to its tyres, from 0 to 1.
    #[must_use]
    pub fn feels_grass(self, thickness: f32) -> f32 {
        match self {
            Self::Taxi => thickness,
            Self::Trail => thickness * TRAIL_FEELS_GRASS,
            Self::Scooter => (thickness * SCOOTER_FEELS_GRASS).min(1.0),
        }
    }

    /// The grip of its tyres on ground that leaves the usual ones this share of theirs.
    #[must_use]
    pub fn bites(self, grip: f32) -> f32 {
        match self {
            Self::Taxi => grip,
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
        let [taxi, trail, _] = BikeKind::ALL.map(|kind| gets_to(in_grass(kind)));
        assert!(trail > 1.2 * taxi, "{trail} against {taxi} m/s in grass");
        let [taxi, trail, _] = BikeKind::ALL.map(|kind| kind.tunes(Handling::PLAYER).top_speed);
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
        let [taxi, trail, _] =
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
}
