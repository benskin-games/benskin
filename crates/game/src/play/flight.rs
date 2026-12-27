//! The player's bike in the air, and the driver who stands on the footrests. The rule is in
//! `benskin_sim::flight`.

use avian3d::prelude::*;
use benskin_sim::{
    contact::Wobble,
    flight::{self, Landing, RISES, SITS_BELOW},
    riding::{Handling, RUBS},
    suspension::Springs,
};
use bevy::prelude::*;

use crate::{
    bike::{self, Bike, Fitted, Wobbling},
    bike_motion::OnStand,
    ground::Shape,
    knock::Knocked,
    parts,
    springs::{Sprung, Swallowed},
};

/// A bike that a hole throws up has left it after this time, in seconds. If it touches the ground later,
/// it has landed.
const LEAVES: f32 = 0.1;
/// A shorter hop changes nothing for the driver, in seconds: one of the wheels is hardly up.
const HOPS: f32 = 0.25;

/// Whether the player holds the control that makes the driver stand.
#[derive(Resource, Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct StandAsked(pub bool);

/// How far the driver stands on the footrests: from 0, on the seat, to 1.
#[derive(Resource, Debug, Clone, Copy, Default, PartialEq)]
pub struct Stance(pub f32);

impl Stance {
    /// Whether his legs carry him.
    #[must_use]
    pub fn stands(self) -> bool {
        self.0 > 0.5
    }

    fn later(self, wants: bool, seconds: f32) -> Self {
        let way = if wants { seconds } else { -seconds } / RISES;
        Self((self.0 + way).clamp(0.0, 1.0))
    }
}

/// Whether the wheels of the player's bike touch anything.
#[derive(Component, Debug, Clone, Copy, Default, PartialEq)]
pub struct Flight {
    is_on: bool,
    /// For how long, in seconds.
    lasts: f32,
    /// The velocity of the bike a step ago, before the ground stopped its fall.
    came: Vec3,
    /// How long the springs hold a part of the last hole, in seconds.
    holds: f32,
}

impl Flight {
    /// Whether both wheels are in the air.
    #[must_use]
    pub fn is_on(&self) -> bool {
        self.is_on
    }

    /// How the bike rides now.
    pub(crate) fn hold(&self, ride: Handling, stance: Stance) -> Handling {
        let ride = if stance.stands() { ride.standing() } else { ride };
        if self.lasts > HOPS { ride.in_the_air(stance.stands()) } else { ride }
    }

    /// How fast the bike takes the slope of the ground, per second, when wheels on it take it at `rate`.
    pub(crate) fn levels(&self, stance: Stance, rate: f32) -> f32 {
        if self.is_on { flight::levels(stance.stands()) } else { rate }
    }
}

/// Follows the wheels and the driver. `BikePlugin` holds the [`Stance`] itself, since it drives with it.
pub struct FlightPlugin;

impl Plugin for FlightPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<StandAsked>()
            .add_systems(FixedUpdate, (stand_up, fly).chain().before(parts::crash));
    }
}

type Rides = (&'static Transform, &'static LinearVelocity, Has<OnStand>, Has<Knocked>);

fn stand_up(
    time: Res<Time>,
    asked: Res<StandAsked>,
    bike: Single<Rides, With<Bike>>,
    mut stance: ResMut<Stance>,
) {
    let (place, velocity, on_stand, knocked) = *bike;
    let can = velocity.dot(bike::heading(place)) > SITS_BELOW && !on_stand && !knocked;
    let next = stance.later(asked.0 && can, time.delta_secs());
    stance.set_if_neq(next);
}

type Flying = (
    Entity,
    &'static Transform,
    &'static Sprung,
    &'static mut LinearVelocity,
    &'static mut Flight,
    &'static mut Swallowed,
    &'static mut Wobbling,
    Has<Knocked>,
    Option<&'static Fitted>,
);
/// While the physics move it.
type PlayersBike = (With<Bike>, Without<RigidBodyDisabled>);

fn fly(
    (time, shape, stance): (Res<Time>, Res<Shape>, Res<Stance>),
    collisions: Collisions,
    bike: Option<Single<Flying, PlayersBike>>,
) {
    let Some(bike) = bike else { return };
    let (
        entity,
        place,
        sprung,
        mut velocity,
        mut flight,
        mut swallowed,
        mut wobbling,
        knocked,
        fitted,
    ) = bike.into_inner();
    let kind = bike::kind_of(fitted);
    let springs = sprung.0;
    let touches = collisions
        .collisions_with(entity)
        .any(|pair| pair.is_touching() && pair.generates_constraints());
    let was_on = std::mem::replace(&mut flight.is_on, !touches && is_over(&shape, place, &springs));
    flight.lasts = if flight.is_on { flight.lasts + time.delta_secs() } else { 0.0 };
    let came = std::mem::replace(&mut flight.came, velocity.0);
    if swallowed.is_empty() {
        flight.holds = 0.0;
    } else {
        // The clients have not felt the hole itself yet, so the springs hold all of it for this step.
        let before = if flight.holds > 0.0 { time.delta_secs() } else { 0.0 };
        flight.holds += time.delta_secs();
        let lands = touches && flight.holds > LEAVES;
        *swallowed = if lands { default() } else { swallowed.later(before) };
    }
    if was_on == flight.is_on || knocked {
        return;
    }
    let ahead = bike::heading(place);
    if flight.is_on {
        if stance.stands() {
            velocity.y += flight::leap(velocity.dot(ahead), velocity.y);
        }
        return;
    }
    let slope = bike::slope_under(&shape, place, kind);
    let (_, pitch, _) = place.rotation.to_euler(EulerRot::YXZ);
    let landing = Landing::new((came.dot(ahead), came.y), pitch, slope);
    let too_hard = landing.too_hard(&springs, stance.stands());
    if stance.stands() {
        // His legs let the wheels roll on, where the ground rubs speed away from one who sits.
        let rubbed = (came - velocity.0).with_y(0.0);
        velocity.0 += rubbed.clamp_length_max(RUBS * landing.impact);
        // The springs touch the ground first: his legs slow the fall before the rest of the bike does.
        let up = Vec3::Y * slope.cos() - ahead.with_y(0.0).normalize_or_zero() * slope.sin();
        let falls = -velocity.dot(up);
        velocity.0 += up * flight::softens(falls);
    }
    if too_hard > 0.0 {
        let kept = flight::keeps(too_hard);
        velocity.x *= kept;
        velocity.z *= kept;
        // It goes to the side to which the handlebar already turned.
        wobbling.0 = Wobble::after_a_touch(too_hard, wobbling.0.turn() >= 0.0);
        info!("{landing:?} is {too_hard} m/s too hard");
    }
}

/// Whether the ground is further below the wheels than they hang down.
fn is_over(shape: &Shape, place: &Transform, springs: &Springs) -> bool {
    let Vec3 { x, y, z } = place.translation;
    y - bike::SIZE.y / 2.0 - shape.0.height(x, z) > springs.front.hangs.max(springs.rear.hangs)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn he_stands_up_and_sits_down_in_the_same_time() {
        let mut stance = Stance::default();
        stance = stance.later(true, 0.6 * RISES);
        assert!(stance.stands());
        stance = stance.later(true, RISES);
        assert_eq!(stance, Stance(1.0));
        assert_eq!(stance.later(false, RISES), Stance(0.0));
    }
}
