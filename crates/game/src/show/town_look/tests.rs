use benskin_sim::quality::Level;

use super::*;

#[test]
fn a_higher_level_shows_whole_models_from_further() {
    for look in Look::all() {
        for pair in Level::ALL.windows(2) {
            let (under, over) = (look.reach(pair[0]), look.reach(pair[1]));
            assert!(under.whole < over.whole && under.middle <= over.middle, "{look:?}");
            assert!(under.whole < under.middle);
        }
    }
}

#[test]
fn any_number_gives_a_look_that_exists() {
    let all: Vec<_> = Look::all().collect();
    for kind in BuildingKind::ALL {
        assert!((0..=u8::MAX).all(|number| all.contains(&Look::of(kind, number))));
    }
}

#[test]
fn every_door_leads_from_the_front_to_a_place_inside_the_walls() {
    for look in Look::all() {
        let size = look.size();
        for &(aside, deep) in look.door() {
            assert!(aside.abs() < size.x / 2.0 && (0.0..size.z).contains(&deep), "{look:?}");
        }
    }
}

#[test]
fn every_corner_of_the_way_up_the_stairs_has_a_height() {
    for look in Look::all() {
        if let Some(stairs) = look.stairs() {
            assert_eq!(stairs.len(), look.door().len(), "{look:?}");
            let size = look.size();
            assert!(stairs.iter().all(|up| (0.0..size.y / 2.0).contains(up)), "{look:?}");
        }
    }
}
