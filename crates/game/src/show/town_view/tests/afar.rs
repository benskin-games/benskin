//! The copies of the detailed buildings that show from far.

use super::*;
use crate::show::town_view::{afar, ranges::FROM_AFAR};

/// The detailed buildings that show a copy from far.
fn with_a_copy() -> Vec<Look> {
    let detailed = Look::all().map(|look| look.on(Level::Full));
    detailed.filter(|look| afar::file_of(*look).is_some()).collect()
}

#[test]
fn each_copy_for_afar_is_there() {
    let looks = with_a_copy();
    assert!(looks.len() > 90, "{} buildings show a copy", looks.len());
    eprintln!("USED {:?}", looks.iter().map(|it| afar::file_of(*it).unwrap()).collect::<Vec<_>>());
    for look in looks {
        let file = afar::file_of(look).unwrap();
        let path = format!("{}/assets/models/{file}.glb", env!("CARGO_MANIFEST_DIR"));
        assert!(std::path::Path::new(&path).exists(), "{look:?} needs {file}.glb");
    }
}

#[test]
fn a_detailed_building_changes_its_looks_little_by_little() {
    for look in with_a_copy() {
        let [whole, light, far, copy] =
            [0, 1, 2, afar::AFAR].map(|detail| range(look, detail, Level::Full, false));
        for (one, next) in [(&whole, &light), (&light, &copy), (&copy, &far)] {
            assert_eq!(one.end_margin, next.start_margin, "{look:?}");
            assert!(one.start_margin.end <= one.end_margin.start, "{look:?} has no time to show");
        }
        assert_eq!(copy.start_margin.end, FROM_AFAR);
    }
}

#[test]
fn only_the_highest_level_shows_copies_for_afar() {
    for look in Look::all().flat_map(|look| Level::ALL.map(|level| (look, level))) {
        let (look, level) = look;
        assert!(
            level == Level::Full || afar::file_of(look.on(level)).is_none(),
            "{look:?} on {level:?}"
        );
    }
}
