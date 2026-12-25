//! Whom an animal runs after.

use super::plane::{Place, dot, minus, plus, right_of, times};

/// What an animal can run after.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    /// Someone on a bike.
    Bike,
    /// Someone on foot.
    Person,
}

/// Someone near an animal.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Prey {
    /// Tells them apart from one step to the next.
    pub id: u64,
    /// On a bike or on foot.
    pub kind: Kind,
    /// Whether the player is this one: the driver on foot, or on his bike.
    pub is_player: bool,
    /// Their middle.
    pub at: Place,
    /// How fast they go, and where to.
    pub velocity: Place,
    /// Where they look. Its length is 1.
    pub ahead: Place,
}

impl Prey {
    /// How far a place is ahead of them, and to their right.
    pub(super) fn sees(&self, at: Place) -> (f32, f32) {
        let way = minus(at, self.at);
        (dot(way, self.ahead), dot(way, right_of(self.ahead)))
    }

    /// The place this far ahead of them and to their right.
    pub(super) fn beside(&self, ahead: f32, right: f32) -> Place {
        plus(plus(self.at, times(self.ahead, ahead)), times(right_of(self.ahead), right))
    }

    /// Whether they come nearer to this place.
    pub(super) fn comes_to(&self, at: Place) -> bool {
        dot(minus(at, self.at), self.velocity) > 0.0
    }
}
