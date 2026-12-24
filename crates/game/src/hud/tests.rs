use std::time::Duration;

use avian3d::prelude::LinearVelocity;
use bevy::{
    gizmos::GizmoAsset,
    input::{
        InputPlugin,
        touch::{TouchInput, TouchPhase},
    },
    time::TimeUpdateStrategy,
    window::PrimaryWindow,
};

use super::*;
use super::{
    drawing::LINE_WIDTH,
    pinch::{PINCH_MEETS, REST_SECONDS, SWAP_HINT_SECONDS, SWAP_KEY, Thumbs, pinching},
};
use crate::bike::Bike;

const SCREEN: Vec2 = Vec2::new(844.0, 390.0);
/// From the smallest phone to the largest one, held sideways.
const PHONES: [Vec2; 4] =
    [Vec2::new(568.0, 320.0), Vec2::new(667.0, 375.0), SCREEN, Vec2::new(956.0, 440.0)];
const NOTHING: Learned = Learned { steer: false, accelerate: false, brake: false };
const LEFT_SWAPPED: [Halves; 2] = [Halves { swapped: false }, Halves { swapped: true }];

fn thumb_at(x: f32, y: f32) -> Finger {
    Finger { start: Vec2::new(x, y), position: Vec2::new(x, y) }
}

fn average(stroke: &Stroke) -> Vec2 {
    stroke.iter().sum::<Vec2>() / stroke.len() as f32
}

fn all_points(strokes: &[Stroke]) -> impl Iterator<Item = Vec2> {
    strokes.iter().flatten().copied()
}

#[test]
fn a_new_player_sees_how_to_steer_and_accelerate() {
    let strokes = hints(NOTHING, Halves::default(), &[], SCREEN);
    let (left, right): (Vec<_>, Vec<_>) =
        strokes.iter().partition(|stroke| average(stroke).x < SCREEN.x / 2.0);
    assert_eq!((left.len(), right.len()), (3, 2), "a mark with two arrows, and a press");
}

#[test]
fn the_hint_to_brake_comes_once_the_player_accelerates() {
    let learned = Learned { steer: true, accelerate: true, brake: false };
    let thumb = thumb_at(640.0, 250.0);
    let strokes = hints(learned, Halves::default(), &[thumb], SCREEN);
    let [arrow] = strokes.as_slice() else { panic!("{} strokes", strokes.len()) };
    assert!(arrow[1].y > arrow[0].y, "the arrow does not point down");
    assert!((arrow[0] - thumb.start).length() > MARK_RADIUS, "the thumb hides the arrow");
}

#[test]
fn a_player_who_used_every_gesture_sees_no_hint() {
    for halves in LEFT_SWAPPED {
        assert!(hints(Learned::ALL, halves, &[], SCREEN).is_empty());
    }
}

#[test]
fn swapped_halves_swap_the_hints() {
    let learned = Learned { steer: false, accelerate: true, brake: true };
    let side = |swapped| {
        let strokes = hints(learned, Halves { swapped }, &[], SCREEN);
        let left = all_points(&strokes).filter(|at| at.x < SCREEN.x / 2.0).count();
        (left > 0, left == all_points(&strokes).count())
    };
    assert_eq!(side(false), (true, true));
    assert_eq!(side(true), (false, false));
}

#[test]
fn hints_stay_away_from_the_notch_and_the_gesture_bar() {
    let brake = Learned { steer: false, accelerate: true, brake: false };
    for screen in PHONES {
        let corners = [thumb_at(0.0, 0.0), thumb_at(screen.x, screen.y)];
        for (learned, halves) in
            [NOTHING, brake].into_iter().flat_map(|it| LEFT_SWAPPED.map(|half| (it, half)))
        {
            for fingers in [&[][..], &corners] {
                let safe = Rect::new(SAFE_SIDE, 0.0, screen.x - SAFE_SIDE, screen.y - SAFE_BOTTOM);
                let strokes = hints(learned, halves, fingers, screen);
                let outside = all_points(&strokes).find(|at| !safe.contains(*at));
                assert_eq!(outside, None, "on a screen of {screen}");
            }
        }
    }
}

/// The hints leave the middle of the street clear, even on a phone held upright.
#[test]
fn hints_stay_on_the_half_of_their_gesture() {
    for screen in PHONES.into_iter().chain([Vec2::new(360.0, 740.0)]) {
        let learned = Learned { steer: false, accelerate: true, brake: true };
        let strokes = hints(learned, Halves::default(), &[], screen);
        assert!(all_points(&strokes).all(|at| (0.0..=screen.x / 2.0).contains(&at.x)));
    }
}

#[test]
fn the_mark_goes_around_the_thumb() {
    let at = Vec2::new(200.0, 100.0);
    assert!(ring(at, MARK_RADIUS).iter().all(|point| {
        let away = point.distance(at);
        (away - MARK_RADIUS).abs() < 0.01
    }));
}

