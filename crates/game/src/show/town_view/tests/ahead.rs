//! What comes into view comes little by little. `tests/ride_past` rides past it.

use super::*;

#[test]
fn every_look_comes_and_goes_little_by_little() {
    for level in Level::ALL {
        for look in Look::all() {
            for drives in [false, matches!(look, Look::Vehicle(_))] {
                let shown: Vec<_> = looks_of(look, drives)
                    .map(|detail| range(look, detail, level, drives))
                    .collect();
                for pair in shown.windows(2) {
                    assert_eq!(pair[0].end_margin, pair[1].start_margin, "{look:?} on {level:?}");
                }
                for its in &shown {
                    let (from, until) = (&its.start_margin, &its.end_margin);
                    assert!(from.end <= until.start, "{look:?} on {level:?}: {from:?} {until:?}");
                    let is_slow = until.end >= OUT_OF_SIGHT || until.end > until.start;
                    assert!(is_slow, "{look:?} on {level:?} goes at once");
                }
            }
        }
    }
}
