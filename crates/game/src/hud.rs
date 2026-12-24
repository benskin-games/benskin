//! What the player sees over the street: a light mark under each thumb, and the hints of the
//! first rides. Two thumbs that slide together swap the halves. The only button is in
//! `settings_page`.

mod words;

use std::f32::consts::TAU;

use avian3d::prelude::LinearVelocity;
use bevy::{
    app::RunFixedMainLoopSystems,
    camera::CameraUpdateSystems,
    input::touch::{Touch, Touches},
    prelude::*,
    transform::TransformSystems,
    window::PrimaryWindow,
};

use crate::{
    bike::{Bike, Controls},
    dashboard::Dashboard,
    look::Device,
    mirror::{Eye, not_mirrored},
    on_foot::{OnFoot, on_the_bike},
    settings_page::riding,
    sign::SignPlugin,
    touch::{Halves, OnButtons},
    view::CREAM,
};

pub use words::HintWordsPlugin;

/// Radius of the mark under a thumb. All sizes here are in logical pixels.
const MARK_RADIUS: f32 = 30.0;
const LINE_WIDTH: f32 = 2.0;
/// Light enough to see the street through it.
const OPACITY: f32 = 0.6;

/// Nothing is drawn closer to the sides or to the bottom than this: a notch, a rounded corner
/// and the system's gesture bar are there.
const SAFE_SIDE: f32 = 72.0;
const SAFE_BOTTOM: f32 = 28.0;

/// How far each arrow of a hint reaches.
const ARROW: f32 = 40.0;
const ARROW_HEAD: f32 = 10.0;
/// Room between the middle of a thumb and an arrow beside it, so the thumb never hides it.
const BESIDE: f32 = MARK_RADIUS + 14.0;
/// The furthest that a hint goes from its middle.
const REACH: f32 = BESIDE + ARROW;
/// The mark of a hint that asks to press.
const PRESS_RADIUS: f32 = 10.0;

/// Steering this far, out of 1, shows that the player knows the gesture.
const STEERED: f32 = 0.3;

/// Swaps what the two halves of the screen do, as the settings page does.
const SWAP_KEY: KeyCode = KeyCode::F2;

/// How far each thumb slides towards the other one to swap the halves. No other gesture asks
/// both thumbs for this.
const PINCH_SLIDE: f32 = 60.0;
/// Two thumbs this far apart, from middle to middle, nearly touch.
const PINCH_MEETS: f32 = 130.0;
/// The bike must be slower than this to swap the halves, in metres per second. The thumb that
/// accelerates makes it roll a little before the pinch begins.
const PINCH_SPEED: f32 = 3.0;

/// Two thumbs that land within this time land together, in seconds.
const TOGETHER: f32 = 0.2;
/// How long two thumbs that land together may rest before the bike starts, in seconds.
const REST_SECONDS: f32 = 1.0;

/// How long the player sees the hint to swap the halves, in seconds. It shows only once.
const SWAP_HINT_SECONDS: f32 = 3.0;
/// A bike slower than this has stopped, in metres per second.
const STOPPED: f32 = 0.1;

/// The gestures that the player has already used.
#[derive(Resource, Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Learned {
    steer: bool,
    accelerate: bool,
    brake: bool,
}

impl Learned {
    /// Every gesture learned: no hint shows.
    pub const ALL: Self = Self { steer: true, accelerate: true, brake: true };

    /// Remembers what `controls` shows. A player on the keyboard needs no hint for the thumbs.
    fn after(self, controls: Controls, touching: bool) -> Self {
        if !touching {
            return if controls == Controls::default() { self } else { Self::ALL };
        }
        Self {
            steer: self.steer || controls.steer.abs() >= STEERED,
            accelerate: self.accelerate || controls.throttle > 0.0,
            brake: self.brake || controls.throttle < 0.0,
        }
    }
}

/// Whether the thumbs need the lower corners of the screen: on a touchscreen always, and with a
/// gamepad while the hints show there.
pub(crate) fn thumbs_need_the_corners(device: Device, learned: Learned) -> bool {
    device == Device::Touch || (device.shows_hints() && learned != Learned::ALL)
}

/// How long the player has seen the hint to swap the halves, in seconds.
#[derive(Resource, Debug, Clone, Copy, Default, PartialEq)]
struct SwapHint(f32);

impl SwapHint {
    const DONE: Self = Self(SWAP_HINT_SECONDS);

    /// The hint waits for a stop after the player has used every other gesture.
    fn shows(self, learned: Learned, speed: f32) -> bool {
        self.0 < SWAP_HINT_SECONDS && learned == Learned::ALL && speed.abs() < STOPPED
    }
}

