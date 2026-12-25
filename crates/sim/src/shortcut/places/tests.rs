use super::*;

/// The map of the game, and some others.
fn maps() -> Vec<Map> {
    [21, 0, 1, 2, 3, 7].map(Map::first).into()
}

fn every(map: &Map) -> impl Iterator<Item = &Shortcut> {
    map.shortcuts.iter()
}

#[test]
fn the_first_map_has_a_yard_a_passage_and_a_veranda() {
    let map = Map::first(21);
    assert!(map.shortcuts.len() >= 3);
    for kind in [Kind::Yard, Kind::Passage, Kind::Veranda] {
        assert!(every(&map).any(|it| it.kind == kind), "{kind:?}");
    }
}

#[test]
fn the_same_map_always_has_the_same_shortcuts() {
    assert_eq!(Map::first(21).shortcuts, Map::first(21).shortcuts);
}

#[test]
fn a_shortcut_goes_from_one_street_to_another_and_saves_time() {
    for map in maps() {
        for it in every(&map) {
            let lanes = [it.from, it.to].map(|at| {
                let on_it = |street: &&Street| street.passes(at);
                map.streets.iter().find(on_it).expect("a street").lane
            });
            assert_ne!(lanes[0], lanes[1], "{it:?}");
            assert!(it.saves >= SAVES, "{it:?}");
            assert!((LENGTH.0..=LENGTH.1 * 1.2).contains(&it.way().length()), "{it:?}");
        }
    }
}

/// The roads are the other way: a closed shortcut never stops anybody.
#[test]
fn a_road_always_leads_around_a_shortcut() {
    for map in maps() {
        let roads = Roads::of(&map);
        for it in every(&map) {
            let on = |at: Place| map.streets.iter().position(|street| street.passes(at));
            let (one, other) = (on(it.from).expect("a street"), on(it.to).expect("a street"));
            assert!(roads.seconds((one, it.from), (other, it.to)).is_some(), "{it:?}");
        }
    }
}

#[test]
fn nothing_stands_in_a_shortcut() {
    for map in maps() {
        let buildings = map.buildings();
        let objects = map.objects();
        for it in every(&map) {
            let free = it.free();
            for building in &buildings {
                let is_its_house =
                    building.kind == BuildingKind::Veranda && building.area.overlaps(it.yard());
                assert!(is_its_house || !building.area.overlaps(free), "{building:?} in {it:?}");
            }
            for object in &objects {
                let is_washing = object.kind == ObjectKind::WashingLine;
                let far = free.distance(object.at.0, object.at.1) >= object.kind.room();
                assert!(is_washing || far, "{object:?} in {it:?}");
            }
            for vehicle in map.vehicles() {
                assert!(!vehicle.area.overlaps(free), "{vehicle:?} in {it:?}");
            }
            for lamp in map.lamps() {
                assert!(free.distance(lamp.at.0, lamp.at.1) > 0.3, "{lamp:?} in {it:?}");
            }
        }
    }
}

#[test]
fn a_careful_driver_passes_the_belongings_and_the_owner() {
    // The bike with its driver and a client.
    let bike = 0.5;
    for map in maps() {
        for it in every(&map) {
            let across = |at: Place| it.way().locate(at.0, at.1).across;
            for (what, at) in it.belongings() {
                let half = if what == Belonging::Pot { 0.35 } else { 0.25 };
                let room = HALF_WAY + across(at).abs() - half;
                assert!(room > 2.0 * bike + 0.4, "{what:?} leaves {room} m in {it:?}");
            }
            let (stands, aside) = it.owner();
            assert!(across(stands).abs() < HALF_WAY && across(aside).abs() > HALF_WAY);
        }
    }
}

#[test]
fn walls_lead_from_an_opening_to_the_next_house_and_leave_it_open() {
    for map in maps() {
        let walls: Vec<Building> =
            map.buildings().into_iter().filter(|it| it.kind == BuildingKind::YardWall).collect();
        for it in every(&map) {
            for opening in it.openings {
                assert!(opening.open.0 >= HALF_WAY && opening.open.1 >= HALF_WAY);
                assert!(opening.open.0 + opening.open.1 < 2.0 * HALF_WAY + 4.2, "{opening:?}");
                let at = it.way().point(opening.along, 0.0);
                assert!(walls.iter().all(|wall| wall.area.distance(at.0, at.1) >= HALF_WAY - 0.01));
            }
        }
    }
}

#[test]
fn two_shortcuts_are_far_from_each_other() {
    for map in maps() {
        for (at, one) in map.shortcuts.iter().enumerate() {
            for other in &map.shortcuts[at + 1..] {
                let [a, b] = [one, other].map(|it| it.way().point(it.middle(), 0.0));
                assert!((a.0 - b.0).hypot(a.1 - b.1) > APART);
            }
        }
    }
}

#[test]
fn every_owner_gets_a_patience_of_the_rule() {
    for it in maps().iter().flat_map(every) {
        assert!((PATIENCE.0..=PATIENCE.1).contains(&it.patience));
    }
}
