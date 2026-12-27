//! The names of the villages beside the roads.

use super::{REAL, Region};

#[test]
fn no_village_beside_a_road_has_the_name_of_a_real_place() {
    for village in Region::ALL.into_iter().flat_map(Region::villages) {
        let small = village.name.to_lowercase();
        assert!(!REAL.split_whitespace().any(|real| small.contains(real)), "{}", village.name);
    }
}
