//! The driver gets off the bike, walks and gets back on. How he walks is in `benskin_sim::on_foot`.
//!
//! The bike waits on its stand where he left it, and nothing moves it. A client on board waits too,
//! and loses patience.

use avian3d::prelude::*;
use benskin_sim::{
    climb::Room,
    on_foot::{Push, RUNNING_SPEED, WALKING_SPEED, next_velocity},
};
use bevy::{
    ecs::{query::QueryFilter, system::SystemParam},
    prelude::*,
};

use crate::{
    bar::AtTheBar,
    bike::{self, Bike, Fitted},
    bike_motion::OnStand,
    busy::Busy,
    client::{self, Client},
    climbing::{Climbs, hands_full},
    deep_water::Sinks,
    floored::Floored,
    footing::Footing,
    ground::Shape,
    kick::Kicks,
    knock::Knocked,
    look::Look,
    stir::Wades,
};

/// Radius and height of his body, in metres.
pub const RADIUS: f32 = 0.25;
/// How tall he is, in metres.
pub const HEIGHT: f32 = 1.75;
/// A bike slower than this has stopped, in metres per second. He never jumps off.
pub(crate) const STOPPED: f32 = 0.1;
/// How far from the middle of the bike he can get on, in metres.
const REACH: f32 = 2.2;
/// How much nearer than whoever goes around the bike he can get off behind it or before it, in metres.
const NEARER: f32 = 0.1;
/// Room between the ground and the shape that looks for something in the way, in metres: an uneven
/// road is not in the way.
const OVER_THE_GROUND: f32 = 0.35;
/// How fast he turns to where he goes, per second.
const TURNING: f32 = 12.0;
/// Slower than this, he keeps looking where he looked, in metres per second.
const TURNS_FROM: f32 = 0.2;
/// How fast he walks to his bike, for each metre that is left, per second.
const COMES: f32 = 6.0;
/// This near to the place where he gets on, he turns to the front of his bike, in metres.
const TURNS_AT: f32 = 0.5;
/// He is this far under the ground when he fell through it, in metres.
const FELL_THROUGH: f32 = 0.6;

/// The driver, while he is off the bike.
#[derive(Component, Debug, Clone, Copy, PartialEq)]
#[require(Wades = Wades::PERSON)]
pub struct OnFoot {
    /// Where the player looks, in radians: the camera stays behind this direction.
    pub view: f32,
}

/// What the player asks of the driver on foot.
#[derive(Resource, Debug, Clone, Copy, Default, PartialEq)]
pub struct Steps(pub Push);

/// The player wants to get off the bike, or back on.
#[derive(Message, Debug, Clone, Copy, PartialEq, Eq)]
pub struct ChangeSeat;

/// What the button does now.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Seat {
    /// The bike has stopped, and the driver sits on it.
    GetOff,
    /// The driver stands next to the bike.
    GetOn,
}

type OnTheBike = (With<Bike>, Without<OnFoot>);
type Ridden = (Entity, &'static Transform, &'static LinearVelocity, &'static Fitted);

/// The player: on the bike, or on foot. `F` tells them apart from whatever else a system moves.
#[derive(SystemParam)]
pub(crate) struct Player<'w, 's, F: QueryFilter + 'static = ()> {
    bike: Single<'w, 's, &'static Transform, (OnTheBike, F)>,
    walker: Option<Single<'w, 's, (&'static Transform, &'static OnFoot), F>>,
}

impl<F: QueryFilter + 'static> Player<'_, '_, F> {
    /// Where the player is.
    pub(crate) fn place(&self) -> &Transform {
        self.walker.as_deref().map_or(*self.bike, |walker| walker.0)
    }

    /// What is ahead on the ground: where the bike points, or where the camera looks on foot. The
    /// driver may walk another way.
    pub(crate) fn ahead(&self) -> Vec2 {
        let ahead = match self.walker.as_deref() {
            Some((_, driver)) => Vec2::new(-driver.view.sin(), -driver.view.cos()),
            None => bike::heading(*self.bike).xz(),
        };
        ahead.normalize_or(Vec2::NEG_Y)
    }
}

/// Whether the driver sits on the bike.
pub(crate) fn on_the_bike(walkers: Query<(), With<OnFoot>>) -> bool {
    walkers.is_empty()
}

/// Whether a driver at `walker` can reach the bike.
pub(crate) fn is_beside(bike: &Transform, walker: &Transform) -> bool {
    walker.translation.xz().distance(bike.translation.xz()) < REACH
}

/// What the button does for a driver at `walker`, or on a bike with this speed.
pub(crate) fn offer(bike: &Transform, speed: f32, walker: Option<&Transform>) -> Option<Seat> {
    match walker {
        None => (speed < STOPPED).then_some(Seat::GetOff),
        Some(walker) => is_beside(bike, walker).then_some(Seat::GetOn),
    }
}

