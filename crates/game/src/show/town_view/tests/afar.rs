//! The copies of the detailed buildings that show from far.

use std::collections::BTreeSet;

use super::*;
use crate::show::town_view::{afar, ranges::FROM_AFAR};

/// The detailed buildings that show a copy from far.
fn with_a_copy() -> Vec<Look> {
    let detailed = Look::all().map(|look| look.on(Level::Full));
    detailed.filter(|look| afar::file_of(*look).is_some()).collect()
}

#[test]
fn each_copy_for_afar_is_there_and_shows() {
    let used: BTreeSet<_> =
        with_a_copy().into_iter().map(|look| afar::file_of(look).unwrap() + ".glb").collect();
    assert!(used.len() > 80, "{} buildings show a copy", used.len());
    let models = std::fs::read_dir(concat!(env!("CARGO_MANIFEST_DIR"), "/assets/models")).unwrap();
    let there: BTreeSet<_> = models
        .map(|file| file.unwrap().file_name().into_string().unwrap())
        .filter(|name| name.ends_with("-afar.glb"))
        .collect();
    let missing: Vec<_> = used.difference(&there).collect();
    let idle: Vec<_> = there.difference(&used).collect();
    assert!(missing.is_empty() && idle.is_empty(), "missing: {missing:?}, never shown: {idle:?}");
}

#[test]
fn each_copy_for_afar_has_one_for_halfway() {
    for (look, (name, file)) in
        with_a_copy().into_iter().flat_map(|look| afar::files_of(look).map(move |it| (look, it)))
    {
        let path = format!("{}/assets/models/{file}.glb", env!("CARGO_MANIFEST_DIR"));
        assert!(std::path::Path::new(&path).exists(), "{look:?} needs its copy {name}, {file}");
    }
}

#[test]
fn a_detailed_building_changes_its_looks_little_by_little() {
    for look in with_a_copy() {
        let [whole, light, halfway, copy, far] = [0, 1, afar::HALFWAY, afar::AFAR, 2]
            .map(|detail| range(look, detail, Level::Full, false));
        let changes = [(&whole, &light), (&light, &halfway), (&halfway, &copy), (&copy, &far)];
        for (one, next) in changes {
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
