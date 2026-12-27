//! How good the surface of the road is, where streets meet too.

use super::{HALF_WIDTH, QUALITY_CHANGES_OVER, Street, WORN, smooth};

/// The quality of the road at `x`, `z` with these streets, the main ones first.
pub(crate) fn quality(streets: &[Street], x: f32, z: f32) -> f32 {
    let mut quality = WORN;
    let mut main_road: f32 = 0.0;
    for street in streets.iter().filter(|street| street.main) {
        let place = street.locate(x, z);
        let near = 1.0 - smooth(HALF_WIDTH + 1.0, HALF_WIDTH + 8.0, place.across.abs());
        // Two main streets that follow each other share the metres where one becomes the other.
        let half = QUALITY_CHANGES_OVER / 2.0;
        let inside = place.along.min(street.length() - place.along).max(0.0);
        let here = smooth(-half, half, inside - place.beyond);
        quality += (street.quality - WORN) * near * here;
        // Another street may go on from the end of the last one.
        main_road = main_road.max(near * (1.0 - smooth(0.0, half, place.beyond)));
    }
    for street in streets.iter().filter(|street| !street.main) {
        let place = street.locate(x, z);
        let near = 1.0 - smooth(HALF_WIDTH, HALF_WIDTH + 4.0, place.across.abs().max(place.beyond));
        quality += (street.quality_at(place.along) - quality) * near * (1.0 - main_road);
    }
    quality
}
