//! What stands on a map takes long to place, and many rules ask for it. So each list is made once.

use std::sync::{Arc, Mutex, OnceLock, PoisonError};

use super::{Building, Lot, Map, Object, Vehicle, wide::kept_behind};
use crate::clutter::Kept;

/// So many maps are known at once: the one of the ride, those behind its gates, and those
/// that they were made from.
const MAPS: usize = 12;

/// The lists of one map.
#[derive(Default)]
pub(super) struct Known {
    buildings: OnceLock<Vec<Building>>,
    objects: OnceLock<Vec<Object>>,
    vehicles: OnceLock<Vec<Vehicle>>,
    clutter: OnceLock<Vec<Kept>>,
    crossings: OnceLock<Vec<(f32, f32)>>,
    taken: OnceLock<Vec<Lot>>,
}

/// The last one asked for comes last.
static LAST: Mutex<Vec<(Map, Arc<Known>)>> = Mutex::new(Vec::new());

/// What is known of this map. A map that changed is another one, so nothing here is ever out of date.
fn known(map: &Map) -> Arc<Known> {
    let mut last = LAST.lock().unwrap_or_else(PoisonError::into_inner);
    let found = last.iter().position(|(it, _)| it == map);
    let ours = found.map_or_else(|| (map.clone(), Arc::default()), |at| last.remove(at));
    if last.len() == MAPS {
        last.remove(0);
    }
    let known = Arc::clone(&ours.1);
    last.push(ours);
    known
}

impl Map {
    /// The buildings: along each street with passages to the yards behind, few on the road out.
    #[must_use]
    pub fn buildings(&self) -> Vec<Building> {
        known(self)
            .buildings
            .get_or_init(|| {
                self.and_behind(Self::buildings).unwrap_or_else(|| self.place_buildings())
            })
            .clone()
    }

    /// What stands along the streets beside the buildings and the lamps: poles, plants and signs.
    #[must_use]
    pub fn objects(&self) -> Vec<Object> {
        known(self)
            .objects
            .get_or_init(|| self.and_behind(Self::objects).unwrap_or_else(|| self.place_objects()))
            .clone()
    }

    /// The vehicles that stand beside the roads.
    #[must_use]
    pub fn vehicles(&self) -> Vec<Vehicle> {
        known(self)
            .vehicles
            .get_or_init(|| {
                self.and_behind(Self::vehicles).unwrap_or_else(|| self.place_vehicles())
            })
            .clone()
    }

    /// What people keep beside the buildings, which `place` finds.
    pub(crate) fn clutter(&self, place: impl FnOnce(&Self) -> Vec<Kept>) -> Vec<Kept> {
        known(self).clutter.get_or_init(|| kept_behind(self).unwrap_or_else(|| place(self))).clone()
    }

    /// Every place where streets cross or one leaves another, once. Where a lane only bends, a rider
    /// has nothing to choose.
    #[must_use]
    pub fn crossings(&self) -> Vec<(f32, f32)> {
        known(self).crossings.get_or_init(|| self.find_crossings()).clone()
    }

    /// The ground where nobody waits to cross and no animal lives, which `find` finds.
    pub(crate) fn taken(&self, find: impl FnOnce(&Self) -> Vec<Lot>) -> Vec<Lot> {
        known(self).taken.get_or_init(|| find(self)).clone()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_map_that_changes_gets_new_lists() {
        let mut map = Map::first(21);
        let before = map.buildings();
        assert_eq!(map.buildings(), before);
        map.streets.truncate(100);
        assert_ne!(map.buildings(), before);
        assert_eq!(map.buildings(), map.place_buildings());
    }
}