/// Where he can get off, from the middle of the bike, in metres: right is positive, then back. The
/// first place without anything in the way wins, and most riders get off on the left.
fn places(room: Room) -> [Vec2; 4] {
    let (beside, away) = (room.beside, room.around - NEARER);
    [Vec2::new(-beside, 0.0), Vec2::new(beside, 0.0), Vec2::new(0.0, away), Vec2::new(0.0, -away)]
}

/// Lets the driver leave the bike and come back.
pub struct OnFootPlugin;

impl Plugin for OnFootPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Steps>().add_message::<ChangeSeat>().add_systems(
            FixedUpdate,
            (change_seat, walk, wait_for_the_driver)
                .chain()
                .before(bike::drive)
                .before(client::get_off),
        );
    }
}

fn body() -> Collider {
    Collider::capsule(RADIUS, HEIGHT - 2.0 * RADIUS)
}

/// The middle of the driver when he stands at `x`, `z`.
pub(crate) fn standing(shape: &Shape, x: f32, z: f32) -> Vec3 {
    Vec3::new(x, shape.0.height(x, z) + HEIGHT / 2.0 + 0.02, z)
}

type Walker = (Entity, &'static Transform, AnyBusy);
/// A kick needs the same leg. In deep water, the bike would stay on the bed of the river.
type CanGetOff = (OnTheBike, Without<Knocked>, Without<Kicks>, Without<Sinks>);

fn change_seat(
    mut commands: Commands,
    mut asked: MessageReader<ChangeSeat>,
    shape: Res<Shape>,
    spatial: SpatialQuery,
    bike: Single<Ridden, CanGetOff>,
    walker: Option<Single<Walker, With<OnFoot>>>,
    sensors: Query<(), With<Sensor>>,
) {
    // Two presses between two steps are a mistake, not a wish to get off and on.
    if asked.read().count() == 0 {
        return;
    }
    let (bike, place, velocity, fitted) = *bike;
    let room = Room::of(fitted.0.rides());
    let walker = walker.map(|walker| *walker);
    if walker.is_some_and(|(.., (works, kicks))| works || kicks) {
        return;
    }
    match offer(place, velocity.length(), walker.map(|walker| walker.1)) {
        Some(Seat::GetOff) => {
            let filter = SpatialQueryFilter::from_excluded_entities([bike]);
            let stands = Collider::capsule(RADIUS, HEIGHT - 2.0 * RADIUS - OVER_THE_GROUND);
            let is_free = |at: &Vec3| {
                let middle = *at + Vec3::Y * OVER_THE_GROUND / 2.0;
                let there = spatial.shape_intersections(&stands, middle, Quat::IDENTITY, &filter);
                there.into_iter().all(|it| sensors.contains(it))
            };
            let ahead = bike::heading(place);
            let beside = |at: Vec2| place.translation + *place.right() * at.x - ahead * at.y;
            let places = places(room).map(beside).map(|at| standing(&shape, at.x, at.z));
            let Some(at) = places.into_iter().find(is_free) else {
                info!("there is no room to get off the bike");
                return;
            };
            let view = (-ahead.x).atan2(-ahead.z);
            commands.entity(bike).insert((OnStand, RigidBody::Static, LinearVelocity::ZERO));
            commands.spawn((
                (Climbs::driver((bike, place), room, at, true), hands_full()),
                Name::new("Driver on foot"),
                OnFoot { view },
                RigidBody::Dynamic,
                body(),
                // The camera follows him: without this, he moves in jumps on a fast screen.
                TransformInterpolation,
                LockedAxes::ROTATION_LOCKED,
                Friction::ZERO.with_combine_rule(CoefficientCombine::Min),
                Transform::from_translation(at).with_rotation(Quat::from_rotation_y(view)),
                Visibility::Hidden,
            ));
        }
        Some(Seat::GetOn) => {
            if let Some((walker, at, _)) = walker {
                let climbs = Climbs::driver((bike, place), room, at.translation, false);
                commands.entity(walker).insert((climbs, hands_full()));
            }
        }
        None => {}
    }
}

/// Whether his hands or his feet do something else.
type AnyBusy = (Has<Busy>, Has<Kicks>);
type Walks = (
    &'static mut OnFoot,
    &'static mut Transform,
    &'static mut LinearVelocity,
    &'static mut Wades,
    AnyBusy,
    Option<&'static Climbs>,
);

/// In a bar, `bar` moves him, and after a hit `run_over`.
type Strolls = (Without<AtTheBar>, Without<Floored>, Without<Bike>, Without<Sinks>);

pub(crate) fn walk(
    (time, shape, footing): (Res<Time>, Res<Shape>, Footing),
    steps: Res<Steps>,
    look: Option<Res<Look>>,
    walker: Option<Single<Walks, Strolls>>,
    bike: Query<&Transform, With<Bike>>,
) {
    let Some(walker) = walker else { return };
    let (mut driver, mut place, mut velocity, mut wades, (works, kicks), climbs) =
        walker.into_inner();
    let push = if works || kicks { Push::default() } else { steps.0 };
    let seconds = time.delta_secs();
    let view = push.turns(driver.view, seconds);
    if view != driver.view {
        driver.view = view;
    }
    // Looking around with the mouse also turns what is ahead.
    let looks = view - look.map_or(0.0, |look| look.aside());
    let grip = footing.now().grip(place.translation);
    // He walks to the side of the bike by himself.
    let to_the_bike = climbs.zip(bike.iter().next());
    let way = to_the_bike.and_then(|(climbs, bike)| climbs.way(bike, place.translation));
    let asked = match way {
        Some(way) => (way * COMES).clamp_length_max(WALKING_SPEED).into(),
        None => push.velocity(looks),
    };
    let (x, z) = next_velocity((velocity.x, velocity.z), asked, grip, seconds);
    velocity.0 = Vec3::new(x, velocity.y, z);
    let runs = x.hypot(z) > f32::midpoint(WALKING_SPEED, RUNNING_SPEED);
    wades.set_if_neq(if runs { Wades::RUNNER } else { Wades::PERSON });
    // Beside his bike, he already looks where it points.
    let beside = to_the_bike.filter(|_| way.is_none_or(|way| way.length() < TURNS_AT));
    let ahead = match beside {
        Some((_, bike)) => Some(bike::heading(bike).xz()),
        None => (x.hypot(z) > TURNS_FROM).then_some(Vec2::new(x, z)),
    };
    if let Some(ahead) = ahead {
        let ahead = bike::looking(ahead);
        place.rotation = place.rotation.slerp(ahead, 1.0 - (-TURNING * seconds).exp());
    }
    let stands = standing(&shape, place.translation.x, place.translation.z);
    if place.translation.y < stands.y - FELL_THROUGH {
        place.translation = stands;
        velocity.y = 0.0;
    }
}

fn wait_for_the_driver(
    time: Res<Time>,
    parked: Query<(), (With<Bike>, With<OnStand>)>,
    mut clients: Query<&mut Client>,
) {
    if parked.is_empty() {
        return;
    }
    for mut client in &mut clients {
        client.comfort_mut().left_alone(time.delta_secs());
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use benskin_sim::comfort::Mood;
    use bevy::ecs::system::RunSystemOnce;

    use super::*;

    /// How the client feels after a minute on a bike that stands still.
    fn mood_after_a_minute(bike: impl Bundle) -> Mood {
        let mut world = World::new();
        let mut time = Time::<()>::default();
        time.advance_by(Duration::from_secs(1));
        world.insert_resource(time);
        world.spawn((Bike, bike));
        let client = world.spawn(Client::default()).id();
        for _ in 0..60 {
            world.run_system_once(wait_for_the_driver).unwrap();
        }
        world.get::<Client>(client).unwrap().mood()
    }

    #[test]
    fn a_client_loses_patience_only_when_left_alone() {
        assert_eq!(mood_after_a_minute(()), Mood::Calm);
        assert_eq!(mood_after_a_minute(OnStand), Mood::Worried);
    }

    #[test]
    fn the_map_follows_the_view_of_a_driver_on_foot_and_not_his_steps() {
        let mut world = World::new();
        world.spawn((Bike, Transform::default()));
        let ahead = |player: Player| player.ahead();
        assert!(world.run_system_once(ahead).unwrap().distance(Vec2::NEG_Y) < 1e-3);
        let body = Transform::from_rotation(Quat::from_rotation_y(2.0));
        world.spawn((OnFoot { view: std::f32::consts::FRAC_PI_2 }, body));
        assert!(world.run_system_once(ahead).unwrap().distance(Vec2::NEG_X) < 1e-3);
    }

    #[test]
    fn nobody_gets_off_a_bike_that_rides() {
        let bike = Transform::default();
        assert_eq!(offer(&bike, 5.0, None), None);
        assert_eq!(offer(&bike, 0.0, None), Some(Seat::GetOff));
    }

    #[test]
    fn he_gets_on_only_next_to_the_bike_wherever_he_got_off() {
        let bike = Transform::default();
        for at in places(Room::BIKE) {
            let walker = Transform::from_xyz(at.x, 0.4, at.y);
            assert_eq!(offer(&bike, 0.0, Some(&walker)), Some(Seat::GetOn));
        }
        assert_eq!(offer(&bike, 0.0, Some(&Transform::from_xyz(4.0, 0.4, 0.0))), None);
    }
}