/// Lines drawn over the street, never behind an object.
#[derive(Default, Reflect, GizmoConfigGroup)]
struct Overlay;

/// The marks, the hints, the option that swaps the halves, and the signs above the clients.
pub struct HudPlugin;

impl Plugin for HudPlugin {
    fn build(&self, app: &mut App) {
        let config = GizmoConfig { depth_bias: -1.0, render_layers: not_mirrored(), ..default() };
        app.add_plugins(SignPlugin)
            .insert_gizmo_config(Overlay, config)
            .init_resource::<Halves>()
            .init_resource::<Learned>()
            .init_resource::<SwapHint>()
            .init_resource::<Device>()
            .init_resource::<Dashboard>()
            // After the input is read, and before the bike moves.
            .add_systems(
                RunFixedMainLoop,
                pinch
                    .in_set(RunFixedMainLoopSystems::BeforeFixedMainLoop)
                    .run_if(riding)
                    .run_if(on_the_bike),
            )
            .add_systems(
                Update,
                (
                    swap_halves,
                    (learn, time_swap_hint).chain().run_if(riding).run_if(on_the_bike),
                    fit_lines_to_screen,
                ),
            )
            .add_systems(
                PostUpdate,
                draw.after(TransformSystems::Propagate).after(CameraUpdateSystems).run_if(riding),
            );
    }
}

fn swap_halves(keys: Res<ButtonInput<KeyCode>>, mut halves: ResMut<Halves>) {
    if keys.just_pressed(SWAP_KEY) {
        halves.swapped = !halves.swapped;
    }
}

/// What the thumbs do, from the first one that lands until all of them lift.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
enum Thumbs {
    #[default]
    Lifted,
    /// One landed on a stopped bike this many seconds ago.
    First(f32),
    /// Two landed together on a stopped bike this many seconds ago. The bike waits, because
    /// they may be about to pinch.
    Resting(f32),
    Riding,
    /// They swapped the halves. The bike ignores them, or the new halves would make it jump.
    Pinched,
}

impl Thumbs {
    /// `stopped` tells whether the bike stands still, and `invited` whether the player sees the
    /// hint to swap: the bike waits as long as that hint shows.
    fn next(self, both: bool, stopped: bool, invited: bool, seconds: f32) -> Self {
        match self {
            Self::Lifted if !stopped => Self::Riding,
            Self::Lifted | Self::First(_) if both => Self::Resting(0.0),
            Self::Lifted => Self::First(0.0),
            Self::First(since) if since + seconds <= TOGETHER => Self::First(since + seconds),
            Self::Resting(since) if both && (invited || since + seconds <= REST_SECONDS) => {
                Self::Resting(since + seconds)
            }
            Self::First(_) | Self::Resting(_) | Self::Riding => Self::Riding,
            Self::Pinched => Self::Pinched,
        }
    }
}

/// Two thumbs that slide together swap the halves.
fn pinch(
    time: Res<Time>,
    (touches, on_buttons): (Res<Touches>, Option<Res<OnButtons>>),
    window: Single<&Window, With<PrimaryWindow>>,
    bike: Single<&LinearVelocity, With<Bike>>,
    mut thumbs: Local<Thumbs>,
    (mut controls, mut halves): (ResMut<Controls>, ResMut<Halves>),
    (mut learned, mut hint): (ResMut<Learned>, ResMut<SwapHint>),
) {
    let on_buttons = on_buttons.as_ref().map_or(&[][..], |on_buttons| &on_buttons.fingers);
    let riding = touches.iter().filter(|touch| !on_buttons.contains(&touch.id()));
    let fingers: Vec<Finger> = riding.map(Finger::of).collect();
    if fingers.is_empty() {
        *thumbs = Thumbs::Lifted;
        return;
    }
    // A thumb that brakes also drifts towards the middle, and the brake always wins.
    if *thumbs != Thumbs::Pinched && controls.throttle < 0.0 {
        *thumbs = Thumbs::Riding;
        return;
    }
    let speed = bike.length();
    let both = on_both_halves(&fingers, window.width()).is_some();
    let invited = hint.shows(*learned, speed);
    *thumbs = thumbs.next(both, speed < STOPPED, invited, time.delta_secs());
    if matches!(*thumbs, Thumbs::Resting(_) | Thumbs::Pinched) {
        *controls = Controls::default();
    }
    if *thumbs == Thumbs::Pinched || speed >= PINCH_SPEED {
        return;
    }
    let Some(apart) = pinching(&fingers, window.width()) else { return };
    *controls = Controls::default();
    if apart <= PINCH_MEETS {
        *thumbs = Thumbs::Pinched;
        halves.swapped = !halves.swapped;
        // The hints come back on their new sides, which shows that the swap worked.
        *learned = Learned::default();
        *hint = SwapHint::DONE;
    }
}

