//! Parts of the ground that answer faster than the ground of a whole map.
//!
//! A big map has hundreds of streets, holes and waters, and almost all of them are too far away to
//! matter at one place. Bikes, cars, people and cables ask for thousands of heights in a second.

use std::{
    collections::HashMap,
    fmt,
    sync::{Arc, PoisonError, RwLock},
};

use super::Relief;
use crate::map::Area;

/// The side of the square that one part answers for, in metres.
const SIDE: f32 = 32.0;
/// How many parts are kept. The town around the player needs about a hundred.
const KEPT: usize = 1024;

/// The parts of the ground that someone asked about, each made at the first question.
///
/// They follow from the ground itself, so two grounds are alike whatever parts they have, and a copy
/// starts without any.
#[derive(Default)]
pub(super) struct Nearby(RwLock<HashMap<(i32, i32), Arc<Relief>>>);

impl Clone for Nearby {
    fn clone(&self) -> Self {
        Self::default()
    }
}

impl PartialEq for Nearby {
    fn eq(&self, _: &Self) -> bool {
        true
    }
}

impl fmt::Debug for Nearby {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Nearby")
    }
}

impl Relief {
    /// The part around `x`, `z` of the ground of a whole map. Any other ground is small enough to
    /// answer by itself.
    pub(super) fn near(&self, x: f32, z: f32) -> Option<Arc<Self>> {
        let Nearby(parts) = self.nearby.as_ref()?;
        let square = ((x / SIDE).floor() as i32, (z / SIDE).floor() as i32);
        let known = parts.read().unwrap_or_else(PoisonError::into_inner).get(&square).cloned();
        if known.is_some() {
            return known;
        }
        let middle = ((square.0 as f32 + 0.5) * SIDE, (square.1 as f32 + 0.5) * SIDE);
        let part = Arc::new(self.within(&Area::around(middle, (SIDE / 2.0, SIDE / 2.0))));
        let mut parts = parts.write().unwrap_or_else(PoisonError::into_inner);
        if parts.len() >= KEPT {
            parts.clear();
        }
        parts.insert(square, Arc::clone(&part));
        Some(part)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        map::{Hill, Map},
        relief::Hole,
    };

    const HOLE: Hole =
        Hole { x: 2.0, z: -40.0, half_width: 3.0, half_length: 4.0, depth: 0.2, holds_water: true };

    /// The ground of the big map, and the same ground without its parts.
    fn both() -> (Relief, Relief) {
        let whole = Relief::of(&Map::first(21)).with_holes(vec![HOLE]);
        let slow = Relief { nearby: None, ..whole.clone() };
        (whole, slow)
    }

    #[test]
    fn a_part_answers_as_the_whole_map() {
        let (quick, slow) = both();
        for street in Map::first(21).streets {
            for step in 0..60_u8 {
                let share = f32::from(step) / 59.0;
                let (x, z) =
                    street.point(share * street.length(), 30.0 * (share * 7.0).fract() - 15.0);
                assert_eq!(quick.height(x, z), slow.height(x, z), "at {x}, {z}");
                assert_eq!(quick.ground(x, z), slow.ground(x, z), "at {x}, {z}");
                assert_eq!(quick.surface(x, z), slow.surface(x, z), "at {x}, {z}");
                assert_eq!(quick.cover(x, z), slow.cover(x, z), "at {x}, {z}");
            }
        }
    }

    #[test]
    fn a_part_looks_at_few_streets() {
        let (whole, _) = both();
        let part = whole.near(0.0, -40.0).expect("a whole map has parts");
        assert!(20 * part.streets.len() < whole.streets.len(), "{}", part.streets.len());
    }

    #[test]
    fn ground_that_changes_forgets_its_parts() {
        let (whole, _) = both();
        let (deep, lifted) = (whole.height(HOLE.x, HOLE.z), 5.0);
        let filled = whole.with_holes(Vec::new());
        assert!(filled.height(HOLE.x, HOLE.z) > deep);
        let hill = Hill { middle: (HOLE.x, HOLE.z), radius: 100.0, height: lifted };
        let before = filled.height(HOLE.x, HOLE.z);
        assert!(filled.on_hills(vec![hill]).height(HOLE.x, HOLE.z) > before + 0.9 * lifted);
    }

    #[test]
    fn no_more_parts_are_kept_than_needed() {
        let (whole, _) = both();
        for step in 0..=KEPT as u16 {
            whole.near(f32::from(step) * SIDE, 0.0);
        }
        let Some(Nearby(parts)) = &whole.nearby else { panic!("a whole map has parts") };
        assert!(parts.read().unwrap().len() <= KEPT);
    }
}
