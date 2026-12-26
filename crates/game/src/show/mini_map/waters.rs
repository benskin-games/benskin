//! The rivers and the sea on the map.

use benskin_sim::{
    country::Reach,
    map::{Area, Lot, Map},
};

use super::paper::{Paint, Sheet};

/// `sky`, dark like the rest of the map.
const WATER: Paint = [0x2a, 0x4c, 0x5e];
/// `laterite_dust`, paler: the sand of the beach.
const BEACH: Paint = [0x6b, 0x5d, 0x48];
/// How wide the beach is, in metres.
const SAND: f32 = 9.0;
/// A brook is drawn at least this far to each side, in metres: a thinner line is hard to see.
const THINNEST: f32 = 1.4;
/// So is the great river between the maps, which the driver sees from very far.
const THINNEST_FAR: f32 = 9.0;

/// Paints the water over the ground. The roads come later, so a bridge is a road over a river.
pub(super) fn draw<const N: usize>(
    sheet: &mut Sheet<N>,
    map: &Map,
    paint: impl Fn(Paint) -> [u8; N],
) {
    let waters = &map.waters;
    for river in &waters.rivers {
        let edges = river.edges();
        for (ends, wide) in river.points().windows(2).zip(edges.windows(2)) {
            let half = (wide[0].0 + wide[0].1 + wide[1].0 + wide[1].1) / 4.0;
            part(sheet, (ends[0], ends[1]), half, paint(WATER));
        }
    }
    let starts = waters.shore().iter().map(|point| point.1).fold(f32::MAX, f32::min);
    let coast = Area { low: (f32::MIN, starts - SAND), high: (f32::MAX, f32::MAX) };
    if !waters.shore().is_empty() {
        sheet.fill_where(&coast, |x, z| waters.out_at_sea(x, z) + SAND, paint(BEACH));
        sheet.fill_where(&coast, |x, z| waters.out_at_sea(x, z), paint(WATER));
    }
}

/// Paints a part of the river of the country.
pub(super) fn draw_river<const N: usize>(
    sheet: &mut Sheet<N>,
    river: &[Reach],
    paint: impl Fn(Paint) -> [u8; N],
) {
    for ends in river.windows(2) {
        let half = f32::midpoint(ends[0].half_width, ends[1].half_width).max(THINNEST_FAR);
        part(sheet, (ends[0].at, ends[1].at), half, paint(WATER));
    }
}

/// The water between two places of a river.
fn part<const N: usize>(
    sheet: &mut Sheet<N>,
    ((x, z), (to_x, to_z)): ((f32, f32), (f32, f32)),
    half: f32,
    paint: [u8; N],
) {
    let half = half.max(THINNEST);
    let long = (to_x - x).hypot(to_z - z).max(f32::MIN_POSITIVE);
    let ahead = ((to_x - x) / long, (to_z - z) / long);
    let middle = (f32::midpoint(x, to_x), f32::midpoint(z, to_z));
    // A little longer, so that a bend has no gap.
    sheet.fill_lot(&Lot::around(middle, (long / 2.0 + half / 3.0, half), ahead), paint);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_sea_and_the_rivers_are_on_the_map() {
        let map = Map::first(1);
        let area = Area { low: (-700.0, 600.0), high: (0.0, 760.0) };
        let mut sheet = Sheet::new(&area, 1.0, [0; 3]);
        draw(&mut sheet, &map, |paint| paint);
        assert_eq!(sheet.at(-600.0, 750.0), WATER, "the sea");
        assert_eq!(sheet.at(-600.0, 640.0), [0; 3], "land");
        let rivers = map.waters.rivers.iter().flat_map(|river| river.points());
        let mut in_the_picture = rivers.filter(|point| area.contains(point.0, point.1));
        let mouth = in_the_picture.next().copied().unwrap_or_default();
        assert_eq!(sheet.at(mouth.0, mouth.1), WATER, "a river");
    }
}
