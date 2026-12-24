//! Places and ways on the flat ground.

/// A place on the ground, or a way from one to another.
pub type Place = (f32, f32);

pub(super) fn plus(one: Place, other: Place) -> Place {
    (one.0 + other.0, one.1 + other.1)
}

pub(super) fn minus(one: Place, other: Place) -> Place {
    (one.0 - other.0, one.1 - other.1)
}

pub(super) fn times(way: Place, by: f32) -> Place {
    (way.0 * by, way.1 * by)
}

pub(super) fn dot(one: Place, other: Place) -> f32 {
    one.0 * other.0 + one.1 * other.1
}

pub(super) fn length(way: Place) -> f32 {
    way.0.hypot(way.1)
}

pub(super) fn distance(one: Place, other: Place) -> f32 {
    length(minus(one, other))
}

pub(super) fn unit(way: Place) -> Option<Place> {
    let length = length(way);
    (length > 1e-6).then(|| times(way, 1.0 / length))
}

/// To the right of someone who looks this way: `x` is to the right of `-z`.
pub(super) fn right_of(ahead: Place) -> Place {
    (-ahead.1, ahead.0)
}

pub(super) fn side(right: f32) -> f32 {
    1.0_f32.copysign(right)
}
