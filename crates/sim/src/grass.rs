//! What grass does to a bike: it holds the wheels back, so the road is always the faster way.
//!
//! A *thickness* goes from 0, for ground without grass, to 1, for the highest grass.

use std::sync::Arc;

use crate::{
    forest::Forest,
    grove::Groves,
    map::{Area, Map},
    riding::{self, Handling},
    verge::Verge,
};

/// How thick short grass is at most, next to the highest grass.
const SHORT: f32 = 0.35;
/// Shares that the highest grass leaves of the top speed, of the pull that is left after the ground
/// rubbed, of the sharpest turn, and of the speed of the hands on the handlebar.
const TOP_SPEED: f32 = 0.5;
/// How soon grass takes away what a bike goes faster than the pace of a town: a little is enough.
const NO_RACE: i32 = 4;
const PICKUP: f32 = 0.5;
const TURNS: f32 = 0.7;
const HANDS: f32 = 0.6;
/// How much faster a bike loses speed in it without the throttle, in metres per second squared.
const HOLDS_BACK: f32 = 5.0;

/// All the grass of a map: the short one, the high one between the groves, and what grows between the
/// trees of a forest.
#[derive(Debug, Clone, PartialEq)]
pub struct Grass {
    groves: Arc<Groves>,
    verge: Verge,
    forest: Option<Forest>,
}

impl Grass {
    /// The grass of this map.
    #[must_use]
    pub fn of(map: &Map) -> Self {
        Self { groves: Arc::new(Groves::of(map)), verge: Verge::of(map), forest: Forest::of(map) }
    }

    /// The groves that the high grass belongs to.
    #[must_use]
    pub fn groves(&self) -> &Arc<Groves> {
        &self.groves
    }

    /// The same grass inside `area`, faster to ask: it forgets what is too far to matter there.
    #[must_use]
    pub fn within(&self, area: &Area) -> Self {
        Self {
            groves: Arc::new(self.groves.within(area)),
            verge: self.verge.within(area),
            forest: self.forest.as_ref().map(|it| it.within(area)),
        }
    }

    /// How thick the grass is here, from 0 to 1.
    #[must_use]
    pub fn thickness(&self, x: f32, z: f32) -> f32 {
        let forest = self.forest.as_ref().map_or(0.0, |it| it.undergrowth(x, z));
        self.groves.high_grass(x, z).max(SHORT * self.verge.grass(x, z)).max(forest)
    }
}

