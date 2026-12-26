use super::*;
use crate::map::{HALF_WIDTH, Object};

#[test]
fn every_kind_stands_somewhere_and_the_roads_stay_free() {
    let map = Map::first(21);
    let kept = clutter(&map);
    for kind in Clutter::ALL {
        assert!(kept.iter().any(|it| it.kind == kind), "no {kind:?}");
    }
    // `market.rs` tests the pitches, which stand on the road like the goods of the map.
    for it in kept.iter().filter(|it| !it.kind.gives_way()) {
        let is_off = |street: &crate::map::Street| !street.area(HALF_WIDTH).overlaps(it.area);
        assert!(map.streets.iter().all(is_off), "{it:?}");
    }
}

#[test]
fn nothing_stands_in_a_soft_plant() {
    let map = Map::first(21);
    let kept = clutter(&map);
    let is_soft = |it: &Object| matches!(it.kind, ObjectKind::Bush | ObjectKind::BananaPlant);
    for plant in map.objects().into_iter().filter(is_soft) {
        let is_free = |it: &Kept| it.area.distance(plant.at.0, plant.at.1) > 0.4;
        assert!(kept.iter().all(is_free), "{plant:?}");
    }
}

#[test]
fn the_quarter_of_the_ministries_is_clean_and_a_ministry_alone_is_not() {
    use crate::map::{Life, Street};
    let map = Map::first(21);
    let kept = clutter(&map);
    for street in map.streets.iter().filter(|street| street.life == Life::Ministries) {
        let near = |it: &&Kept| street.area(15.0).contains(it.area.middle().0, it.area.middle().1);
        assert_eq!(kept.iter().find(near), None, "beside {street:?}");
    }
    // The same offices, but no gardener works in their street.
    let mut map = map;
    let offices = map.streets.iter().filter(|it| it.life == Life::Ministries);
    let offices: Vec<_> = offices.copied().collect();
    for street in map.streets.iter_mut().filter(|it| it.life == Life::Ministries) {
        street.life = Life::Homes;
    }
    let kept = clutter(&map);
    let has_things = |street: &&Street| {
        kept.iter().any(|it| street.area(15.0).contains(it.area.middle().0, it.area.middle().1))
    };
    assert!(offices.iter().any(|it| has_things(&it)), "nothing beside a ministry alone");
}

#[test]
fn a_bike_still_gets_past_them() {
    let map = Map::first(21);
    let buildings = map.buildings();
    for it in clutter(&map).into_iter().filter(|it| !it.kind.gives_way()) {
        // One side touches the wall of its building. The other one has the width of a passage.
        let (deep, wide) = it.area.size();
        let half = (deep / 2.0, wide / 2.0 + PASSAGE - 0.1);
        let near = Lot::around(it.area.middle(), half, it.towards);
        let near = buildings.iter().filter(|other| other.area.overlaps(near));
        let sides = near.map(|other| {
            let ((x, z), (at_x, at_z)) = (other.area.middle(), it.area.middle());
            ((at_x - x) * it.towards.1 - (at_z - z) * it.towards.0) > 0.0
        });
        let sides: Vec<_> = sides.collect();
        assert!(sides.windows(2).all(|two| two[0] == two[1]), "{it:?}");
    }
}
