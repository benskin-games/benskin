use std::collections::BTreeSet;

use super::{
    super::layout::{HEADER, PADDING},
    layout::{has_three, width},
    *,
};
use crate::settings_page::{THUMB, tests::SCREENS};

#[test]
fn every_action_is_on_the_page_once() {
    let on_page: Vec<_> = PARTS.concat();
    assert_eq!(on_page.len(), Action::ALL.len());
    let names: BTreeSet<_> = on_page.iter().map(|action| format!("{action:?}")).collect();
    assert_eq!(names.len(), Action::ALL.len());
}

#[test]
fn the_rows_fit_every_screen() {
    let rows = PARTS.iter().map(|part| part.len()).max().unwrap_or_default() as f32;
    for screen in SCREENS {
        let high = (screen.y - HEADER - THUMB - 2.0 * PADDING) / rows;
        assert!(high >= 43.0, "rows of {high} on {screen}");
        for whole in [false, true] {
            let (width, left, right) = width(screen.x, whole);
            let row = width - left - right;
            assert!(width <= screen.x && row >= 336.0, "rows {row} wide on {screen}");
            assert_eq!(has_three(row), screen.x > 560.0 && row >= 500.0, "{row} on {screen}");
        }
    }
}
