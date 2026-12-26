//! People who are out near a gate while the next map takes over.

use super::Company;
use crate::{
    country::Laid,
    townsfolk::{Haunt, Place, length, minus},
};

/// How far a place of the one map may be from the same place of the other one, in metres.
const SAME: f32 = 0.5;

impl Company {
    /// The same people on another map, on which their own one lies like this. They go on with what they
    /// do.
    #[must_use]
    pub fn on(mut self, laid: Laid) -> Self {
        for member in &mut self.members {
            member.at = laid.out(member.at);
            member.towards = laid.turned(member.towards);
            if let Some((refuge, _)) = &mut member.refuge {
                *refuge = laid.out(*refuge);
            }
        }
        self.stand = (laid.out(self.stand.0), laid.turned(self.stand.1));
        self.way = self.way.map(|way| way.on(laid));
        self
    }
}

impl Haunt {
    /// Whether this place of another map, which lies at `at` on this one, is the same.
    #[must_use]
    pub fn is_same(&self, kind: super::HauntKind, at: Place) -> bool {
        self.kind == kind && length(minus(self.at, at)) < SAME
    }
}
