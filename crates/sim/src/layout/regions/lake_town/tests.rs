use super::*;
use crate::{
    map::{Life, Map},
    relief::Relief,
    townsfolk::{Haunt, HauntKind, Haunts},
    water::{Bridge, DeckKind, WADED},
    way_home::Ways,
};

fn town() -> Map {
    Map::of(Region::LakeTown, 21)
}

#[test]
fn the_file_of_the_streets_is_valid() {
    let town = drawn::town(STREETS).unwrap();
    assert!(town.lanes.len() > 150 && town.lake.len() == 2);
}

#[test]
fn most_people_live_over_the_water() {
    let map = town();
    let buildings = map.buildings();
    let wet = buildings.iter().filter(|it| {
        let (x, z) = it.area.middle();
        map.waters.depth(x, z) > 0.0
    });
    let wet = wet.count();
    println!("{wet} of {} buildings are over the water", buildings.len());
    assert!(wet > 350 && wet * 2 > buildings.len());
}

#[test]
fn a_rider_never_leaves_the_planks_on_a_boardwalk() {
    let map = town();
    let relief = Relief::of(&map);
    for street in map.streets.iter().filter(|it| it.life == Life::Stilts) {
        for step in 0..=street.length() as u16 {
            for across in [-0.9, 0.0, 0.9] {
                let (x, z) = street.point(f32::from(step).min(street.length()), across);
                if map.waters.bed(x, z) > -0.03 {
                    continue;
                }
                let height = relief.height(x, z);
                assert_eq!(height, Bridge::HEIGHT, "at {x}, {z}");
            }
        }
    }
}

#[test]
fn who_leaves_a_boardwalk_between_two_houses_falls_into_deep_water() {
    let map = town();
    let walks = map.streets.iter().filter(|it| it.life == Life::Stilts);
    let beside = walks.flat_map(|street| {
        let steps = (street.length() / 2.0) as u16;
        (0..steps).flat_map(move |step| {
            [-1.0, 1.0]
                .map(|side| street.point(2.0 * f32::from(step), side * (street.half_width + 1.0)))
        })
    });
    let (mut all, mut deep) = (0, 0);
    for (x, z) in beside {
        all += 1;
        deep += usize::from(map.waters.depth(x, z) > WADED && !map.waters.is_built_over(x, z));
    }
    let share = deep as f32 / all as f32;
    assert!((0.15..0.6).contains(&share), "{share} of the edges are open");
}

#[test]
fn each_house_over_the_water_stands_on_its_planks() {
    let map = town();
    for house in map.buildings() {
        let is_dry =
            |&(x, z): &Point| map.waters.bed(x, z) == 0.0 || map.waters.has_a_deck_at(x, z);
        assert!(house.area.corners().iter().all(is_dry), "{house:?}");
    }
    let yards = map.waters.decks().iter().filter(|it| it.kind == DeckKind::Yard).count();
    assert!(yards > 350, "{yards}");
}

#[test]
fn the_boards_cover_every_deck_once() {
    let map = town();
    let boards = map.waters.boards();
    let size = |corners: &[Point]| -> f32 {
        corners[1..]
            .windows(2)
            .map(|it| {
                let (one, other) = (
                    (it[0].0 - corners[0].0, it[0].1 - corners[0].1),
                    (it[1].0 - corners[0].0, it[1].1 - corners[0].1),
                );
                (one.1 * other.0 - one.0 * other.1) / 2.0
            })
            .sum()
    };
    let sum: f32 = boards.iter().map(|it| size(&it.corners)).sum();
    // The same area, counted in small squares.
    let (mut squares, step) = (0_u32, 0.5);
    for row in 0..1_720_u16 {
        for column in 0..2_200_u16 {
            let (x, z) = (f32::from(column) * step - 549.8, f32::from(row) * step - 239.8);
            squares += u32::from(map.waters.has_a_deck_at(x, z));
        }
    }
    let counted = squares as f32 * step * step;
    println!("{} boards, {} edges, {sum} m²", boards.len(), map.waters.deck_edges().len());
    assert!((sum / counted - 1.0).abs() < 0.01, "{sum} and {counted}");
    let (edges, mut covered) = (map.waters.deck_edges(), 0);
    for edge in &edges {
        let middle = (f32::midpoint(edge.from.0, edge.to.0), f32::midpoint(edge.from.1, edge.to.1));
        let at = |by: f32| (middle.0 + by * edge.out.0, middle.1 + by * edge.out.1);
        let ((in_x, in_z), (out_x, out_z)) = (at(-0.02), at(0.02));
        assert!(map.waters.has_a_deck_at(in_x, in_z), "{edge:?}");
        // Two decks can lie a few millimetres apart.
        covered += usize::from(map.waters.has_a_deck_at(out_x, out_z));
    }
    assert!(covered * 100 < edges.len(), "{covered} edges are inside");
}

#[test]
fn the_wide_street_is_on_firm_land() {
    let map = town();
    let relief = Relief::of(&map);
    for z in -240..=40_i16 {
        assert_eq!(map.waters.bed(0.0, f32::from(z)), 0.0);
        assert!(relief.height(0.0, f32::from(z)) < 1.0);
    }
}

#[test]
fn people_meet_on_the_planks_before_the_houses() {
    let map = town();
    let (haunts, ways) = (Haunts::of(&map), Ways::of(&map, Vec::new(), &[]));
    let on_planks =
        |it: &&Haunt| it.kind == HauntKind::Roadside && map.waters.has_a_deck_at(it.at.0, it.at.1);
    let places: Vec<_> = haunts.all().iter().filter(on_planks).collect();
    assert!(places.len() > 1000, "{}", places.len());
    // Nobody has the turn of someone else at a place without room.
    let free = places.iter().filter(|it| ways.has_room(it.at, 0.55)).count();
    assert!(free * 10 > places.len() * 9, "{free} of {}", places.len());
}
