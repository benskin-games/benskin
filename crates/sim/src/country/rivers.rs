//! The great river of the country, from the mountains to the sea. It joins the towns: whoever follows it
//! gets from one to the next.
//!
//! The rivers of the maps are parts of it. Between the maps, only this course says where it runs.

use crate::{
    map::smooth,
    water::course::{bent, with_more_points},
};

/// A place on a river, in metres of [the country](super::Laid).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Reach {
    /// The middle of the water.
    pub at: (f32, f32),
    /// About half the width of the water.
    pub half_width: f32,
}

/// Where it bends, from its spring to its mouth, and about half its width there. Streams on the way make it
/// wider, and it fills one lake.
const GREAT_RIVER: [((f32, f32), f32); 63] = [
    // It rises in the hills in the north-east.
    ((5_620.0, -1_480.0), 1.2),
    // Along the northern edge of Grand Tchop.
    ((5_430.0, -1_384.0), 2.4),
    ((5_228.0, -1_286.0), 2.4),
    ((5_157.0, -1_150.0), 2.4),
    ((5_020.0, -1_081.0), 2.4),
    ((4_868.0, -1_032.0), 2.4),
    ((4_711.0, -989.0), 2.4),
    ((4_617.0, -849.0), 2.4),
    ((4_500.0, -772.0), 2.4),
    ((4_452.0, -623.0), 2.4),
    ((4_309.0, -546.0), 2.4),
    ((4_215.0, -407.0), 2.4),
    ((4_050.0, -357.0), 2.4),
    // Open land.
    ((3_900.0, -230.0), 2.8),
    ((3_860.0, -40.0), 3.2),
    ((3_740.0, 120.0), 3.6),
    ((3_720.0, 330.0), 4.0),
    ((3_610.0, 520.0), 4.5),
    ((3_540.0, 700.0), 5.0),
    // Through the forest of Fond Brousse.
    ((3_380.0, 782.0), 5.0),
    ((3_154.0, 767.0), 5.0),
    ((2_916.0, 813.0), 5.0),
    ((2_687.0, 843.0), 5.0),
    ((2_456.0, 813.0), 5.0),
    ((2_257.0, 842.0), 5.0),
    ((2_133.0, 748.0), 5.0),
    ((2_087.0, 629.0), 5.0),
    ((2_110.0, 468.0), 5.0),
    ((2_159.0, 336.0), 5.0),
    ((2_133.0, 197.0), 5.0),
    ((2_062.0, 60.0), 5.0),
    ((1_978.0, -16.0), 5.0),
    ((1_951.0, -185.0), 5.0),
    ((2_003.0, -368.0), 5.0),
    ((2_126.0, -513.0), 5.0),
    ((2_150.0, -655.0), 5.0),
    // South of the first road, then under it.
    ((2_110.0, -790.0), 5.0),
    // The lake, between the first road and the forest.
    ((1_980.0, -870.0), 40.0),
    ((1_850.0, -890.0), 70.0),
    ((1_710.0, -832.0), 52.0),
    ((1_570.0, -815.0), 32.0),
    ((1_485.0, -848.0), 6.0),
    ((1_430.0, -890.0), 5.0),
    ((1_290.0, -960.0), 5.0),
    ((1_240.0, -1_090.0), 5.0),
    ((1_170.0, -1_240.0), 5.0),
    ((1_020.0, -1_335.0), 5.0),
    ((850.0, -1_345.0), 5.0),
    // From the north through Big Wata.
    ((720.0, -1_270.0), 5.0),
    ((676.0, -1_110.0), 5.0),
    ((676.0, -1_000.0), 5.0),
    ((650.0, -830.0), 5.0),
    ((572.0, -670.0), 5.0),
    ((552.0, -500.0), 5.0),
    ((550.0, -330.0), 5.0),
    ((556.0, -160.0), 5.0),
    ((606.0, -10.0), 5.0),
    ((672.0, 110.0), 5.0),
    ((708.0, 250.0), 5.0),
    ((706.0, 390.0), 5.0),
    // It opens into the sea.
    ((728.0, 520.0), 9.0),
    ((752.0, 630.0), 15.0),
    ((770.0, 790.0), 23.0),
];

/// The great river from its spring to the sea, with a place about every 7 metres.
#[must_use]
pub fn great_river() -> Vec<Reach> {
    let points = GREAT_RIVER.map(|(at, _)| at);
    let line = with_more_points(&bent(&points));
    line.into_iter().map(|at| Reach { at, half_width: half_width(at) }).collect()
}

