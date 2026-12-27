//! Between which distances from the camera one copy of a plant shows.

/// A copy comes little by little from `from`, and goes little by little from `until`, in metres. The
/// next copy of the same plant comes where this one goes, and is all there
/// before this one begins to: `breeze.wesl` sees to that.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Span {
    from: f32,
    until: f32,
}

impl Span {
    /// Nowhere: for a copy that only throws a shadow.
    pub(crate) const NOWHERE: Self = Self { from: Self::FURTHEST, until: Self::FURTHEST };
    /// The largest distance that fits in a corner of a mesh, in metres.
    const FURTHEST: f32 = 1023.0;

    pub(crate) fn new(from: f32, until: f32) -> Self {
        let whole = |at: f32| at.round().min(Self::FURTHEST);
        Self { from: whole(from), until: whole(until).max(1.0) }
    }

    /// How long a copy takes to come or go, in metres. `breeze.wesl` has the same rule.
    pub(crate) fn fade(at: f32) -> f32 {
        1.0 + 0.1 * at
    }

    /// Where a copy must begin to go so that nothing of it shows from `end` on, in metres.
    pub(crate) fn before(end: f32) -> f32 {
        ((end - 1.0) / 1.1).floor()
    }

    /// Nothing of the copy shows from here on, in metres.
    pub(crate) fn end(self) -> f32 {
        self.until + Self::fade(self.until)
    }

    /// Where it begins to go, in metres.
    pub(crate) fn until(self) -> f32 {
        self.until
    }

    /// Whether some of the copy shows at a distance that differs by `margin` at most from this one.
    pub(crate) fn may_show(self, away: f32, margin: f32) -> bool {
        away + margin > self.from && away - margin < self.end()
    }

    /// How far it has come at this distance, less how far it has gone, as `breeze.wesl` counts it before
    /// it brings the copy that comes a little earlier.
    #[cfg(test)]
    pub(crate) fn shown(self, away: f32) -> f32 {
        let gone = |at: f32| ((away - at) / Self::fade(at)).clamp(0.0, 1.0);
        let come = if self.from > 0.0 { gone(self.from) } else { 1.0 };
        come * (1.0 - gone(self.until))
    }

    /// Both distances in one number, for the alpha of the corner colours. No other plant has an alpha
    /// over 1.
    pub(super) fn code(self) -> f32 {
        self.from + self.until * 1024.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_corner_holds_both_distances_exactly() {
        for (from, until) in [(0.0, 12.0), (12.0, 13.0), (1023.0, 1023.0), (450.4, 2_000.0)] {
            let span = Span::new(from, until);
            let last = (span.code() / 1024.0).floor();
            assert_eq!(last, span.until);
            assert_eq!(span.code() - last * 1024.0, span.from);
        }
    }
}
