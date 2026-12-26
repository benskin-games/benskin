//! What a change of one street does to the houses of the others.

use super::*;

/// Houses compete for the ground, so one that moves can push the next one. It ends within this.
const REACH: f32 = 400.0;

#[test]
fn a_street_that_leaves_changes_few_houses_and_none_far_away() {
    let map = map();
    let houses = map.houses();
    // Some streets from every part of the town.
    for left_out in (0..map.streets.len()).step_by(41) {
        let mut without = map.clone();
        let street = without.streets.remove(left_out);
        let left = without.houses();
        let stays = |it: &&Building| left.iter().any(|a| (a.kind, a.area) == (it.kind, it.area));
        let gone: Vec<_> = houses.iter().filter(|it| !stays(it)).collect();
        let near = street.area(0.0).grown(REACH);
        assert!(gone.iter().all(|it| near.overlaps(it.area)), "{street:?} changes a far house");
        let share = gone.len() as f32 / houses.len() as f32;
        assert!(share < 0.03, "{street:?} changes {} of {} houses", gone.len(), houses.len());
    }
}
