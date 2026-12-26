use super::{super::BuildingKind, *};
use crate::region::Region;

fn after(nights: u32, seed: u64) -> Map {
    Map::first(21).after(Days { nights, seed })
}

fn mean(map: &Map) -> f32 {
    map.streets.iter().map(|it| it.quality).sum::<f32>() / map.streets.len() as f32
}

#[test]
fn a_town_is_as_it_was_drawn_until_the_first_night() {
    let drawn = Map::first(21);
    let now = after(0, 0);
    assert_eq!(now, drawn);
    assert_eq!(now.buildings(), drawn.buildings());
}

#[test]
fn after_a_week_some_roads_are_better_and_others_are_worse() {
    let drawn = Map::first(21);
    for seed in 1..=5 {
        let now = after(7, seed);
        let by = |least: f32| {
            let pairs = drawn.streets.iter().zip(&now.streets);
            pairs.filter(move |(old, new)| {
                (new.quality - old.quality) * least.signum() > least.abs()
            })
        };
        let (better, worse, all) = (by(0.2).count(), by(-0.1).count(), drawn.streets.len());
        eprintln!(
            "seed {seed}: {better} better, {worse} worse of {all}, mean {} -> {}",
            mean(&drawn),
            mean(&now)
        );
        assert!(better * 12 > all && worse * 12 > all, "{better} and {worse} of {all}");
    }
}

#[test]
fn the_parts_of_one_lane_change_together() {
    let (drawn, now) = (Map::first(21), after(9, 3));
    for (one, other) in now.streets.iter().zip(&drawn.streets) {
        for (part, before) in now.streets.iter().zip(&drawn.streets) {
            if part.lane == one.lane && before.quality == other.quality && before.main == other.main
            {
                assert!((part.quality - one.quality).abs() < 1e-6, "{part:?}");
            }
        }
    }
}

#[test]
fn a_town_never_becomes_all_mud_or_all_asphalt() {
    let drawn = mean(&Map::first(21));
    for nights in [50, 100, 200, 400] {
        let now = mean(&after(nights, 8));
        assert!((now - drawn).abs() < 0.12, "{now} after {nights} nights, {drawn} before");
    }
}

#[test]
fn each_night_goes_on_from_the_one_before() {
    for nights in 1..30 {
        let (before, now) = (after(nights, 4), after(nights + 1, 4));
        for (old, new) in before.streets.iter().zip(&now.streets) {
            assert!(new.quality - old.quality > -0.1, "{old:?} {new:?}");
        }
        let kept = now.buildings().iter().filter(|it| before.buildings().contains(it)).count();
        assert!(kept * 100 > now.buildings().len() * 93, "{kept} kept after {nights} nights");
    }
}

#[test]
fn after_a_week_some_buildings_are_better_and_others_are_worse() {
    let drawn = Map::first(21).buildings();
    let now = after(7, 2).buildings();
    let of = |list: &[Building], kind| list.iter().filter(|it| it.kind == kind).count();
    for kind in BuildingKind::ALL {
        let (before, after) = (of(&drawn, kind), of(&now, kind));
        if before != after {
            eprintln!("{kind:?}: {before} -> {after}");
        }
    }
    let new = now.iter().filter(|it| !drawn.contains(it)).count();
    eprintln!("{new} new of {}", now.len());
    assert!(new * 100 > now.len() * 4, "{new} of {}", now.len());
}

/// The same rule as for a town that nothing changed.
#[test]
fn no_bike_gets_caught_beside_a_building_that_changed() {
    let drawn = Map::first(21).buildings();
    for (nights, seed) in [(7, 1), (40, 2)] {
        let now = after(nights, seed).buildings();
        let is_new = |it: &&Building| {
            it.kind.has_neighbours() && !drawn.iter().any(|old| old.area == it.area)
        };
        let mut new = 0;
        for one in now.iter().filter(is_new) {
            new += 1;
            for other in now.iter().filter(|it| it.area != one.area) {
                let reach = super::super::PASSAGE - 0.1;
                let is_near = one.area.grown(reach).overlaps(other.area)
                    && other.area.grown(reach).overlaps(one.area);
                let is_against = one.area.grown(0.75).overlaps(other.area);
                assert!(!is_near || is_against, "{one:?} {other:?}");
                assert!(!one.area.overlaps(other.area), "{one:?} {other:?}");
            }
        }
        assert!(new > 100, "{new} buildings of another size");
    }
}

#[test]
fn every_map_can_change() {
    for region in Region::ALL {
        let map = Map::of(region, 21);
        let now = map.clone().after(Days { nights: 30, seed: 5 });
        assert_eq!(map.streets.len(), now.streets.len(), "{region:?}");
        assert!(!now.buildings().is_empty() || map.buildings().is_empty(), "{region:?}");
    }
}