/// The left and the right thumb, when two fingers landed on a half each.
fn on_both_halves(fingers: &[Finger], width: f32) -> Option<(Finger, Finger)> {
    let &[one, other] = fingers else { return None };
    let (left, right) = if one.start.x < other.start.x { (one, other) } else { (other, one) };
    let middle = width / 2.0;
    (left.start.x < middle && right.start.x >= middle).then_some((left, right))
}

/// How far apart two thumbs are, once each has slid from its own half towards the other.
fn pinching(fingers: &[Finger], width: f32) -> Option<f32> {
    let (left, right) = on_both_halves(fingers, width)?;
    let slid = left.position.x - left.start.x >= PINCH_SLIDE
        && right.start.x - right.position.x >= PINCH_SLIDE;
    slid.then(|| left.position.distance(right.position))
}

/// A player on the keyboard has a key for this, and only thumbs pinch, so they need no hint.
fn time_swap_hint(
    time: Res<Time>,
    controls: Res<Controls>,
    touches: Res<Touches>,
    device: Option<Res<Device>>,
    learned: Res<Learned>,
    bike: Single<&LinearVelocity, With<Bike>>,
    mut hint: ResMut<SwapHint>,
) {
    let touchscreen = device.map_or(Device::Touch, |device| *device) == Device::Touch;
    if !touchscreen || (touches.iter().next().is_none() && *controls != Controls::default()) {
        *hint = SwapHint::DONE;
    } else if hint.shows(*learned, bike.length()) {
        hint.0 += time.delta_secs();
    }
}

fn learn(controls: Res<Controls>, device: Option<Res<Device>>, mut learned: ResMut<Learned>) {
    let touches = device.is_none_or(|device| device.gestures());
    let next = learned.after(*controls, touches);
    learned.set_if_neq(next);
}

/// One finger on the screen.
#[derive(Debug, Clone, Copy)]
struct Finger {
    start: Vec2,
    position: Vec2,
}

impl Finger {
    fn of(touch: &Touch) -> Self {
        Self { start: touch.start_position(), position: touch.position() }
    }
}

fn fingers(touches: &Touches) -> Vec<Finger> {
    touches.iter().map(Finger::of).collect()
}

/// A line through these points of the screen.
type Stroke = Vec<Vec2>;

