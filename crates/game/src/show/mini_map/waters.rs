//! The rivers, the sea and the lake on the map.

use benskin_sim::{
    country::Reach,
    map::{Area, Lot, Map},
    water::DeckKind,
};
use bevy::math::Vec2;

use super::paper::{Paint, Sheet};

/// `sky`, dark like the rest of the map.
const WATER: Paint = [0x2a, 0x4c, 0x5e];
/// `laterite_dust`, paler: the sand of the beach.
const BEACH: Paint = [0x6b, 0x5d, 0x48];
/// How wide the beach is, in metres.
const SAND: f32 = 9.0;
/// Planks over the lake: paler than the ground, darker than a road.
const PLANKS: Paint = [0x4a, 0x47, 0x40];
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
            let half = ((wide[0].0 + wide[0].1 + wide[1].0 + wide[1].1) / 4.0).max(THINNEST);
            let ((x, z), (to_x, to_z)) = (ends[0], ends[1]);
            let long = (to_x - x).hypot(to_z - z).max(f32::MIN_POSITIVE);
            let ahead = ((to_x - x) / long, (to_z - z) / long);
            let middle = (f32::midpoint(x, to_x), f32::midpoint(z, to_z));
            // A little longer, so that a bend has no gap.
            let part = Lot::around(middle, (long / 2.0 + half / 3.0, half), ahead);
            sheet.fill_lot(&part, paint(WATER));
        }
    }
    let starts = waters.shore().iter().map(|point| point.1).fold(f32::MAX, f32::min);
    let coast = Area { low: (f32::MIN, starts - SAND), high: (f32::MAX, f32::MAX) };
    if !waters.shore().is_empty() {
        sheet.fill_where(&coast, |x, z| waters.out_at_sea(x, z) + SAND, paint(BEACH));
        sheet.fill_where(&coast, |x, z| waters.out_at_sea(x, z), paint(WATER));
    }
    let shore = waters.lake_shores().first().into_iter().flatten();
    let shore = shore.map(|&at| Area { low: at, high: at }).reduce(Area::with);
    if let Some(lake) = shore {
        sheet.fill_where(&lake, |x, z| waters.out_on_the_lake(x, z), paint(WATER));
    }
    for deck in waters.decks().iter().filter(|it| it.kind == DeckKind::Yard) {
        sheet.fill_lot(&deck.area, paint(PLANKS));
    }
}

/// Paints a part of the river of the country. Each place joins the next one with a round end, so that a
/// lake has smooth shores, also in a bend.
pub(super) fn draw_river<const N: usize>(
    sheet: &mut Sheet<N>,
    river: &[Reach],
    paint: impl Fn(Paint) -> [u8; N],
) {
    /// The edge of the water is this soft, in metres.
    const SOFT: f32 = 2.0;
    for ends in river.windows(2) {
        let [from, to] = [ends[0].at, ends[1].at].map(Vec2::from);
        let half = f32::midpoint(ends[0].half_width, ends[1].half_width).max(THINNEST_FAR);
        let around = |at| Area::around(at, (half + SOFT, half + SOFT));
        let way = to - from;
        let inside = |x, z| {
            let at = Vec2::new(x, z) - from;
            let along = at.dot(way) / way.length_squared().max(f32::MIN_POSITIVE);
            (half - at.distance(way * along.clamp(0.0, 1.0))) / SOFT + 0.5
        };
        sheet.fill_where(&around(ends[0].at).with(around(ends[1].at)), inside, paint(WATER));
    }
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

    #[test]
    fn a_lake_on_the_river_has_water_from_shore_to_shore() {
        let widths = [5.0, 40.0, 70.0, 70.0, 40.0, 5.0];
        // It bends in the middle.
        let bends = [0.0, 0.0, 0.0, 6.0, 12.0, 18.0];
        let place = |step: usize| (100.0 + step as f32 * 10.0, 100.0 + bends[step]);
        let river: Vec<_> =
            (0..6).map(|step| Reach { at: place(step), half_width: widths[step] }).collect();
        let area = Area { low: (0.0, 0.0), high: (250.0, 250.0) };
        let mut sheet = Sheet::new(&area, 0.5, [0; 3]);
        draw_river(&mut sheet, &river, |paint| paint);
        for off in -34..=34_i8 {
            let z = 103.0 + f32::from(off) * 2.0;
            assert_eq!(sheet.at(125.0, z), WATER, "{z}");
        }
        assert_eq!(sheet.at(125.0, 185.0), [0; 3], "land");
    }
}
