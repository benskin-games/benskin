//! How well anyone holds on to wet ground: wheels, feet and hooves. Free of any engine.
//!
//! A *grip* is the share of the dry grip that is left at a place, from 0 to 1. Everyone reads the
//! same one, so rain is fair. `docs/reference/soils.md` says which numbers someone measured.

use crate::{
    hazard::{slide, wetness_in_a_hole},
    relief::{Relief, Surface},
    soil::{Soil, Soils},
};

/// The grip of dry ground, whatever it is made of.
pub const DRY: f32 = 1.0;
/// The grip of soaked asphalt.
const SOAKED_ASPHALT: f32 = 0.7;
/// The grip of soaked paving stones.
const SOAKED_PAVING: f32 = 0.6;
/// How fast sideways speed dies away on ground that is neither dry nor very slippery, per second.
const HOLDS: f32 = 8.5;
/// What a bike never slides against, in metres per second squared: a slope across the road moves
/// nobody who stands on it.
const STICKS: f32 = 2.0;
/// Share of the lost grip by which anyone on foot slows down.
const CAREFUL: f32 = 0.45;

impl Soil {
    /// The grip that is left once the rain has soaked it. Clay turns to soap, gravel still bites,
    /// and sand packs.
    #[must_use]
    pub fn soaked_grip(self) -> f32 {
        match self {
            Self::Laterite => 0.52,
            Self::RedClay => 0.42,
            Self::ValleyClay => 0.4,
            Self::CoastSand => 0.8,
            Self::Volcanic | Self::BlackEarth => 0.65,
            Self::PaleSand => 0.9,
            Self::CrackedClay => 0.45,
        }
    }

    /// The grip that is left on a street this wet, from 0 to 1. Ground that drinks the rain gets
    /// slippery later, and is dry again sooner.
    #[must_use]
    pub fn grip(self, wetness: f32) -> f32 {
        left(self.soaked_grip(), wetness_in_a_hole(wetness, self.drinks()))
    }
}

/// The grip that is left at `x`, `z` on a street this wet, from 0 to 1.
#[must_use]
pub fn grip(relief: &Relief, soils: &Soils, wetness: f32, (x, z): (f32, f32)) -> f32 {
    if wetness <= 0.0 {
        return DRY;
    }
    match relief.surface(x, z) {
        Surface::Asphalt => left(SOAKED_ASPHALT, wetness),
        Surface::Paving => left(SOAKED_PAVING, wetness),
        Surface::Dust | Surface::RedEarth | Surface::WetEarth => {
            soils.mix(x, z, |soil| soil.grip(wetness))
        }
    }
}

fn left(soaked: f32, wetness: f32) -> f32 {
    DRY + (soaked - DRY) * wetness.clamp(0.0, 1.0)
}

/// Share of their usual speed at which a driver goes: at this speed, they still stop within the
/// same distance.
#[must_use]
pub fn careful_pace(grip: f32) -> f32 {
    grip.max(0.0).sqrt()
}

/// Share of their usual speed at which anyone walks or runs, on two feet or four.
#[must_use]
pub fn on_foot(grip: f32) -> f32 {
    1.0 - CAREFUL * (1.0 - grip)
}

