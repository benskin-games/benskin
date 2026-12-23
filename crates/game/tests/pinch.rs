//! Slides two thumbs together to swap the left and right halves, without a window.

use std::time::Duration;

use avian3d::prelude::*;
use benskin::{
    SimulationPlugin,
    bike::{Bike, Controls},
    ground::Shape,
    hud::{HudPlugin, Learned},
    touch::Halves,
    view::ViewPlugin,
};
use benskin_sim::relief::Relief;
use bevy::{
    gizmos::GizmoAsset,
    input::{
        InputPlugin,
        touch::{TouchInput, TouchPhase},
    },
    prelude::*,
    time::TimeUpdateStrategy,
    window::{PrimaryWindow, WindowResolution},
};

const LEFT: u64 = 1;
const RIGHT: u64 = 2;
/// Where the thumbs rest on a screen of 844 x 390.
const LEFT_REST: f32 = 160.0;
const RIGHT_REST: f32 = 684.0;
const MIDDLE: f32 = 422.0;

/// The whole game but its window, on flat ground.
fn new_app() -> App {
    let mut app = App::new();
    app.init_resource::<Assets<Mesh>>()
        .init_resource::<Assets<StandardMaterial>>()
        .init_resource::<Assets<GizmoAsset>>();
    app.add_plugins((MinimalPlugins, TransformPlugin, InputPlugin))
        .add_plugins((SimulationPlugin, ViewPlugin, HudPlugin))
        .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(16)))
        .insert_resource(Shape(Relief::flat()));
    app.world_mut().spawn((
        PrimaryWindow,
        Window { resolution: WindowResolution::new(844, 390), ..default() },
    ));
    app.finish();
    app.cleanup();
    app.update();
    app
}

fn touch(app: &mut App, id: u64, phase: TouchPhase, x: f32) {
    touch_at(app, id, phase, Vec2::new(x, 270.0));
}

fn touch_at(app: &mut App, id: u64, phase: TouchPhase, position: Vec2) {
    let world = app.world_mut();
    let mut windows = world.query_filtered::<Entity, With<PrimaryWindow>>();
    let window = windows.single(world).unwrap_or(Entity::PLACEHOLDER);
    world.write_message(TouchInput { phase, position, window, force: None, id });
}

fn frames(app: &mut App, count: u32) {
    (0..count).for_each(|_| app.update());
}

fn land(app: &mut App) {
    touch(app, LEFT, TouchPhase::Started, LEFT_REST);
    touch(app, RIGHT, TouchPhase::Started, RIGHT_REST);
    app.update();
}

/// Lands both thumbs and slides them at once.
fn pinch(app: &mut App) {
    land(app);
    slide(app);
}

/// Slides both thumbs in 20 frames, a third of a second, until 60 pixels are left between them.
fn slide(app: &mut App) {
    for step in 1..=20u8 {
        let share = f32::from(step) / 20.0;
        touch(app, LEFT, TouchPhase::Moved, LEFT_REST.lerp(MIDDLE - 30.0, share));
        touch(app, RIGHT, TouchPhase::Moved, RIGHT_REST.lerp(MIDDLE + 30.0, share));
        app.update();
    }
}

fn lift(app: &mut App) {
    touch(app, LEFT, TouchPhase::Ended, MIDDLE - 30.0);
    touch(app, RIGHT, TouchPhase::Ended, MIDDLE + 30.0);
    app.update();
}

fn swapped(app: &App) -> bool {
    app.world().resource::<Halves>().swapped
}

fn bike(app: &mut App) -> (Vec3, f32) {
    let world = app.world_mut();
    let mut bikes = world.query_filtered::<(&Transform, &LinearVelocity), With<Bike>>();
    let found = bikes.single(world).map(|(place, speed)| (place.translation, speed.length()));
    found.unwrap_or((Vec3::NAN, f32::NAN))
}

#[test]
fn a_pinch_swaps_the_halves_of_a_stopped_bike() {
    let mut app = new_app();
    pinch(&mut app);
    assert!(swapped(&app));
}

#[test]
fn a_second_pinch_swaps_them_back() {
    let mut app = new_app();
    pinch(&mut app);
    lift(&mut app);
    frames(&mut app, 60);
    pinch(&mut app);
    assert!(!swapped(&app));
}

/// Or thumbs that stay down would swap again and again, and the bike would jump.
#[test]
fn the_bike_ignores_both_thumbs_until_they_lift() {
    let mut app = new_app();
    pinch(&mut app);
    frames(&mut app, 120);
    assert!(swapped(&app));
    let (_, speed) = bike(&mut app);
    assert!(speed < 0.05, "the bike rolls at {speed} m/s");
}

#[test]
fn a_pinch_rolls_the_bike_less_than_a_metre() {
    let mut app = new_app();
    let (before, _) = bike(&mut app);
    pinch(&mut app);
    lift(&mut app);
    frames(&mut app, 120);
    let rolled = bike(&mut app).0.distance(before);
    assert!(rolled < 1.0, "the bike rolled {rolled} m");
}

#[test]
fn the_left_thumb_accelerates_after_a_pinch() {
    let mut app = new_app();
    pinch(&mut app);
    lift(&mut app);
    touch(&mut app, LEFT, TouchPhase::Started, LEFT_REST);
    app.update();
    assert_eq!(*app.world().resource::<Controls>(), Controls { throttle: 1.0, steer: 0.0 });
}

/// They show on their new sides, so the player sees that the swap worked.
#[test]
fn the_hints_come_back_after_a_pinch() {
    let mut app = new_app();
    pinch(&mut app);
    lift(&mut app);
    assert_eq!(*app.world().resource::<Learned>(), Learned::default());
}