/// How fast the bike goes, and whether the driver is off it.
type Ride<'w, 's> =
    (Single<'w, 's, &'static LinearVelocity, With<Bike>>, Query<'w, 's, (), With<OnFoot>>);

fn draw(
    mut gizmos: Gizmos<Overlay>,
    (touches, halves): (Res<Touches>, Res<Halves>),
    (device, learned, hint): (Res<Device>, Res<Learned>, Res<SwapHint>),
    dashboard: Res<Dashboard>,
    (bike, walkers): Ride,
    window: Single<&Window, With<PrimaryWindow>>,
    camera: Single<(&Camera, &GlobalTransform), Eye>,
) {
    let fingers = fingers(&touches);
    let (camera, place) = *camera;
    let color = CREAM.with_alpha(OPACITY);
    // Each stroke lies just in front of the camera, where nothing hides it.
    let in_front = |at: Vec2| Some(camera.viewport_to_world(place, at).ok()?.get_point(1.0));
    let marks = fingers.iter().map(|finger| ring(finger.position, MARK_RADIUS));
    let under_thumbs = if *device == Device::Touch { &fingers[..] } else { &[][..] };
    // The hints are about the bike.
    let rides = walkers.is_empty();
    let mut hints = if rides && dashboard.hints && device.shows_hints() {
        hints(*learned, *halves, under_thumbs, window.size())
    } else {
        Vec::new()
    };
    let teaches = rides && dashboard.hints && *device == Device::Touch;
    if teaches && hint.shows(*learned, bike.length()) {
        hints.extend(swap_hint(window.size()));
    }
    for stroke in marks.chain(hints) {
        gizmos.linestrip(stroke.into_iter().filter_map(in_front), color);
    }
}

/// Lines are as thin on a sharp screen as on an ordinary one.
fn fit_lines_to_screen(
    mut store: ResMut<GizmoConfigStore>,
    window: Single<&Window, (With<PrimaryWindow>, Changed<Window>)>,
) {
    store.config_mut::<Overlay>().0.line.width = LINE_WIDTH * window.scale_factor();
}

fn hints(learned: Learned, halves: Halves, fingers: &[Finger], screen: Vec2) -> Vec<Stroke> {
    let mut strokes = Vec::new();
    let middle = screen.x / 2.0;
    let on = |left: bool| fingers.iter().find(|finger| (finger.start.x < middle) == left);

    let steers_on_left = !halves.swapped;
    if !learned.steer {
        let thumb = on(steers_on_left);
        let at = hint_place(thumb, steers_on_left, screen);
        strokes.extend(thumb.is_none().then(|| ring(at, MARK_RADIUS)));
        strokes.extend([Vec2::NEG_X, Vec2::X].map(|side| arrow(at + side * BESIDE, side)));
    }

    let thumb = on(!steers_on_left);
    let at = hint_place(thumb, !steers_on_left, screen);
    if !learned.accelerate {
        strokes.extend([ring(at, MARK_RADIUS), ring(at, PRESS_RADIUS)]);
    } else if !learned.brake {
        let inwards = if steers_on_left { Vec2::NEG_X } else { Vec2::X };
        strokes.extend(thumb.is_none().then(|| ring(at, MARK_RADIUS)));
        strokes.push(arrow(at + inwards * BESIDE, Vec2::Y));
    }
    strokes
}

/// A mark on each half, with an arrow towards the other one.
fn swap_hint(screen: Vec2) -> [Stroke; 4] {
    let left = hint_place(None, true, screen);
    let right = hint_place(None, false, screen);
    [
        ring(left, MARK_RADIUS),
        arrow(left + Vec2::X * BESIDE, Vec2::X),
        ring(right, MARK_RADIUS),
        arrow(right + Vec2::NEG_X * BESIDE, Vec2::NEG_X),
    ]
}

/// The middle of a hint: where the thumb landed, or where it rests before it lands. The hint
/// stays on its half, inside the safe part of the screen.
fn hint_place(thumb: Option<&Finger>, left: bool, screen: Vec2) -> Vec2 {
    let resting = Vec2::new(if left { 0.0 } else { screen.x }, screen.y);
    let wish = thumb.map_or(resting, |finger| finger.start);
    let from_edge = if left { wish.x } else { screen.x - wish.x };
    let from_edge = from_edge.max(SAFE_SIDE + REACH).min(screen.x / 2.0 - REACH);
    Vec2::new(
        if left { from_edge } else { screen.x - from_edge },
        wish.y.max(REACH).min(screen.y - SAFE_BOTTOM - REACH),
    )
}

fn ring(middle: Vec2, radius: f32) -> Stroke {
    const SIDES: u16 = 32;
    (0..=SIDES)
        .map(|side| TAU * f32::from(side) / f32::from(SIDES))
        .map(|angle| middle + Vec2::from_angle(angle) * radius)
        .collect()
}

fn arrow(from: Vec2, direction: Vec2) -> Stroke {
    let tip = from + direction * ARROW;
    let head = |side: Vec2| tip + (side - direction) * ARROW_HEAD;
    vec![from, tip, head(direction.perp()), tip, head(-direction.perp())]
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use bevy::{
        gizmos::GizmoAsset,
        input::{
            InputPlugin,
            touch::{TouchInput, TouchPhase},
        },
        time::TimeUpdateStrategy,
    };

    use super::*;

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
                    let safe =
                        Rect::new(SAFE_SIDE, 0.0, screen.x - SAFE_SIDE, screen.y - SAFE_BOTTOM);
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
        let mut windows =
            app.world_mut().query_filtered::<(Entity, &Window), With<PrimaryWindow>>();
        let (window, width) = windows.single(app.world()).map(|(it, w)| (it, w.width())).unwrap();
        let mut slide = |phase, inwards: f32| {
            for (id, x) in [(1, 160.0 + inwards), (2, width - 160.0 - inwards)] {
                let position = Vec2::new(x, 270.0);
                app.world_mut().write_message(TouchInput {
                    phase,
                    position,
                    window,
                    force: None,
                    id,
                });
            }
            app.update();
        };
        slide(TouchPhase::Started, 0.0);
        slide(TouchPhase::Moved, width / 2.0 - 200.0);
        assert!(app.world().resource::<Halves>().swapped);
        assert_eq!(*app.world().resource::<SwapHint>(), SwapHint::DONE);
    }
}