/// Sideways speed that is left to a bike after some `seconds`. Dry ground stops it at once.
#[must_use]
pub fn sideways(speed: f32, grip: f32, in_a_puddle: bool, seconds: f32) -> f32 {
    let on_the_ground = if grip < DRY {
        let dying = (-HOLDS * grip * grip / (DRY - grip) * seconds).exp();
        (speed.abs() * dying - STICKS * grip * seconds).max(0.0).copysign(speed)
    } else {
        0.0
    };
    let on_the_water = if in_a_puddle { slide(speed, seconds) } else { 0.0 };
    if on_the_water.abs() > on_the_ground.abs() { on_the_water } else { on_the_ground }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        checkpoint::{REACH, WATCHED},
        map::Map,
        pair,
        riding::{Handling, TOP_SPEED},
    };

    const STEP: f32 = 1.0 / 64.0;

    fn soaked() -> impl Iterator<Item = f32> {
        Soil::ALL.into_iter().map(Soil::soaked_grip).chain([SOAKED_ASPHALT, SOAKED_PAVING])
    }

    /// How far a bike rolls from its top speed until the brakes stop it.
    fn stops_in(ride: Handling) -> f32 {
        let (mut speed, mut metres) = (TOP_SPEED, 0.0);
        while speed > 0.0 {
            speed = ride.next_speed(speed, -1.0, STEP).max(0.0);
            metres += speed * STEP;
        }
        metres
    }

    /// The sideways speed of a bike that turns as sharply as it can at top speed.
    fn slides_at(grip: f32) -> f32 {
        let turns = Handling::PLAYER.on_ground(grip).turn_rate(TOP_SPEED, 1.0);
        (0..256).fold(0.0, |speed, _| sideways(speed + turns * TOP_SPEED * STEP, grip, false, STEP))
    }

    #[test]
    fn dry_ground_changes_nothing() {
        for soil in Soil::ALL {
            assert_eq!(soil.grip(0.0), DRY);
        }
        assert_eq!(Handling::PLAYER.on_ground(DRY), Handling::PLAYER);
        assert_eq!((careful_pace(DRY), on_foot(DRY)), (1.0, 1.0));
        assert_eq!(sideways(3.0, DRY, false, STEP), 0.0);
    }

    #[test]
    fn rain_takes_most_grip_from_clay_then_laterite_then_paving_then_asphalt_and_least_from_sand() {
        let grips = [
            Soil::ValleyClay.soaked_grip(),
            Soil::RedClay.soaked_grip(),
            Soil::Laterite.soaked_grip(),
            SOAKED_PAVING,
            SOAKED_ASPHALT,
            Soil::PaleSand.soaked_grip(),
        ];
        assert!(grips.is_sorted_by(|worse, better| worse < better), "{grips:?}");
    }

    #[test]
    fn the_grip_comes_back_little_by_little_as_the_ground_dries_and_first_on_sand() {
        for soil in Soil::ALL {
            let drying = [1.0, 0.7, 0.4, 0.1, 0.0].map(|wet| soil.grip(wet));
            assert!(drying.is_sorted_by(|wet, dry| wet < dry), "{soil:?}: {drying:?}");
        }
        let back = |soil: Soil| (soil.grip(0.5) - soil.soaked_grip()) / (DRY - soil.soaked_grip());
        assert!(back(Soil::PaleSand) > back(Soil::Laterite));
        assert!(back(Soil::Laterite) > back(Soil::ValleyClay));
    }

    #[test]
    fn a_street_has_the_grip_of_its_asphalt_and_of_the_earth_beside_it() {
        let map = Map::first(21);
        let (relief, soils) = (Relief::of(&map), map.soils());
        let mut seen = [false; 2];
        for along in -80..80i16 {
            let at = (0.5, f32::from(along) * 5.0);
            let is_asphalt = relief.surface(at.0, at.1) == Surface::Asphalt;
            seen[usize::from(is_asphalt)] = true;
            let here = grip(&relief, &soils, 1.0, at);
            assert_eq!(is_asphalt, here == SOAKED_ASPHALT, "{here} at {at:?}");
            assert_eq!(grip(&relief, &soils, 0.0, at), DRY);
        }
        assert_eq!(seen, [true; 2]);
    }

    #[test]
    fn a_bike_needs_clearly_more_room_to_stop_in_the_wet() {
        let dry = stops_in(Handling::PLAYER);
        let wet = |grip| stops_in(Handling::PLAYER.on_ground(grip)) / dry;
        assert!(wet(SOAKED_ASPHALT) > 1.3, "{}", wet(SOAKED_ASPHALT));
        assert!(wet(Soil::Laterite.soaked_grip()) > 1.8);
    }

    #[test]
    fn a_driver_still_stops_before_a_police_check_on_the_worst_ground() {
        for grip in soaked() {
            for clients in [1, 2] {
                let ride = Handling::PLAYER.on_ground(grip).with_braking(pair::braking(clients));
                let metres = stops_in(ride);
                // They may stop at the line. This leaves them half a second to choose.
                assert!(metres < WATCHED - 0.5 * TOP_SPEED, "{metres} m with {clients} at {grip}");
            }
            assert!(stops_in(Handling::PLAYER.on_ground(grip)) < WATCHED - REACH);
        }
    }

    #[test]
    fn a_bike_slides_out_of_a_fast_turn_more_on_clay_than_on_asphalt_and_never_away() {
        let [asphalt, laterite, clay] =
            [SOAKED_ASPHALT, Soil::Laterite.soaked_grip(), Soil::ValleyClay.soaked_grip()]
                .map(slides_at);
        assert!(asphalt > 0.4 && laterite > 1.5 * asphalt && clay > laterite);
        assert!(clay < 0.2 * TOP_SPEED, "{clay}");
    }

    #[test]
    fn a_slope_across_the_road_moves_no_bike_that_stands() {
        const STEEP: f32 = 0.08;
        for grip in soaked() {
            let speed = (0..640)
                .fold(0.0, |speed, _| sideways(speed + 9.81 * STEEP * STEP, grip, false, STEP));
            assert!(speed < 1e-6, "{speed} m/s at {grip}");
        }
    }

    #[test]
    fn a_puddle_never_holds_a_bike_better_than_the_ground_around_it() {
        for grip in soaked().chain([DRY]) {
            assert!(sideways(3.0, grip, true, STEP) >= sideways(3.0, grip, false, STEP));
            assert!(sideways(-3.0, grip, true, STEP) <= sideways(-3.0, grip, false, STEP));
        }
    }

    #[test]
    fn who_goes_slower_in_the_rain_stops_as_soon_as_on_a_dry_day() {
        for grip in soaked() {
            let speed = careful_pace(grip) * TOP_SPEED;
            let room = |speed: f32, braking: f32| speed * speed / (2.0 * braking);
            assert!((room(speed, 6.0 * grip) - room(TOP_SPEED, 6.0)).abs() < 1e-3);
            assert!((0.7..1.0).contains(&on_foot(grip)));
        }
    }
}