/// The ticket allows 8% for the marks and the mini-map together, so the marks take half.
#[test]
fn two_marks_cover_less_than_half_of_what_the_controls_may_cover() {
    let disc = std::f32::consts::PI * (MARK_RADIUS + LINE_WIDTH).powi(2);
    let smallest = PHONES[0].x * PHONES[0].y;
    let share = 2.0 * disc / smallest;
    assert!(share < 0.08 / 2.0, "{share}");
}

#[test]
fn each_gesture_teaches_only_itself() {
    let ride = |throttle, steer| NOTHING.after(Controls { throttle, steer }, true);
    assert_eq!(ride(0.0, 0.0), NOTHING);
    assert_eq!(ride(0.0, 0.1), NOTHING);
    assert_eq!(ride(0.0, -0.5), Learned { steer: true, ..NOTHING });
    assert_eq!(ride(1.0, 0.0), Learned { accelerate: true, ..NOTHING });
    assert_eq!(ride(-1.0, 0.0), Learned { brake: true, ..NOTHING });
}

#[test]
fn a_gesture_stays_learned() {
    assert_eq!(Learned::ALL.after(Controls::default(), false), Learned::ALL);
    assert_eq!(Learned::ALL.after(Controls::default(), true), Learned::ALL);
}

#[test]
fn a_player_on_the_keyboard_needs_no_hint() {
    let controls = Controls { throttle: 1.0, steer: 0.0 };
    assert_eq!(NOTHING.after(controls, false), Learned::ALL);
    assert_eq!(NOTHING.after(Controls::default(), false), NOTHING);
}

#[test]
fn a_key_swaps_the_halves_and_swaps_them_back() {
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, InputPlugin))
        .init_resource::<Halves>()
        .add_systems(Update, swap_halves);
    let mut press = || {
        app.world_mut().resource_mut::<ButtonInput<KeyCode>>().press(SWAP_KEY);
        app.world_mut().run_schedule(Update);
        app.world_mut().resource_mut::<ButtonInput<KeyCode>>().reset_all();
        app.world().resource::<Halves>().swapped
    };
    assert!(press());
    assert!(!press());
}

fn slide(from: f32, to: f32) -> Finger {
    Finger { start: Vec2::new(from, 270.0), position: Vec2::new(to, 270.0) }
}

#[test]
fn two_thumbs_that_slide_together_pinch_whatever_their_order() {
    let (left, right) = (slide(160.0, 380.0), slide(690.0, 480.0));
    assert_eq!(pinching(&[left, right], SCREEN.x), Some(100.0));
    assert_eq!(pinching(&[right, left], SCREEN.x), Some(100.0));
}

#[test]
fn steering_while_the_other_thumb_rests_is_no_pinch() {
    assert_eq!(pinching(&[slide(160.0, 600.0), slide(690.0, 680.0)], SCREEN.x), None);
    assert_eq!(pinching(&[slide(160.0, 170.0), slide(690.0, 200.0)], SCREEN.x), None);
}

#[test]
fn thumbs_that_slide_apart_do_not_pinch() {
    assert_eq!(pinching(&[slide(400.0, 160.0), slide(440.0, 690.0)], SCREEN.x), None);
}

#[test]
fn a_pinch_takes_two_thumbs_from_both_halves() {
    let (left, right) = (slide(160.0, 380.0), slide(690.0, 480.0));
    assert_eq!(pinching(&[left], SCREEN.x), None);
    assert_eq!(pinching(&[left, right, slide(100.0, 100.0)], SCREEN.x), None);
    assert_eq!(pinching(&[slide(20.0, 100.0), slide(300.0, 200.0)], SCREEN.x), None);
}

#[test]
fn resting_thumbs_wait_as_long_as_the_hint_to_swap_shows() {
    let rested = Thumbs::Resting(REST_SECONDS);
    assert_eq!(rested.next(true, true, true, 0.1), Thumbs::Resting(REST_SECONDS + 0.1));
    assert_eq!(rested.next(true, true, false, 0.1), Thumbs::Riding);
}

#[test]
fn a_thumb_that_lifts_ends_the_wait() {
    assert_eq!(Thumbs::Resting(0.1).next(false, true, false, 0.1), Thumbs::Riding);
}

/// The thumbs meet before they run out of room, from where the hints ask them to land.
#[test]
fn a_pinch_fits_on_every_phone() {
    for screen in PHONES.into_iter().chain([Vec2::new(360.0, 740.0)]) {
        let [left, right] = [true, false].map(|left| hint_place(None, left, screen).x);
        let middle = screen.x / 2.0;
        let thumbs = [slide(left, middle - 10.0), slide(right, middle + 10.0)];
        let apart = pinching(&thumbs, screen.x);
        assert!(apart.is_some_and(|apart| apart <= PINCH_MEETS), "{apart:?} on {screen}");
    }
}