#[test]
fn a_pinch_at_speed_does_nothing() {
    let mut app = new_app();
    touch(&mut app, RIGHT, TouchPhase::Started, RIGHT_REST);
    frames(&mut app, 120);
    let (_, speed) = bike(&mut app);
    assert!(speed > 5.0, "the bike only rides at {speed} m/s");
    touch(&mut app, LEFT, TouchPhase::Started, LEFT_REST);
    app.update();
    touch(&mut app, LEFT, TouchPhase::Moved, MIDDLE - 30.0);
    touch(&mut app, RIGHT, TouchPhase::Moved, MIDDLE + 30.0);
    app.update();
    assert!(!swapped(&app));
    assert_eq!(app.world().resource::<Controls>().throttle, 1.0);
}

/// A thumb that brakes also drifts towards the middle. The brake must hold, and nothing swaps.
#[test]
fn a_brake_is_never_a_pinch() {
    let mut app = new_app();
    touch(&mut app, LEFT, TouchPhase::Started, LEFT_REST);
    touch(&mut app, RIGHT, TouchPhase::Started, RIGHT_REST);
    app.update();
    touch(&mut app, LEFT, TouchPhase::Moved, MIDDLE - 30.0);
    touch_at(&mut app, RIGHT, TouchPhase::Moved, Vec2::new(MIDDLE + 30.0, 310.0));
    app.update();
    assert_eq!(app.world().resource::<Controls>().throttle, -1.0);
    assert!(!swapped(&app));
}

#[test]
fn thumbs_that_stay_far_apart_do_not_swap() {
    let mut app = new_app();
    touch(&mut app, LEFT, TouchPhase::Started, LEFT_REST);
    touch(&mut app, RIGHT, TouchPhase::Started, RIGHT_REST);
    app.update();
    touch(&mut app, LEFT, TouchPhase::Moved, LEFT_REST + 80.0);
    touch(&mut app, RIGHT, TouchPhase::Moved, RIGHT_REST - 80.0);
    frames(&mut app, 10);
    assert!(!swapped(&app));
}

/// Without this, the hints would stay on the screen for ever.
#[test]
fn the_game_remembers_a_gesture_that_the_player_used() {
    let mut app = new_app();
    touch(&mut app, RIGHT, TouchPhase::Started, RIGHT_REST);
    frames(&mut app, 2);
    assert_ne!(*app.world().resource::<Learned>(), Learned::default());
}

/// A game whose bike has settled on the ground. A frame lasts 16 ms.
fn stopped_app() -> App {
    let mut app = new_app();
    frames(&mut app, 60);
    app
}

/// The hint shows two resting thumbs, so many players rest them before they slide.
#[test]
fn thumbs_that_rest_before_they_slide_still_swap() {
    let mut app = stopped_app();
    let (before, _) = bike(&mut app);
    land(&mut app);
    frames(&mut app, 50);
    slide(&mut app);
    assert!(swapped(&app));
    let rolled = bike(&mut app).0.distance(before);
    assert!(rolled < 1.0, "the bike rolled {rolled} m");
}

#[test]
fn thumbs_that_land_one_just_after_the_other_still_wait() {
    for (first, second) in
        [((LEFT, LEFT_REST), (RIGHT, RIGHT_REST)), ((RIGHT, RIGHT_REST), (LEFT, LEFT_REST))]
    {
        let mut app = stopped_app();
        touch(&mut app, first.0, TouchPhase::Started, first.1);
        frames(&mut app, 8);
        touch(&mut app, second.0, TouchPhase::Started, second.1);
        frames(&mut app, 50);
        slide(&mut app);
        assert!(swapped(&app), "finger {} landed first", first.0);
    }
}

/// Or a player who only wants to ride would never leave.
#[test]
fn thumbs_that_keep_resting_start_the_bike() {
    let mut app = stopped_app();
    land(&mut app);
    frames(&mut app, 70);
    assert_eq!(app.world().resource::<Controls>().throttle, 1.0);
}

#[test]
fn a_thumb_that_accelerates_alone_never_waits() {
    let mut app = stopped_app();
    touch(&mut app, RIGHT, TouchPhase::Started, RIGHT_REST);
    app.update();
    assert_eq!(app.world().resource::<Controls>().throttle, 1.0);
}

/// Most starts look like this: one thumb already steers, then the other one accelerates.
#[test]
fn a_thumb_that_joins_a_resting_one_never_waits() {
    let mut app = stopped_app();
    touch(&mut app, LEFT, TouchPhase::Started, LEFT_REST);
    frames(&mut app, 30);
    touch(&mut app, RIGHT, TouchPhase::Started, RIGHT_REST);
    app.update();
    assert_eq!(app.world().resource::<Controls>().throttle, 1.0);
}

#[test]
fn thumbs_that_land_together_at_speed_never_wait() {
    let mut app = stopped_app();
    touch(&mut app, RIGHT, TouchPhase::Started, RIGHT_REST);
    frames(&mut app, 120);
    touch(&mut app, RIGHT, TouchPhase::Ended, RIGHT_REST);
    app.update();
    land(&mut app);
    assert_eq!(app.world().resource::<Controls>().throttle, 1.0);
}

#[test]
fn a_brake_ends_the_wait() {
    let mut app = stopped_app();
    land(&mut app);
    touch_at(&mut app, RIGHT, TouchPhase::Moved, Vec2::new(RIGHT_REST, 310.0));
    app.update();
    assert_eq!(app.world().resource::<Controls>().throttle, -1.0);
    touch(&mut app, RIGHT, TouchPhase::Moved, RIGHT_REST);
    app.update();
    assert_eq!(app.world().resource::<Controls>().throttle, 1.0);
}
