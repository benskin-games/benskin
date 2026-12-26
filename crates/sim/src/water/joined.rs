//! The rivers of a map that goes on behind its gates. Both maps know the water around their border, and
//! each side draws its own: so a river has one bed there, and one surface.

use std::sync::Arc;

use super::{Bridge, River, Waters};
use crate::{
    country::Laid,
    map::{Join, Map},
};

impl Bridge {
    /// The same bridge for another map, which lies like this.
    fn laid(self, laid: Laid) -> Self {
        Self { at: laid.out(self.at), ahead: laid.turned(self.ahead), ..self }
    }
}

impl River {
    /// The same river for another map, which lies like this.
    pub(crate) fn laid(&self, laid: Laid) -> Self {
        Self { course: self.course.laid(laid), ..self.clone() }
    }

    /// The parts of the river where `is_here` says so.
    fn parts<'a>(
        &'a self,
        is_here: impl Fn((f32, f32)) -> bool + 'a,
    ) -> impl Iterator<Item = Self> + 'a {
        let parts = self.course.parts(is_here).into_iter();
        parts.map(|course| Self { course, ..self.clone() })
    }
}

impl Waters {
    /// The rivers and the bridges of this map up to each of these borders, and those behind them.
    pub(crate) fn and_behind(&self, next: &[(Join, Arc<Map>)]) -> Self {
        let is_own = |at| next.iter().all(|(join, _)| join.over_there(at).is_none());
        let mut rivers: Vec<River> =
            self.rivers.iter().flat_map(|river| river.parts(is_own)).collect();
        let mut bridges: Vec<Bridge> =
            self.bridges.iter().filter(|it| is_own(it.at)).copied().collect();
        for (join, there) in next {
            let is_there = |at| join.over_there(at).is_some();
            for river in &there.waters.rivers {
                rivers.extend(river.laid(join.laid()).parts(is_there));
            }
            let over_there = there.waters.bridges.iter().map(|it| it.laid(join.laid()));
            bridges.extend(over_there.filter(|it| is_there(it.at)));
        }
        Self { rivers, bridges, ..self.clone() }
    }
}
