//! The streets of a town that someone drew: `docs/how-to/draw-a-town.md` says how. Each town has a
//! file in `data/towns`, with one line for each lane.

use serde::Deserialize;

use super::{Point, lane};
use crate::map::{Life, Street};

/// Half the width of a small boardwalk, in metres: two bikes just pass each other.
const BOARDWALK: f32 = 1.25;

/// A town file.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Drawn {
    lanes: Vec<DrawnLane>,
    /// The large power lines, each from its source to its end. All their points are corners of lanes.
    #[serde(default)]
    power: Vec<Vec<Point>>,
    /// The shore of its lake, then the islands in it. The last point of each joins the first one.
    #[serde(default)]
    lake: Vec<Vec<Point>>,
}

/// What a town file says, ready for a map.
#[derive(Debug, Default)]
pub(super) struct Town {
    /// Its lanes, in the order of the file.
    pub(super) lanes: Vec<Vec<Street>>,
    /// Its large power lines, the first ones from the power station.
    pub(super) power: Vec<Vec<Point>>,
    /// The shore of its lake, then the islands in it.
    pub(super) lake: Vec<Vec<Point>>,
}

/// One lane of it.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct DrawnLane {
    /// Where it lies, for whoever reads the file.
    #[serde(rename = "quarter")]
    _quarter: String,
    /// Who lives and works along it.
    life: Life,
    quality: f32,
    /// Whether the others give way to it. Such a street lies at `x` 0.
    #[serde(default)]
    main: bool,
    /// Whether paving stones cover it.
    #[serde(default)]
    paving: bool,
    /// Half the width of a boardwalk, in metres, where it is not [`BOARDWALK`].
    #[serde(default)]
    walk: Option<f32>,
    /// Its corners. Where another lane meets it, both have the same one.
    points: Vec<Point>,
}

/// Reads a town file.
///
/// # Errors
///
/// Returns what is wrong with the file.
pub(super) fn town(file: &str) -> Result<Town, toml::de::Error> {
    let town: Drawn = toml::from_str(file)?;
    let laid = town.lanes.into_iter().map(|it| {
        let mut lane = lane(&it.points, it.quality, it.life);
        for street in &mut lane {
            (street.main, street.paving) = (it.main, it.paving);
            if it.life == Life::Stilts {
                street.half_width = it.walk.unwrap_or(BOARDWALK);
            }
        }
        lane
    });
    Ok(Town { lanes: laid.collect(), power: town.power, lake: town.lake })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_line_of_the_file_is_a_lane() {
        let file = r#"
            lanes = [
              { quarter = "a", life = "old-homes", quality = 0.2, points = [[0.0, 1.0], [5.0, 2.5], [9.0, 9.0]] },
              { quarter = "b", life = "axis", quality = 0.9, main = true, points = [[0.0, 1.0], [0.0, 80.0]] },
            ]
        "#;
        let lanes = town(file).unwrap().lanes;
        let ends = |lane: &[Street]| lane.iter().map(|it| (it.from, it.to)).collect::<Vec<_>>();
        assert_eq!(ends(&lanes[0]), [((0.0, 1.0), (5.0, 2.5)), ((5.0, 2.5), (9.0, 9.0))]);
        assert!(lanes[0].iter().all(|it| it.life == Life::OldHomes && !it.main));
        assert!(lanes[1].iter().all(|it| it.life == Life::Axis && it.main && !it.paving));
    }

    #[test]
    fn a_file_with_an_unknown_life_is_refused() {
        let file = r#"lanes = [{ quarter = "a", life = "moon", quality = 0.2, points = [] }]"#;
        assert!(town(file).is_err());
    }
}
