use std::collections::BTreeSet;

use super::*;

fn read(text: &str) -> Dashboard {
    let mut dashboard = Dashboard::default();
    for (name, value) in text.lines().filter_map(|line| line.split_once(' ')) {
        dashboard.read(name, value);
    }
    dashboard
}

#[test]
fn every_setting_changes_and_comes_back_from_its_text() {
    let mut dashboard = Dashboard::default();
    for item in Item::ALL {
        let before = dashboard;
        dashboard.change(item, true);
        assert_ne!(dashboard, before, "{item:?}");
        assert_eq!(read(&dashboard.to_text()), dashboard, "{item:?}");
    }
}

#[test]
fn a_damaged_line_keeps_the_ordinary_value() {
    assert_eq!(read("map maybe\nmoney-size big\nmoney-place moon\nnoise 1\n"), default());
    assert_eq!(read("map 9000\n").map_size, Size::LARGEST);
}

#[test]
fn a_size_stops_at_both_ends_of_its_range() {
    let after = |larger| (0..20).fold(Size::default(), |size, _| size.beside(larger));
    assert_eq!((after(false), after(true)), (Size::SMALLEST, Size::LARGEST));
}

#[test]
fn the_smallest_map_is_one_step_from_a_hidden_one() {
    let mut dashboard = Dashboard::default();
    dashboard.change(Item::Map, false);
    assert!(dashboard.map);
    for _ in 0..2 {
        dashboard.change(Item::Map, false);
        assert!(!dashboard.map);
    }
    assert_eq!(read(&dashboard.to_text()), dashboard);
    dashboard.change(Item::Map, true);
    assert_eq!((dashboard.map, dashboard.map_size), (true, Size::SMALLEST));
    assert!(dashboard.bike, "the map leaves the bike alone");
}

#[test]
fn every_setting_has_its_own_name_and_each_value_has_one() {
    for language in Language::ALL {
        let names: BTreeSet<_> = Item::ALL.map(|item| item.label(language)).into();
        assert_eq!(names.len(), Item::ALL.len());
        for item in Item::ALL {
            let mut dashboard = Dashboard::default();
            for _ in 0..3 {
                dashboard.change(item, true);
                assert!(!dashboard.value(item, language).is_empty(), "{item:?}");
            }
        }
    }
}
