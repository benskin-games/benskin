//! What the driver knows of the great river where he never was. He saw parts of it from his roads. It goes
//! on from there, so the map shows him the way to the next town.

use crate::country::Reach;

/// From a place where he saw the river, he knows its course for this far, in metres.
const GOES_ON: f32 = 250.0;
/// He saw it on both sides of a part no longer than this: then he knows that it is the same river, and
/// how it runs between them. From one town to the next it is shorter, and past a whole town longer.
const JOINS: f32 = 2_600.0;
/// Each part starts and ends this far inside what he saw, in metres, so that no gap shows.
const OVERLAPS: f32 = 60.0;

/// The parts of this river that he never saw, but knows, when he saw these places of the country.
#[must_use]
pub fn guessed(river: &[Reach], saw: impl Fn((f32, f32)) -> bool) -> Vec<Vec<Reach>> {
    let mut along = 0.0;
    let mut last = river.first().map_or((0.0, 0.0), |reach| reach.at);
    // How far each place is from the spring, and whether he saw it.
    let places: Vec<(f32, bool)> = (river.iter())
        .map(|reach| {
            along += (reach.at.0 - last.0).hypot(reach.at.1 - last.1);
            last = reach.at;
            (along, saw(reach.at))
        })
        .collect();
    // Where each part starts and ends.
    let mut parts: Vec<(f32, f32)> = Vec::new();
    let mut end = 0;
    for hidden in places.chunk_by(|one, next| one.1 == next.1) {
        let start = end;
        end += hidden.len();
        if hidden[0].1 {
            continue;
        }
        let before = start.checked_sub(1).map(|at| places[at].0);
        let after = places.get(end).map(|place| place.0);
        let mut add = |from: f32, to: f32| match parts.last_mut() {
            // He saw only a little between the two: they are one part.
            Some(last) if from <= last.1 => last.1 = to.max(last.1),
            _ => parts.push((from, to)),
        };
        match (before, after) {
            (Some(before), Some(after)) if after - before < JOINS => {
                add(before - OVERLAPS, after + OVERLAPS);
            }
            _ => {
                if let Some(before) = before {
                    add(before - OVERLAPS, before + GOES_ON);
                }
                if let Some(after) = after {
                    add(after - GOES_ON, after + OVERLAPS);
                }
            }
        }
    }
    let part = |(from, to): (f32, f32)| {
        let inside = |(_, place): &(_, &(f32, bool))| (from..=to).contains(&place.0);
        river.iter().zip(&places).filter(inside).map(|(reach, _)| *reach).collect()
    };
    parts.into_iter().map(part).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        country::great_river,
        known::{Known, Seen},
        map::{Area, Map},
        region::Region,
    };

    /// A straight river to the east, with a place every 10 metres.
    fn straight() -> Vec<Reach> {
        (0..=600_u16).map(|at| Reach { at: (f32::from(at) * 10.0, 0.0), half_width: 5.0 }).collect()
    }

    /// Where each part starts and ends.
    fn ends(parts: &[Vec<Reach>]) -> Vec<(f32, f32)> {
        parts.iter().map(|part| (part[0].at.0, part[part.len() - 1].at.0)).collect()
    }

    #[test]
    fn whoever_never_saw_the_river_knows_nothing_of_it() {
        assert!(guessed(&straight(), |_| false).is_empty());
        assert!(guessed(&[], |_| true).is_empty());
    }

    #[test]
    fn it_goes_on_for_a_while_on_both_sides_of_what_he_saw() {
        let parts = guessed(&straight(), |(x, _)| (3_000.0..=3_400.0).contains(&x));
        assert_eq!(ends(&parts), [(2_750.0, 3_060.0), (3_340.0, 3_650.0)]);
    }

    #[test]
    fn it_joins_two_places_only_when_they_are_near() {
        let saw = |to: f32| move |(x, _): (f32, f32)| x <= 1_000.0 || x >= to;
        assert_eq!(ends(&guessed(&straight(), saw(3_000.0))), [(940.0, 3_060.0)]);
        assert_eq!(ends(&guessed(&straight(), saw(4_000.0))).len(), 2);
    }

    #[test]
    fn two_parts_with_little_between_them_are_one() {
        let saw =
            |(x, _): (f32, f32)| x <= 1_000.0 || (2_000.0..=2_080.0).contains(&x) || x >= 3_000.0;
        assert_eq!(ends(&guessed(&straight(), saw)), [(940.0, 3_060.0)]);
    }

    /// What someone saw who rode every street of these maps.
    fn after(regions: &[Region]) -> Vec<(Region, Seen)> {
        let ride = |region: &Region| {
            let (map, mut text) = (Map::of(*region, 21), String::new());
            for street in &map.streets {
                for step in 0..=(street.length() / 40.0) as u16 {
                    let (x, z) = street.point(f32::from(step) * 40.0, 0.0);
                    text += &format!("ridden {} {}\n", x.round(), z.round());
                }
            }
            let whole = map.ground.iter().copied().reduce(Area::with).unwrap();
            (*region, Seen::of(whole, &Known::from_text(&text)))
        };
        regions.iter().map(ride).collect()
    }

    fn parts(seen: &[(Region, Seen)]) -> Vec<Vec<Reach>> {
        let saw = |at| {
            seen.iter().any(|(region, seen)| {
                let (x, z) = region.laid().back(at);
                seen.shows(x, z)
            })
        };
        guessed(&great_river(), saw)
    }

    #[test]
    fn whoever_rode_everywhere_sees_the_river_from_town_to_town() {
        let way = |from: (f32, f32), to: (f32, f32), parts: &[Vec<Reach>]| {
            let near = |at: (f32, f32), end: (f32, f32)| (at.0 - end.0).hypot(at.1 - end.1) < 700.0;
            parts.iter().any(|part| near(part[0].at, from) && near(part[part.len() - 1].at, to))
        };
        let (grand_tchop, fond_brousse) = ((4_050.0, -357.0), (2_800.0, 800.0));
        let (first_road, big_wata) = ((1_265.0, -1_013.0), (676.0, -1_000.0));
        let everything = parts(&after(&Region::ALL));
        assert!(way(grand_tchop, fond_brousse, &everything));
        assert!(way(first_road, big_wata, &everything));
        // It never tells where a village is that he has not found.
        let no_village = parts(&after(&[Region::LargeTown, Region::FirstRoad, Region::MarketTown]));
        assert!(!way(grand_tchop, fond_brousse, &no_village));
        assert!(way(first_road, big_wata, &no_village));
    }
}
