//! A spring that swings and comes to rest.

use super::Swinging;

/// Something that swings around a place and calms down.
pub(super) struct Spring {
    /// How fast it swings, in radians per second.
    pub(super) swing: f32,
    /// How fast it calms down: at 1, it no longer swings.
    pub(super) calm: f32,
    /// It never goes further.
    pub(super) most: f32,
}

impl Spring {
    /// The spring a moment later, pulled to `target` and pushed at once by `push`.
    pub(super) fn later(&self, from: Swinging, target: f32, push: f32, seconds: f32) -> Swinging {
        let pull = self.swing * self.swing * (target - from.at);
        let rate = from.rate + push + (pull - 2.0 * self.calm * self.swing * from.rate) * seconds;
        let wanted = from.at + rate * seconds;
        let at = wanted.clamp(-self.most, self.most);
        Swinging { at, rate: if at == wanted { rate } else { 0.0 } }
    }
}
