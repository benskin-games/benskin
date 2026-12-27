//! The lengths of a bike that its moving parts need. Each model has its own.

use benskin_sim::bike_kind::BikeKind;
use bevy::prelude::*;

use crate::bike::WHEELBASE;

/// Radius of a wheel of `player-bike.glb`, in metres.
pub(super) const WHEEL_RADIUS: f32 = 0.31;
/// Length of its swingarm, from the frame to the rear axle, in metres.
pub(super) const SWINGARM: f32 = 0.434;
/// Length of its springs at rest, in metres.
pub(super) const SHOCK: f32 = 0.324;

/// How the model of a bike is built, in metres.
#[derive(Component, Debug, Clone, Copy, PartialEq)]
pub struct Frame {
    /// Radius of the front wheel, and of the rear one.
    pub wheels: [f32; 2],
    /// From where the frame holds the swingarm to the rear axle.
    pub swingarm: f32,
    /// How far the swingarm slopes down to the rear axle at rest, in radians.
    pub slopes: f32,
    /// Length of a spring beside the rear wheel, at rest.
    pub shock: f32,
    /// How far the foot of that spring moves for each metre of the rear axle.
    pub shock_share: f32,
    /// How much higher the bike and everybody on it stand than on the usual bike.
    pub lift: f32,
    /// How much further back its rear wheel is than on the usual bike.
    pub longer: f32,
    /// How much lower its driver and its handlebar are than on the usual bike.
    pub lowers: f32,
    /// Whether it leans, and stands on its stand or on a foot. A tricycle does not.
    pub balances: bool,
    /// Whether the front mudguard goes up and down with the wheel. If not, the bike holds it.
    pub mudguard_slides: bool,
}

impl Default for Frame {
    fn default() -> Self {
        Self::TAXI
    }
}

impl Frame {
    /// The bike of every moto-taxi: `player-bike.glb`.
    pub const TAXI: Self = Self {
        wheels: [WHEEL_RADIUS; 2],
        swingarm: SWINGARM,
        slopes: 0.0,
        shock: SHOCK,
        shock_share: 0.8,
        lift: 0.0,
        longer: 0.0,
        lowers: 0.0,
        balances: true,
        mudguard_slides: true,
    };

    /// The tall bike with coarse tyres: `player-trail.glb`.
    pub const TRAIL: Self = Self {
        wheels: [0.335, 0.315],
        swingarm: 0.462,
        slopes: 0.274,
        shock: 0.378,
        shock_share: 0.8,
        lift: 0.08,
        longer: 0.0,
        lowers: 0.0,
        balances: true,
        mudguard_slides: false,
    };

    /// The light scooter with small wheels: `player-scooter.glb`.
    pub const SCOOTER: Self = Self {
        wheels: [0.24; 2],
        swingarm: 0.363,
        slopes: 0.138,
        shock: 0.289,
        shock_share: 0.87,
        lift: 0.0,
        longer: 0.0,
        lowers: 0.0,
        balances: true,
        mudguard_slides: true,
    };

    /// The long bike for six clients: `player-giant.glb`.
    pub const GIANT: Self = Self { longer: BikeKind::Giant.longer(), ..Self::TAXI };

    /// The tricycle with a roof: `player-keke.glb`. Its two rear wheels are one part.
    pub const KEKE: Self = Self {
        wheels: [0.205; 2],
        swingarm: 0.413,
        slopes: 0.109,
        shock: 0.295,
        shock_share: 1.0,
        lift: 0.0,
        longer: BikeKind::Keke.longer(),
        lowers: 0.15,
        balances: false,
        mudguard_slides: true,
    };

    /// The tricycle with a steel box: `player-cargo.glb`. Its front half is the usual bike.
    pub const CARGO: Self = Self {
        wheels: [WHEEL_RADIUS, 0.286],
        swingarm: 0.523,
        slopes: 0.259,
        shock: 0.261,
        shock_share: 1.0,
        longer: BikeKind::Cargo.longer(),
        balances: false,
        ..Self::TAXI
    };

    /// How the model of this kind of bike is built.
    #[must_use]
    pub const fn of(kind: BikeKind) -> Self {
        match kind {
            BikeKind::Taxi => Self::TAXI,
            BikeKind::Trail => Self::TRAIL,
            BikeKind::Scooter => Self::SCOOTER,
            BikeKind::Giant => Self::GIANT,
            BikeKind::Keke => Self::KEKE,
            BikeKind::Cargo => Self::CARGO,
        }
    }

    /// Distance between the wheels.
    pub(super) fn wheelbase(&self) -> f32 {
        WHEELBASE + self.longer
    }

    /// The angle of the front wheel that follows the same path as this one on the usual bike. A longer
    /// bike turns it further.
    pub(super) fn steers(&self, angle: f32) -> f32 {
        (angle.tan() * self.wheelbase() / WHEELBASE).atan()
    }

    /// How far the swingarm turns down when the back of the bike is this much higher, in radians.
    pub(super) fn arm_turns(&self, higher: f32) -> f32 {
        (self.slopes.sin() + higher / self.swingarm).asin() - self.slopes
    }

    /// How much longer the springs are than at rest when the back of the bike is this much higher, as a
    /// share of their length.
    pub(super) fn pulls(&self, higher: f32) -> f32 {
        self.shock_share * higher / self.shock
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_sloping_swingarm_ends_where_the_rear_axle_is() {
        for frame in BikeKind::ALL.map(Frame::of) {
            for higher in [-0.12, 0.0, 0.06] {
                let axle = |turned: f32| frame.swingarm * (frame.slopes + turned).sin();
                let goes_down = axle(frame.arm_turns(higher)) - axle(0.0);
                assert!((goes_down - higher).abs() < 1e-5, "{goes_down} m, not {higher} m");
            }
        }
    }
}
