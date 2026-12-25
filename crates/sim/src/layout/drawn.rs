//! The streets of a town that someone drew: `docs/how-to/draw-a-town.md` says how. Each town has a
//! file in `data/towns`, with one line for each lane.

use serde::Deserialize;

use super::{Point, lane};
use crate::map::{Life, Street};

/// A town file.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Drawn {
    lanes: Vec<DrawnLane>,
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
    /// Its corners. Where another lane meets it, both have the same one.
    points: Vec<Point>,
}

/// The lanes of a town file, in its order.
///
/// # Errors
///
/// Returns what is wrong with the file.
pub(super) fn lanes(file: &str) -> Result<Vec<Vec<Street>>, toml::de::Error> {
    let town: Drawn = toml::from_str(file)?;
    let laid = town.lanes.into_iter().map(|it| {
        let mut lane = lane(&it.points, it.quality, it.life);
        for street in &mut lane {
            (street.main, street.paving) = (it.main, it.paving);
        }
        lane
    });
    Ok(laid.collect())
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
        let lanes = lanes(file).unwrap();
        let ends = |lane: &[Street]| lane.iter().map(|it| (it.from, it.to)).collect::<Vec<_>>();
        assert_eq!(ends(&lanes[0]), [((0.0, 1.0), (5.0, 2.5)), ((5.0, 2.5), (9.0, 9.0))]);
        assert!(lanes[0].iter().all(|it| it.life == Life::OldHomes && !it.main));
        assert!(lanes[1].iter().all(|it| it.life == Life::Axis && it.main && !it.paving));
    }

    #[test]
    fn a_file_with_an_unknown_life_is_refused() {
        let file = r#"lanes = [{ quarter = "a", life = "moon", quality = 0.2, points = [] }]"#;
        assert!(lanes(file).is_err());
    }

    /// The game goes on without the streets of a file that it cannot read, so it must be able to.
    #[test]
    fn every_town_file_is_valid() {
        let file = include_str!("../../../../data/towns/large-town.toml");
        assert!(lanes(file).is_ok_and(|lanes| lanes.len() > 300));
    }
}
