use benskin_sim::story::Language;

use super::*;
use super::{
    layout::{HEADER, PADDING, fits_every_row, fits_town_names, page_width},
    page::Shows,
    rows::{Row, camera_name},
};
use crate::camera::CameraMode;

/// From the smallest phone to the largest one, held sideways, one held upright, a computer.
pub(super) const SCREENS: [Vec2; 5] = [
    Vec2::new(568.0, 320.0),
    Vec2::new(844.0, 390.0),
    Vec2::new(956.0, 440.0),
    Vec2::new(360.0, 740.0),
    Vec2::new(1920.0, 1080.0),
];

#[test]
fn each_row_is_high_enough_for_a_thumb_and_the_page_fits_the_screen() {
    for screen in SCREENS {
        for whole in [false, true] {
            let (width, left, right) = page_width(screen.x, whole);
            assert!(width <= screen.x, "{width} on {screen}");
            let row = width - left - right;
            assert!(row >= 336.0, "rows {row} wide on {screen}");
        }
        let fullscreen = fits_every_row(screen.y);
        // The thumbs of a high touchscreen need the corners, and get their hints instead.
        for (tab, places) in Tab::ALL.into_iter().flat_map(|tab| [(tab, false), (tab, true)]) {
            let places_the_map = places && fullscreen;
            let page = Page { tab, fullscreen, places_the_map, high: fullscreen, ..default() };
            let rows = Row::ALL.into_iter().filter(|row| page.has(*row)).count();
            let row = (screen.y - HEADER - 2.0 * PADDING) / rows as f32;
            assert!(row >= 43.0, "rows of {row} on {screen}");
        }
    }
}

#[test]
fn every_screen_has_the_names_of_the_towns_once_and_room_for_them() {
    let names = Row::Dashboard(crate::dashboard::Item::TownName);
    for screen in SCREENS {
        let (high, highest) = (fits_every_row(screen.y), fits_town_names(screen.y));
        let pages = Tab::ALL.into_iter().flat_map(|tab| {
            [false, true].map(|places| Page {
                tab,
                high,
                highest,
                fullscreen: high,
                places_the_map: places && high,
                ..default()
            })
        });
        let with_names: Vec<_> = pages.filter(|page| page.has(names)).collect();
        assert_eq!(with_names.len(), 2, "one tab, with and without the place of the map");
        for page in with_names {
            let rows = Row::ALL.into_iter().filter(|row| page.has(*row)).count();
            let row = (screen.y - HEADER - 2.0 * PADDING) / rows as f32;
            assert!(row >= 43.0, "rows of {row} on {screen}");
        }
    }
}

#[test]
fn a_phone_held_sideways_still_shows_the_bike_beside_the_page() {
    for screen in SCREENS.into_iter().filter(|screen| screen.x > screen.y) {
        let wide = page_width(screen.x, false).0 / screen.x;
        assert!(
            Page { shows: Shows::Settings, wide, ..default() }.covers() > 0.0,
            "{wide} of {screen}"
        );
    }
}

#[test]
fn a_page_that_is_closed_covers_nothing() {
    assert_eq!(Page { wide: 0.5, ..default() }.covers(), 0.0);
}

#[test]
fn every_row_has_a_name_in_both_languages() {
    for language in Language::ALL {
        let names: std::collections::BTreeSet<_> = Row::ALL.map(|row| row.label(language)).into();
        assert_eq!(names.len(), Row::ALL.len());
        let cameras: std::collections::BTreeSet<_> =
            CameraMode::ALL.map(|mode| camera_name(mode, language)).into();
        assert_eq!(cameras.len(), CameraMode::ALL.len());
    }
}
