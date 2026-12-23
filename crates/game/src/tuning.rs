//! Lets a person compare several handlings of the bike while they ride, until one is kept (#20).

use std::f32::consts::TAU;

use benskin_sim::riding::Handling;
use bevy::{
    camera::CameraUpdateSystems, input::touch::Touches, prelude::*, transform::TransformSystems,
    window::PrimaryWindow,
};

use crate::{bike::Feel, view::CREAM};

/// Rides with the next handling.
const NEXT_KEY: KeyCode = KeyCode::KeyT;
/// So many fingers on the screen do the same. Riding takes two.
const NEXT_FINGERS: usize = 3;

/// How long the marks show, in seconds.
const SHOWN_SECONDS: f32 = 2.5;
/// The marks at the top of the screen, in logical pixels.
const MARK_RADIUS: f32 = 7.0;
const MARK_GAP: f32 = 28.0;
const MARK_TOP: f32 = 44.0;

/// Which handling the player rides with.
#[derive(Resource, Debug, Clone, Copy, Default, PartialEq)]
pub struct Tuning {
    /// Its place in [`Handling::TO_COMPARE`].
    pub number: usize,
    /// How much longer the marks show it, in seconds.
    shows: f32,
}

impl Tuning {
    fn next(self) -> Self {
        Self { number: (self.number + 1) % Handling::TO_COMPARE.len(), shows: SHOWN_SECONDS }
    }
}

/// Changes the handling with a key or with three fingers, and shows which one it is.
pub struct TuningPlugin;

impl Plugin for TuningPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Tuning>().add_systems(Update, change).add_systems(
            PostUpdate,
            show.after(TransformSystems::Propagate).after(CameraUpdateSystems),
        );
    }
}

fn change(
    time: Res<Time>,
    keys: Res<ButtonInput<KeyCode>>,
    touches: Res<Touches>,
    mut tuning: ResMut<Tuning>,
    mut feel: ResMut<Feel>,
) {
    let fingers = touches.iter().count() == NEXT_FINGERS && touches.any_just_pressed();
    if keys.just_pressed(NEXT_KEY) || fingers {
        *tuning = tuning.next();
        feel.0 = Handling::TO_COMPARE[tuning.number];
        info!("handling {}: {}", tuning.number, feel.0.name);
    } else if tuning.shows > 0.0 {
        tuning.shows -= time.delta_secs();
    }
}

/// One ring for each handling, and a full mark for the one in use.
fn show(
    mut gizmos: Gizmos,
    tuning: Res<Tuning>,
    window: Single<&Window, With<PrimaryWindow>>,
    camera: Single<(&Camera, &GlobalTransform), With<Camera3d>>,
) {
    if tuning.shows <= 0.0 {
        return;
    }
    let (camera, place) = *camera;
    // Just in front of the camera, where nothing hides it.
    let in_front = |at: Vec2| Some(camera.viewport_to_world(place, at).ok()?.get_point(0.5));
    for (number, middle) in marks(window.width()).enumerate() {
        let rings: &[f32] = if number == tuning.number { &[1.0, 0.75, 0.5, 0.25] } else { &[1.0] };
        for share in rings {
            gizmos.linestrip(ring(middle, MARK_RADIUS * share).filter_map(in_front), CREAM);
        }
    }
}

/// The middle of each mark, from left to right.
fn marks(width: f32) -> impl Iterator<Item = Vec2> {
    let count = Handling::TO_COMPARE.len();
    let left = (width - MARK_GAP * (count - 1) as f32) / 2.0;
    (0..count).map(move |number| Vec2::new(left + MARK_GAP * number as f32, MARK_TOP))
}

fn ring(middle: Vec2, radius: f32) -> impl Iterator<Item = Vec2> {
    (0..=16u8).map(move |step| middle + Vec2::from_angle(f32::from(step) * TAU / 16.0) * radius)
}

#[cfg(test)]
mod tests {
    use bevy::input::{
        InputPlugin,
        touch::{TouchInput, TouchPhase},
    };

    use super::*;

    fn app() -> App {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, InputPlugin))
            .init_resource::<Tuning>()
            .init_resource::<Feel>()
            .add_systems(Update, change);
        app
    }

    fn press(app: &mut App) {
        app.world_mut().resource_mut::<ButtonInput<KeyCode>>().press(NEXT_KEY);
        app.world_mut().run_schedule(Update);
        app.world_mut().resource_mut::<ButtonInput<KeyCode>>().reset_all();
    }

    fn land(app: &mut App, id: u64) {
        let (phase, position) = (TouchPhase::Started, Vec2::new(100.0 * id as f32, 50.0));
        let window = Entity::PLACEHOLDER;
        app.world_mut().write_message(TouchInput { phase, position, window, force: None, id });
        app.update();
    }

    #[test]
    fn the_player_starts_with_the_handling_of_today() {
        assert_eq!(app().world().resource::<Feel>().0, Handling::TODAY);
    }

    #[test]
    fn a_key_goes_through_every_handling_and_back() {
        let mut app = app();
        for handling in Handling::TO_COMPARE.iter().skip(1).chain([&Handling::TODAY]) {
            press(&mut app);
            assert_eq!(app.world().resource::<Feel>().0, *handling);
        }
    }

    #[test]
    fn only_the_third_finger_changes_the_handling_and_only_once() {
        let mut app = app();
        land(&mut app, 1);
        land(&mut app, 2);
        assert_eq!(app.world().resource::<Tuning>().number, 0);
        land(&mut app, 3);
        app.update();
        assert_eq!(app.world().resource::<Tuning>().number, 1);
    }

    #[test]
    fn the_marks_are_in_the_middle_of_the_screen() {
        let marks: Vec<_> = marks(800.0).collect();
        assert_eq!(marks.len(), 6);
        assert!((marks[0].x + marks[5].x - 800.0).abs() < 1e-3);
    }
}
