//! The lake of the first road, and the ground around it.

use super::*;
use crate::region::Region;

/// A lake is much wider than a river, so its shore is where a gap would open first.
#[test]
fn no_gap_opens_in_the_ground_around_the_lake() {
    let map = Map::of(Region::FirstRoad, 21);
    let waters = &map.waters;
    for square in waters.squares() {
        let mut covered = 0.0;
        for cell in waters.cells(square) {
            covered += size(&cell);
            let count = cell.corners.len() as f32;
            let [x, height, z]: [f32; 3] =
                std::array::from_fn(|at| cell.corners.iter().map(|it| it[at]).sum::<f32>() / count);
            let asked = waters.bed(x, z);
            assert!((asked - height).abs() < 0.2, "{asked} and {height} at {x}, {z}");
        }
        assert!((covered - 400.0).abs() < 0.05, "{covered} m² in {square:?}");
    }
    for area in map.ground.iter().flat_map(Area::squares) {
        if waters.squares().contains(&area) {
            continue;
        }
        let ((west, north), (east, south)) = (area.low, area.high);
        for step in 0..=80_u8 {
            let on = f32::from(step) / 4.0;
            let border =
                [(west + on, north), (west + on, south), (west, north + on), (east, north + on)];
            for (x, z) in border {
                assert_eq!(waters.bed(x, z), 0.0, "{x}, {z}: the water does not cut {area:?}");
            }
        }
    }
}
