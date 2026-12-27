//! How loud the water is at a place: a brook that rushes over its stones, a calm river, the sea.

use super::{River, Waters};

/// How far each water is heard from the edge of its bank or of the sea, in metres.
const RUSH_HEARD: f32 = 45.0;
const CALM_HEARD: f32 = 30.0;
const WAVES_HEARD: f32 = 90.0;
/// How loud a wild river is on a dry day, as a share of the same river in a flood.
const RUSH_WHEN_DRY: f32 = 0.7;
/// How wild the calmest river sounds in a flood, from 0 to 1.
const WILD_IN_A_FLOOD: f32 = 0.75;

/// What someone hears of the water around them. Each number goes from 0 for nothing to 1.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Murmur {
    /// Water that rushes.
    pub rush: f32,
    /// A calm river.
    pub calm: f32,
    /// The waves of the sea.
    pub waves: f32,
}

/// How much arrives from so many metres, of a water that is heard this far.
fn near(metres: f32, heard: f32) -> f32 {
    (1.0 - metres.max(0.0) / heard).max(0.0).powf(1.5)
}

impl River {
    /// How loud it is so many metres from its bank, when the rivers are as full as `flood` says.
    fn murmur(&self, metres: f32, flood: f32) -> Murmur {
        let wild = self.wild();
        let wild = wild + (1.0 - wild) * WILD_IN_A_FLOOD * flood;
        let strong = RUSH_WHEN_DRY + (1.0 - RUSH_WHEN_DRY) * flood;
        Murmur {
            rush: near(metres, RUSH_HEARD) * wild * strong,
            calm: near(metres, CALM_HEARD) * (1.0 - wild),
            waves: 0.0,
        }
    }
}

impl Waters {
    /// What someone at a place hears of the rivers and of the sea, when the rivers are this full:
    /// `flood` goes from 0 to 1. The loudest water of each kind hides the others.
    #[must_use]
    pub fn murmur(&self, x: f32, z: f32, flood: f32) -> Murmur {
        let waves = near(-self.out_at_sea(x, z), WAVES_HEARD);
        let rivers =
            self.rivers.iter().map(|river| river.murmur(river.course.distance(x, z), flood));
        // Small waves against the posts and the shore.
        let calm = near(-self.out_on_the_lake(x, z), CALM_HEARD);
        rivers.fold(Murmur { waves, calm, ..Murmur::default() }, |all, one| Murmur {
            rush: all.rush.max(one.rush),
            calm: all.calm.max(one.calm),
            ..all
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A river along `x` = 0, this deep, and a sea in the south.
    fn waters(depth: f32) -> Waters {
        let river = River::through(&[(0.0, -300.0), (0.0, 400.0)], 3.0, depth, 4.0);
        Waters::new(vec![river], &[(-500.0, 300.0), (500.0, 300.0)])
    }

    #[test]
    fn a_shallow_river_rushes_and_a_deep_one_is_calm() {
        let (brook, deep) = (waters(0.4).murmur(0.0, 0.0, 0.0), waters(3.0).murmur(0.0, 0.0, 0.0));
        assert_eq!(brook, Murmur { rush: RUSH_WHEN_DRY, ..Murmur::default() });
        assert_eq!(deep, Murmur { calm: 1.0, ..Murmur::default() });
    }

    #[test]
    fn every_river_rushes_more_in_a_flood() {
        for depth in [0.4, 1.5, 3.0] {
            let waters = waters(depth);
            let (dry, full) = (waters.murmur(10.0, 0.0, 0.0), waters.murmur(10.0, 0.0, 1.0));
            assert!(full.rush > dry.rush && full.calm <= dry.calm, "{depth}: {dry:?} {full:?}");
        }
    }

    #[test]
    fn water_is_softer_further_away_and_then_silent() {
        let waters = waters(1.5);
        let at = |x: f32| waters.murmur(x, 0.0, 0.0);
        for (one, next) in [(5.0, 15.0), (15.0, 25.0)] {
            assert!(at(one).rush > at(next).rush && at(one).calm > at(next).calm, "{one}");
        }
        assert_eq!(at(100.0), Murmur::default());
    }

    #[test]
    fn the_waves_are_heard_on_the_beach_and_not_in_town() {
        let waters = waters(3.0);
        let waves = |z: f32| waters.murmur(200.0, z, 0.0).waves;
        assert_eq!(waves(310.0), 1.0);
        assert!((0.1..0.9).contains(&waves(270.0)), "{}", waves(270.0));
        assert_eq!(waves(150.0), 0.0);
    }

    #[test]
    fn a_map_without_water_is_silent() {
        assert_eq!(Waters::default().murmur(0.0, 0.0, 1.0), Murmur::default());
    }
}
