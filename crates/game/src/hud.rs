//! What the player sees over the street: a light mark under each thumb, and the hints of the
//! first rides. Nothing here is a button.

use std::f32::consts::TAU;

use bevy::{
    camera::CameraUpdateSystems, input::touch::Touches, prelude::*, transform::TransformSystems,
    window::PrimaryWindow,
};

use crate::{bike::Controls, sign::SignPlugin, touch::Halves, view::CREAM};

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

/// Swaps what the two halves of the screen do. No menu has this option yet (#30).
const SWAP_KEY: KeyCode = KeyCode::F2;

/// The gestures that the player has already used.
#[derive(Resource, Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Learned {
    steer: bool,
    accelerate: bool,
    brake: bool,
}

impl Learned {
    const ALL: Self = Self { steer: true, accelerate: true, brake: true };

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

/// Lines drawn over the street, never behind an object.
#[derive(Default, Reflect, GizmoConfigGroup)]
struct Overlay;

/// The marks, the hints, the option that swaps the halves, and the signs above the clients.
pub struct HudPlugin;

impl Plugin for HudPlugin {
    fn build(&self, app: &mut App) {
        let config = GizmoConfig { depth_bias: -1.0, ..default() };
        app.add_plugins(SignPlugin)
            .insert_gizmo_config(Overlay, config)
            .init_resource::<Halves>()
            .init_resource::<Learned>()
            .add_systems(Update, (swap_halves, learn, fit_lines_to_screen))
            .add_systems(
                PostUpdate,
                draw.after(TransformSystems::Propagate).after(CameraUpdateSystems),
            );
    }
}

fn swap_halves(keys: Res<ButtonInput<KeyCode>>, mut halves: ResMut<Halves>) {
    if keys.just_pressed(SWAP_KEY) {
        halves.swapped = !halves.swapped;
    }
}

fn learn(controls: Res<Controls>, touches: Res<Touches>, mut learned: ResMut<Learned>) {
    let next = learned.after(*controls, touches.iter().next().is_some());
    learned.set_if_neq(next);
}

/// One finger on the screen.
#[derive(Debug, Clone, Copy)]
struct Finger {
    start: Vec2,
    position: Vec2,
}

/// A line through these points of the screen.
type Stroke = Vec<Vec2>;

fn draw(
    mut gizmos: Gizmos<Overlay>,
    touches: Res<Touches>,
    halves: Res<Halves>,
    learned: Res<Learned>,
    window: Single<&Window, With<PrimaryWindow>>,
    camera: Single<(&Camera, &GlobalTransform), With<Camera3d>>,
) {
    let fingers: Vec<_> = touches
        .iter()
        .map(|touch| Finger { start: touch.start_position(), position: touch.position() })
        .collect();
    let (camera, place) = *camera;
    let color = CREAM.with_alpha(OPACITY);
    // Each stroke lies just in front of the camera, where nothing hides it.
    let in_front = |at: Vec2| Some(camera.viewport_to_world(place, at).ok()?.get_point(1.0));
    let marks = fingers.iter().map(|finger| ring(finger.position, MARK_RADIUS));
    for stroke in marks.chain(hints(*learned, *halves, &fingers, window.size())) {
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
    use bevy::input::InputPlugin;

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
}