/// About half its width beside the bend that is nearest to this place, and on the way to the next one.
fn half_width(at: (f32, f32)) -> f32 {
    let away = |other: (f32, f32)| (other.0 - at.0).hypot(other.1 - at.1);
    let on_the_way = |ends: &[((f32, f32), f32)]| {
        let [(from, narrow), (to, wide)] = [ends[0], ends[1]];
        let share = away(from) / (away(from) + away(to));
        // How much longer the way over this place is than the straight one.
        let around = away(from) + away(to) - (to.0 - from.0).hypot(to.1 - from.1);
        (around, narrow + (wide - narrow) * smooth(0.0, 1.0, share))
    };
    let ways = GREAT_RIVER.windows(2).map(on_the_way);
    ways.min_by(|one, other| one.0.total_cmp(&other.0)).map_or(0.0, |it| it.1)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{map::Map, region::Region};

    const SEED: u32 = 21;

    fn away(one: (f32, f32), other: (f32, f32)) -> f32 {
        (one.0 - other.0).hypot(one.1 - other.1)
    }

    /// The lake and the narrower water that leads to it and away from it.
    fn is_at_the_lake(reach: &Reach) -> bool {
        (1_420.0..2_115.0).contains(&reach.at.0) && (-960.0..-785.0).contains(&reach.at.1)
    }

    #[test]
    fn it_bends_gently_and_only_gets_narrower_after_the_lake() {
        let river = great_river();
        for ends in river.windows(2) {
            assert!(away(ends[0].at, ends[1].at) < 12.0, "{ends:?}");
            let is_wider = ends[1].half_width > ends[0].half_width - 0.05;
            assert!(is_wider || ends.iter().any(is_at_the_lake), "{ends:?}");
        }
        for three in river.windows(3) {
            let way = |from: usize| {
                let (from, to) = (three[from].at, three[from + 1].at);
                (to.0 - from.0, to.1 - from.1)
            };
            let ((x, z), (then_x, then_z)) = (way(0), way(1));
            let bend = (x * then_z - z * then_x).atan2(x * then_x + z * then_z);
            assert!(bend.to_degrees().abs() < 25.0, "{bend} at {:?}", three[1]);
        }
    }

    /// Fond Brousse is not here yet: that map still moves.
    #[test]
    fn the_rivers_of_the_maps_are_parts_of_it() {
        let river = great_river();
        for region in [Region::MarketTown, Region::LargeTown] {
            let (map, laid) = (Map::of(region, SEED), region.laid());
            let own = &map.waters.rivers[0];
            let mut along = 0.0;
            while along < own.length() {
                let (x, z) = own.place(along, 0.0).unwrap();
                along += 20.0;
                if !map.has_ground(x, z) {
                    continue;
                }
                let at = laid.out((x, z));
                let nearest = river.iter().map(|it| away(it.at, at)).fold(f32::MAX, f32::min);
                assert!(nearest < 12.0, "{region:?}: {nearest} m from it at {at:?}");
            }
        }
    }

    #[test]
    fn the_lake_fills_open_land_between_the_maps() {
        // The edge of a river is up to this much further from its middle in places.
        const WILD: f32 = 1.36;
        let river = great_river();
        let lake: Vec<_> = river.windows(2).filter(|it| is_at_the_lake(&it[0])).collect();
        let wide = lake.iter().filter(|it| it[0].half_width > 30.0);
        let long: f32 = wide.map(|it| away(it[0].at, it[1].at)).sum();
        assert!((350.0..550.0).contains(&long), "{long} m long");
        // Fond Brousse still moves: its new place starts south of this.
        let forest = -740.0;
        let maps = Region::ALL.into_iter().filter(|it| *it != Region::ForestVillage);
        let maps: Vec<_> = maps.map(|it| Map::of(it, SEED)).collect();
        for ends in lake {
            let (from, to) = (ends[0].at, ends[1].at);
            let share = ends[0].half_width * WILD / away(from, to);
            for side in [-share, share] {
                let (x, z) = (from.0 - (to.1 - from.1) * side, from.1 + (to.0 - from.0) * side);
                assert!(z < forest, "{x} {z}");
                for map in &maps {
                    let (on_x, on_z) = map.region.laid().back((x, z));
                    assert!(!map.has_ground(on_x, on_z), "{:?} at {x} {z}", map.region);
                }
            }
        }
    }

    /// Between the towns it runs over open land, and crosses only the first road, once.
    #[test]
    fn it_crosses_no_other_map_on_its_way() {
        let maps = Region::ALL.map(|region| Map::of(region, SEED));
        let mut crossed: Vec<Region> = Vec::new();
        for Reach { at, .. } in great_river() {
            for map in &maps {
                // That map still moves.
                if map.region == Region::ForestVillage {
                    continue;
                }
                let (x, z) = map.region.laid().back(at);
                if map.has_ground(x, z) && crossed.last() != Some(&map.region) {
                    crossed.push(map.region);
                }
            }
        }
        assert_eq!(crossed, [Region::MarketTown, Region::FirstRoad, Region::LargeTown]);
    }
}