#[test]
fn the_hint_to_swap_points_each_thumb_to_the_other() {
    let [_, left, _, right] = swap_hint(SCREEN);
    assert!(left[1].x > left[0].x && left[1].x < SCREEN.x / 2.0);
    assert!(right[1].x < right[0].x && right[1].x > SCREEN.x / 2.0);
}

#[test]
fn the_hint_to_swap_stays_in_the_safe_part_of_the_screen() {
    for screen in PHONES {
        let safe = Rect::new(SAFE_SIDE, 0.0, screen.x - SAFE_SIDE, screen.y - SAFE_BOTTOM);
        let strokes = swap_hint(screen);
        assert_eq!(all_points(&strokes).find(|at| !safe.contains(*at)), None);
    }
}

#[test]
fn the_hint_to_swap_waits_for_a_stop_after_the_other_gestures() {
    assert!(SwapHint::default().shows(Learned::ALL, 0.0));
    assert!(!SwapHint::default().shows(Learned::ALL, 5.0));
    assert!(!SwapHint::default().shows(Learned { brake: false, ..Learned::ALL }, 0.0));
    assert!(!SwapHint::DONE.shows(Learned::ALL, 0.0));
}

/// A stopped bike whose player knows every other gesture.
fn hint_app(controls: Controls) -> App {
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, InputPlugin))
        .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(100)))
        .insert_resource(controls)
        .insert_resource(Learned::ALL)
        .init_resource::<SwapHint>()
        .add_systems(Update, time_swap_hint);
    app.world_mut().spawn((Bike, LinearVelocity::default()));
    app.update();
    app
}

#[test]
fn the_hint_to_swap_goes_away_after_three_seconds() {
    let mut app = hint_app(Controls::default());
    let shows = |app: &App| app.world().resource::<SwapHint>().shows(Learned::ALL, 0.0);
    (0..28).for_each(|_| app.update());
    assert!(shows(&app));
    (0..4).for_each(|_| app.update());
    assert!(!shows(&app));
}

#[test]
fn a_player_on_the_keyboard_never_sees_the_hint_to_swap() {
    let app = hint_app(Controls { throttle: 1.0, steer: 0.0 });
    assert_eq!(*app.world().resource::<SwapHint>(), SwapHint::DONE);
}

/// The plugin as the game runs it, with a stopped bike and a player who knows each gesture.
fn hud_app() -> App {
    let mut app = App::new();
    app.init_resource::<Assets<Mesh>>()
        .init_resource::<Assets<StandardMaterial>>()
        .init_resource::<Assets<GizmoAsset>>()
        .init_resource::<Controls>()
        .add_plugins((MinimalPlugins, TransformPlugin, InputPlugin, HudPlugin))
        .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(100)))
        .insert_resource(Learned::ALL);
    app.world_mut().spawn((Bike, LinearVelocity::default()));
    app.world_mut().spawn((PrimaryWindow, Window::default()));
    app.finish();
    app.cleanup();
    app
}

#[test]
fn the_game_counts_how_long_the_hint_to_swap_shows() {
    let mut app = hud_app();
    (0..40).for_each(|_| app.update());
    assert!(app.world().resource::<SwapHint>().0 >= SWAP_HINT_SECONDS);
}

/// The hint asks the player to rest both thumbs, so the bike must not leave meanwhile.
#[test]
fn the_bike_waits_while_the_hint_to_swap_shows() {
    let mut app = hud_app();
    app.update();
    let mut windows = app.world_mut().query_filtered::<Entity, With<PrimaryWindow>>();
    let window = windows.single(app.world()).unwrap();
    for (id, x) in [(1, 160.0), (2, 1000.0)] {
        let (phase, position) = (TouchPhase::Started, Vec2::new(x, 270.0));
        app.world_mut().write_message(TouchInput { phase, position, window, force: None, id });
    }
    for _ in 0..20 {
        app.insert_resource(Controls { throttle: 1.0, steer: 0.0 });
        app.update();
    }
    assert_eq!(*app.world().resource::<Controls>(), Controls::default());
}

#[test]
fn a_player_who_pinches_needs_no_hint_to_swap() {
    let mut app = hud_app();
    app.update();
    let mut windows = app.world_mut().query_filtered::<(Entity, &Window), With<PrimaryWindow>>();
    let (window, width) = windows.single(app.world()).map(|(it, w)| (it, w.width())).unwrap();
    let mut slide = |phase, inwards: f32| {
        for (id, x) in [(1, 160.0 + inwards), (2, width - 160.0 - inwards)] {
            let position = Vec2::new(x, 270.0);
            app.world_mut().write_message(TouchInput { phase, position, window, force: None, id });
        }
        app.update();
    };
    slide(TouchPhase::Started, 0.0);
    slide(TouchPhase::Moved, width / 2.0 - 200.0);
    assert!(app.world().resource::<Halves>().swapped);
    assert_eq!(*app.world().resource::<SwapHint>(), SwapHint::DONE);
}