impl Handling {
    /// The same bike in grass of this thickness, from 0 to 1. It never stops a bike: even a tired
    /// engine gets out of it.
    #[must_use]
    pub fn through_grass(self, thickness: f32) -> Self {
        let leaves = |share: f32| 1.0 + (share - 1.0) * thickness;
        let town = self.top_speed.min(riding::TOP_SPEED);
        let faster = (self.top_speed - town) * (1.0 - thickness).powi(NO_RACE);
        Self {
            top_speed: town * leaves(TOP_SPEED) + faster,
            turn_rate: self.turn_rate * leaves(TURNS),
            coasting: self.coasting + HOLDS_BACK * thickness,
            ..self.with_pickup(leaves(PICKUP)).with_hands(leaves(HANDS))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        map::{HALF_WIDTH, Hill, Life},
        region::Region,
        riding::RUBS,
        slip::DRY,
    };

    const STEP: f32 = 1.0 / 64.0;

    /// The speed after some seconds at full throttle.
    fn rides(handling: Handling, from: f32, seconds: u16) -> f32 {
        (0..64 * seconds).fold(from, |speed, _| handling.next_speed(speed, 1.0, STEP))
    }

    #[test]
    fn a_road_has_no_grass_and_the_ground_far_from_it_has_high_grass() {
        let map = Map::first(21);
        let grass = Grass::of(&map);
        let mut highest: f32 = 0.0;
        for street in &map.streets {
            for step in 0..(street.length() / 4.0) as u16 {
                let along = f32::from(step) * 4.0;
                for across in [-HALF_WIDTH, 0.0, HALF_WIDTH] {
                    let (x, z) = street.point(along, across);
                    assert_eq!(grass.thickness(x, z), 0.0, "at {x}, {z}");
                }
                let (x, z) = street.point(along, 25.0);
                highest = highest.max(grass.thickness(x, z));
            }
        }
        assert!(highest > 0.9, "{highest}");
    }

    #[test]
    fn a_path_in_the_forest_is_free_and_the_ground_beside_it_is_not() {
        let map = Map::of(Region::ForestVillage, 21);
        let grass = Grass::of(&map);
        let mut thickest: f32 = 0.0;
        for street in map.streets.iter().filter(|it| it.life == Life::Forest) {
            for step in 0..(street.length() / 4.0) as u16 {
                let along = f32::from(step) * 4.0;
                let (x, z) = street.point(along, 0.0);
                assert_eq!(grass.thickness(x, z), 0.0, "at {x}, {z}");
                let (x, z) = street.point(along, 2.5);
                thickest = thickest.max(grass.thickness(x, z));
            }
        }
        assert!(thickest > 0.9, "{thickest}");
    }

    #[test]
    fn ground_without_grass_changes_nothing() {
        assert_eq!(Handling::PLAYER.through_grass(0.0), Handling::PLAYER);
    }

    #[test]
    fn the_thicker_the_grass_the_slower_the_bike() {
        let speeds = [0.0, SHORT, 1.0].map(|it| rides(Handling::PLAYER.through_grass(it), 0.0, 9));
        assert!(speeds.is_sorted_by(|thin, thick| thin > thick), "{speeds:?}");
        assert_eq!(speeds[2], TOP_SPEED * riding::TOP_SPEED);
    }

    #[test]
    fn a_fast_bike_loses_its_speed_in_high_grass_within_two_seconds_and_not_at_once() {
        let grass = Handling::PLAYER.through_grass(1.0);
        assert_eq!(rides(grass, riding::TOP_SPEED, 2), TOP_SPEED * riding::TOP_SPEED);
        let next = grass.next_speed(riding::TOP_SPEED, 1.0, STEP);
        assert!(next > 0.98 * riding::TOP_SPEED, "{next}");
    }

    #[test]
    fn grass_takes_away_nearly_all_that_a_bike_goes_faster_than_a_town() {
        let short = rides(Handling::PLAYER.through_grass(SHORT), 0.0, 60);
        assert!(short < 1.25 * riding::TOP_SPEED, "{short} m/s");
    }

    #[test]
    fn a_turbo_in_high_grass_is_slower_than_the_road() {
        let turbo = Handling::PLAYER.with_turbo().through_grass(1.0);
        assert!(rides(turbo, 0.0, 9) < 0.7 * riding::TOP_SPEED);
    }

    #[test]
    fn a_bike_turns_wider_and_answers_later_in_high_grass() {
        let (road, grass) = (Handling::PLAYER, Handling::PLAYER.through_grass(1.0));
        assert!(grass.turn_rate(6.0, 1.0) < 0.8 * road.turn_rate(6.0, 1.0));
        assert!(grass.next_steer(0.0, 1.0, 0.1) < 0.7 * road.next_steer(0.0, 1.0, 0.1));
    }

    #[test]
    fn a_tired_engine_starts_in_high_grass_on_the_steepest_hill() {
        let steep = Hill::STEEPEST;
        for grip in [DRY, 0.4] {
            let bike = Handling::PLAYER.with_pickup(0.55).through_grass(1.0);
            let bike = bike.uphill(steep).on_ground(grip);
            let left = bike.acceleration - 9.81 * (grip * RUBS + steep);
            assert!(left > 0.3, "{left} m/s² at a grip of {grip}");
        }
    }

    #[test]
    fn a_bike_starts_in_high_grass_on_the_bank_of_a_brook() {
        let steep = 0.3;
        let bike = Handling::PLAYER.through_grass(1.0).uphill(steep);
        let left = bike.acceleration - 9.81 * (RUBS + steep);
        assert!(left > 0.3, "{left} m/s²");
    }
}
