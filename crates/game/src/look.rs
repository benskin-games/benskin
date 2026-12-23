//! Looking around: the mouse or the right stick turns the camera, and it comes back behind the
//! bike. The rule is a pure step, tested without a window, next to the touch rule.

use std::{path::PathBuf, sync::Arc};

use bevy::prelude::*;

use crate::bike::Controls;

/// Radians the camera turns per mouse pixel at normal speed.
pub const MOUSE_TURN: f32 = 0.0025;
/// Radians per second the camera turns at full stick, at normal speed.
pub const STICK_TURN: f32 = 2.5;
/// Seconds the camera keeps looking around after the player stops, while the bike moves.
pub const STILL_SECONDS: f32 = 2.0;
/// Radians per second the camera turns back behind the bike once the wait is over.
pub const RETURN_TURN: f32 = 4.0;
/// Most the camera looks up, in radians.
pub const PITCH_UP: f32 = 0.6;
/// Most the camera looks down, in radians.
pub const PITCH_DOWN: f32 = 0.9;
/// Stick travel that does nothing, out of 1: a stick at rest trembles a little.
pub const STICK_DEADZONE: f32 = 0.15;
const TRIGGER_DEADZONE: f32 = 0.05;
const SLOWEST_SPEED: f32 = 0.25;
const FASTEST_SPEED: f32 = 3.0;
const SPEED_STEPS: [f32; 5] = [0.5, 0.75, 1.0, 1.5, 2.0];
/// Key that cycles the look speed.
pub const SPEED_KEY: KeyCode = KeyCode::F3;
/// Key that turns vertical look upside down.
pub const INVERT_KEY: KeyCode = KeyCode::F4;

/// What the player asks the camera to do this frame.
#[derive(Resource, Debug, Clone, Copy, Default, PartialEq)]
pub struct LookInput {
    /// Mouse movement in logical pixels: x to the right, y down.
    pub mouse: Vec2,
    /// Right stick: x to the right, y up.
    pub stick: Vec2,
    /// Whether the look-back button is held.
    pub back: bool,
}

/// How the camera is turned away from behind the bike.
#[derive(Resource, Debug, Clone, Copy, Default, PartialEq)]
pub struct Look {
    yaw: f32,
    pitch: f32,
    quiet: f32,
    back: bool,
}

impl Look {
    /// Yaw in radians: positive looks to the right of the bike.
    #[must_use]
    pub fn yaw(&self) -> f32 {
        if self.back {
            std::f32::consts::PI
        } else {
            self.yaw
        }
    }

    /// Pitch in radians: positive looks up.
    #[must_use]
    pub fn pitch(&self) -> f32 {
        self.pitch
    }

    /// Whether the look-back button is held.
    #[must_use]
    pub fn back(&self) -> bool {
        self.back
    }

    /// Seconds since the player last looked around.
    #[must_use]
    pub fn quiet(&self) -> f32 {
        self.quiet
    }
}

/// Turns the camera by what the player asks, in `seconds` since the previous frame.
pub fn step(look: Look, input: LookInput, settings: LookSettings, moving: bool, seconds: f32) -> Look {
    let _ = (input, settings, moving, seconds);
    look
}

/// A stick at rest stretched back to -1..1.
#[must_use]
pub fn deadzone(stick: Vec2) -> Vec2 {
    let _ = stick;
    Vec2::ZERO
}

/// The sticks and triggers of a gamepad, as numbers.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Pad {
    /// Left stick: x to the right, y up, -1 to 1.
    pub left_stick: Vec2,
    /// Right stick: x to the right, y up, -1 to 1.
    pub right_stick: Vec2,
    /// Right trigger, 0 to 1.
    pub right_trigger: f32,
    /// Left trigger, 0 to 1.
    pub left_trigger: f32,
    /// Whether the right stick is pressed.
    pub look_back: bool,
}

impl Pad {
    /// Reads the sticks and triggers of one gamepad.
    #[must_use]
    pub fn read(gamepad: &Gamepad) -> Self {
        let _ = gamepad;
        Self::default()
    }

    /// The bike controls that the left stick and the triggers ask for.
    #[must_use]
    pub fn controls(&self) -> Controls {
        Controls::default()
    }

    /// Whether the player touches the gamepad at all.
    #[must_use]
    pub fn used(&self) -> bool {
        false
    }
}

/// How fast the camera turns, and which way it looks when the player looks up.
#[derive(Resource, Debug, Clone, Copy, PartialEq)]
pub struct LookSettings {
    /// Multiplier of the normal look speed.
    pub speed: f32,
    /// Whether moving the mouse or the stick up looks down.
    pub invert_vertical: bool,
}

impl Default for LookSettings {
    fn default() -> Self {
        Self::NORMAL
    }
}

impl LookSettings {
    /// The normal settings: normal speed, and up looks up.
    pub const NORMAL: Self = Self { speed: 1.0, invert_vertical: false };

    /// Slower or faster speed, within the allowed range.
    #[must_use]
    pub fn with_speed(self, speed: f32) -> Self {
        let _ = speed;
        self
    }

    /// The next faster speed, back to the slowest after the fastest.
    #[must_use]
    pub fn faster(self) -> Self {
        self
    }

    /// The settings as one line of text.
    #[must_use]
    pub fn to_text(self) -> String {
        String::new()
    }

    /// The settings read from one line of text, or `None` when it is not valid.
    #[must_use]
    pub fn from_text(text: &str) -> Option<Self> {
        let _ = text;
        None
    }
}

/// Where the player's look settings are kept between starts.
pub trait LookSettingsStore: Send + Sync + 'static {
    /// The saved settings, or `None` on the first start or when the saved ones are unreadable.
    fn load(&self) -> Option<LookSettings>;
    /// Saves the settings for the next start.
    fn save(&self, settings: LookSettings) -> std::io::Result<()>;
}

/// Keeps the look settings in one small text file.
#[derive(Debug, Clone)]
pub struct FileLookStore {
    path: PathBuf,
}

impl FileLookStore {
    /// A store keeping the settings at `path`.
    #[must_use]
    pub fn new(path: PathBuf) -> Self {
        Self { path }
    }

    /// The store in the user's config folder, shared by every start of the game.
    #[must_use]
    pub fn in_settings_folder() -> Self {
        Self::new(PathBuf::from("look.txt"))
    }
}

impl LookSettingsStore for FileLookStore {
    fn load(&self) -> Option<LookSettings> {
        let _ = &self.path;
        None
    }

    fn save(&self, settings: LookSettings) -> std::io::Result<()> {
        let _ = (&self.path, settings);
        Ok(())
    }
}

/// Keeps the look settings for this run and for tests that share them.
#[derive(Debug, Clone, Default)]
pub struct MemoryLookStore {
    saved: Arc<std::sync::Mutex<Option<LookSettings>>>,
}

impl LookSettingsStore for MemoryLookStore {
    fn load(&self) -> Option<LookSettings> {
        let _ = &self.saved;
        None
    }

    fn save(&self, settings: LookSettings) -> std::io::Result<()> {
        let _ = settings;
        Ok(())
    }
}

/// The store that this build uses: a file on desktop, the browser's storage on the web.
#[must_use]
pub fn platform_store() -> impl LookSettingsStore {
    MemoryLookStore::default()
}

/// Loads the saved look settings, and changes and saves them with F3 and F4.
pub struct LookPlugin {
    store: Arc<dyn LookSettingsStore>,
}

impl LookPlugin {
    /// The plugin keeping the player's look settings in `store`.
    pub fn new(store: impl LookSettingsStore) -> Self {
        Self { store: Arc::new(store) }
    }
}

impl Plugin for LookPlugin {
    fn build(&self, app: &mut App) {
        let _ = &self.store;
        app.init_resource::<LookSettings>().init_resource::<Look>();
    }
}

/// The device that the player used last. The hints follow it.
#[derive(Resource, Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Device {
    /// A touchscreen.
    #[default]
    Touch,
    /// A keyboard and a mouse.
    Keys,
    /// A gamepad.
    Gamepad,
}

impl Device {
    /// Whether the device uses the thumb gestures, which the hints teach.
    #[must_use]
    pub fn gestures(self) -> bool {
        matches!(self, Self::Touch | Self::Gamepad)
    }

    /// Whether the device shows the hints.
    #[must_use]
    pub fn shows_hints(self) -> bool {
        matches!(self, Self::Touch | Self::Gamepad)
    }
}

/// Whether the game holds the mouse captured for looking around.
#[derive(Resource, Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Captured(pub bool);

#[cfg(test)]
mod tests {
    use std::{f32::consts::PI, fs};

    use super::*;

    const FRAME: f32 = 1.0 / 60.0;

    fn look_right(pixels: f32) -> Look {
        step(
            Look::default(),
            LookInput { mouse: Vec2::new(pixels, 0.0), ..default() },
            LookSettings::NORMAL,
            true,
            FRAME,
        )
    }

    fn turning(look: Look, seconds: f32, moving: bool) -> Look {
        step(look, LookInput::default(), LookSettings::NORMAL, moving, seconds)
    }

    fn close(one: f32, other: f32) -> bool {
        (one - other).abs() < 1e-4
    }

    #[test]
    fn mouse_right_looks_right_and_mouse_up_looks_up() {
        let right = look_right(100.0);
        assert!(close(right.yaw(), 100.0 * MOUSE_TURN), "yaw is {}", right.yaw());
        assert_eq!(right.pitch(), 0.0);

        let up = step(
            Look::default(),
            LookInput { mouse: Vec2::new(0.0, -100.0), ..default() },
            LookSettings::NORMAL,
            true,
            FRAME,
        );
        assert!(close(up.pitch(), 100.0 * MOUSE_TURN), "pitch is {}", up.pitch());
        assert_eq!(up.yaw(), 0.0);

        let down = step(
            Look::default(),
            LookInput { mouse: Vec2::new(0.0, 100.0), ..default() },
            LookSettings::NORMAL,
            true,
            FRAME,
        );
        assert!(down.pitch() < 0.0);
    }

    #[test]
    fn the_stick_turns_the_camera_with_time() {
        let turned = step(
            Look::default(),
            LookInput { stick: Vec2::new(1.0, 0.0), ..default() },
            LookSettings::NORMAL,
            true,
            0.1,
        );
        assert!(close(turned.yaw(), STICK_TURN * 0.1), "yaw is {}", turned.yaw());
        let up = step(
            Look::default(),
            LookInput { stick: Vec2::new(0.0, 1.0), ..default() },
            LookSettings::NORMAL,
            true,
            0.1,
        );
        assert!(close(up.pitch(), STICK_TURN * 0.1), "pitch is {}", up.pitch());
    }

    #[test]
    fn a_resting_stick_does_not_turn_the_camera() {
        let resting = step(
            Look::default(),
            LookInput { stick: Vec2::new(0.1, -0.12), ..default() },
            LookSettings::NORMAL,
            true,
            FRAME,
        );
        assert_eq!(resting.yaw(), 0.0);
        assert_eq!(resting.pitch(), 0.0);
        assert_eq!(deadzone(Vec2::new(0.1, 0.0)), Vec2::ZERO);
        assert!(close(deadzone(Vec2::new(0.575, 0.0)).x, 0.5));
        assert!((deadzone(Vec2::new(1.0, 0.0)) - Vec2::X).length() < 1e-5);
        assert!((deadzone(Vec2::new(0.6, 0.8)).length() - 1.0).abs() < 1e-5);
        assert_eq!(deadzone(Vec2::new(f32::NAN, 1.0)), Vec2::ZERO);
    }

    #[test]
    fn inverting_vertical_turns_up_into_down() {
        let inverted = LookSettings { invert_vertical: true, ..LookSettings::NORMAL };
        let mouse = step(
            Look::default(),
            LookInput { mouse: Vec2::new(0.0, -100.0), ..default() },
            inverted,
            true,
            FRAME,
        );
        assert!(close(mouse.pitch(), -100.0 * MOUSE_TURN), "pitch is {}", mouse.pitch());
        let stick = step(
            Look::default(),
            LookInput { stick: Vec2::new(0.0, 1.0), ..default() },
            inverted,
            true,
            0.1,
        );
        assert!(close(stick.pitch(), -STICK_TURN * 0.1), "pitch is {}", stick.pitch());
    }

    #[test]
    fn the_speed_multiplies_the_turn_and_cycles() {
        let fast = LookSettings::NORMAL.with_speed(2.0);
        let turned = step(
            Look::default(),
            LookInput { mouse: Vec2::new(100.0, 0.0), ..default() },
            fast,
            true,
            FRAME,
        );
        assert!(close(turned.yaw(), 2.0 * 100.0 * MOUSE_TURN));
        let stick = step(
            Look::default(),
            LookInput { stick: Vec2::new(1.0, 0.0), ..default() },
            fast,
            true,
            0.1,
        );
        assert!(close(stick.yaw(), 2.0 * STICK_TURN * 0.1));

        assert_eq!(LookSettings::NORMAL.with_speed(-1.0).speed, SLOWEST_SPEED);
        assert_eq!(LookSettings::NORMAL.with_speed(99.0).speed, FASTEST_SPEED);
        assert_eq!(LookSettings::NORMAL.with_speed(f32::NAN).speed, 1.0);
        let mut settings = LookSettings::NORMAL;
        for speed in [1.5, 2.0, 0.5, 0.75, 1.0] {
            settings = settings.faster();
            assert_eq!(settings.speed, speed);
        }
        assert_eq!(LookSettings::NORMAL.with_speed(1.2).faster().speed, 1.5);
        assert_eq!(LookSettings::NORMAL.with_speed(99.0).faster().speed, 0.5);
    }

    #[test]
    fn pitch_never_turns_past_its_limits() {
        let mut look = Look::default();
        for _ in 0..100 {
            look = step(
                look,
                LookInput { stick: Vec2::new(0.0, 1.0), ..default() },
                LookSettings::NORMAL,
                true,
                0.1,
            );
        }
        assert_eq!(look.pitch(), PITCH_UP);
        for _ in 0..100 {
            look = step(
                look,
                LookInput { stick: Vec2::new(0.0, -1.0), ..default() },
                LookSettings::NORMAL,
                true,
                0.1,
            );
        }
        assert_eq!(look.pitch(), -PITCH_DOWN);
    }

    #[test]
    fn yaw_stays_within_half_a_turn() {
        let turned = look_right(10_000.0);
        let expected = (10_000.0 * MOUSE_TURN + PI).rem_euclid(2.0 * PI) - PI;
        assert!(close(turned.yaw(), expected), "{} is not {expected}", turned.yaw());
        assert!((-PI..=PI).contains(&turned.yaw()));
        let twice = step(
            look_right(100.0),
            LookInput { mouse: Vec2::new(100.0, 0.0), ..default() },
            LookSettings::NORMAL,
            true,
            FRAME,
        );
        assert!(close(twice.yaw(), 200.0 * MOUSE_TURN));
    }

    #[test]
    fn the_middle_button_looks_back_while_held() {
        let turned = look_right(200.0);
        let yaw = turned.yaw();
        let pitch = step(
            turned,
            LookInput { mouse: Vec2::new(0.0, -100.0), ..default() },
            LookSettings::NORMAL,
            true,
            FRAME,
        )
        .pitch();
        let back = step(
            Look { pitch, ..turned },
            LookInput { mouse: Vec2::new(500.0, -300.0), stick: Vec2::new(1.0, 1.0), back: true },
            LookSettings::NORMAL,
            true,
            FRAME,
        );
        assert!(back.back());
        assert!(close(back.yaw(), PI), "yaw is {}", back.yaw());
        assert_eq!(back.pitch(), 0.0);
        assert_eq!(back.quiet(), 0.0);

        let released = step(back, LookInput::default(), LookSettings::NORMAL, false, FRAME);
        assert!(!released.back());
        assert!(close(released.yaw(), yaw), "the free look came back as {}", released.yaw());
        assert!(close(released.pitch(), pitch));
    }

    #[test]
    fn the_camera_comes_back_behind_the_bike_after_two_seconds_of_riding() {
        let looking = look_right(200.0);
        let yaw = looking.yaw();
        let mut look = looking;
        for _ in 0..19 {
            look = turning(look, 0.1, true);
        }
        assert!(close(look.yaw(), yaw), "it moved after {} s", look.quiet());
        assert!(look.quiet() < STILL_SECONDS);
        look = turning(look, 0.1, true);
        assert!(look.yaw() < yaw && look.yaw() > 0.0, "yaw is {}", look.yaw());
        for _ in 0..30 {
            look = turning(look, 0.1, true);
        }
        assert_eq!(look.yaw(), 0.0);
        assert_eq!(look.pitch(), 0.0);
    }

    #[test]
    fn a_stopped_bike_keeps_the_camera_where_it_was_left() {
        let looking = look_right(200.0);
        let yaw = looking.yaw();
        let mut look = looking;
        for _ in 0..100 {
            look = turning(look, 0.1, false);
        }
        assert_eq!(look.yaw(), yaw);
        assert!(look.quiet() > STILL_SECONDS);
        look = turning(look, 0.1, true);
        assert!(look.yaw() < yaw);
        for _ in 0..30 {
            look = turning(look, 0.1, true);
        }
        assert_eq!(look.yaw(), 0.0);
    }

    #[test]
    fn the_camera_comes_back_the_short_way() {
        let full = look_right(1_000.0);
        assert!(full.yaw() > PI / 2.0, "yaw is {}", full.yaw());
        let mut look = full;
        for _ in 0..30 {
            look = turning(look, 0.1, true);
        }
        assert_eq!(look.yaw(), 0.0);
        // Just past half a turn on the right, the camera comes back by the left.
        let wrapped = look_right(4_000.0);
        assert!(wrapped.yaw() < -PI / 2.0, "yaw is {}", wrapped.yaw());
    }

    #[test]
    fn nonsense_input_is_ignored() {
        let turned = look_right(100.0);
        let same = step(
            turned,
            LookInput { mouse: Vec2::new(f32::NAN, f32::INFINITY), stick: Vec2::new(f32::NAN, 9.0), ..default() },
            LookSettings::NORMAL,
            true,
            0.1,
        );
        assert!(close(same.yaw(), turned.yaw()) || same.quiet() >= STILL_SECONDS);
        assert!(same.yaw().is_finite() && same.pitch().is_finite());

        let still = step(turned, LookInput::default(), LookSettings::NORMAL, true, f32::NAN);
        assert_eq!(still, turned);
        let backwards = step(turned, LookInput::default(), LookSettings::NORMAL, true, -1.0);
        assert_eq!(backwards, turned);
        let stuck = step(
            Look::default(),
            LookInput { stick: Vec2::new(1.0, 0.0), ..default() },
            LookSettings::NORMAL,
            true,
            10.0,
        );
        assert!(close(stuck.yaw(), STICK_TURN * 0.25), "yaw is {}", stuck.yaw());
    }

    #[test]
    fn the_left_stick_steers_and_the_triggers_drive() {
        assert!(!Pad::default().used());
        let rest = Pad {
            left_stick: Vec2::new(0.1, 0.0),
            right_stick: Vec2::new(0.0, 0.12),
            right_trigger: 0.02,
            left_trigger: 0.01,
            look_back: false,
        };
        assert!(!rest.used());
        assert_eq!(rest.controls(), Controls::default());

        let left = Pad { left_stick: Vec2::new(-1.0, 0.0), ..default() };
        assert_eq!(left.controls(), Controls { throttle: 0.0, steer: 1.0 });
        let right = Pad { left_stick: Vec2::new(1.0, 0.0), ..default() };
        assert_eq!(right.controls(), Controls { throttle: 0.0, steer: -1.0 });
        assert!(left.used());

        let go = Pad { right_trigger: 1.0, ..default() };
        assert_eq!(go.controls(), Controls { throttle: 1.0, steer: 0.0 });
        let brake = Pad { left_trigger: 1.0, ..default() };
        assert_eq!(brake.controls(), Controls { throttle: -1.0, steer: 0.0 });
        let half = Pad { right_trigger: 0.5, ..default() };
        assert!(close(half.controls().throttle, (0.5 - TRIGGER_DEADZONE) / (1.0 - TRIGGER_DEADZONE)));
        let both = Pad { right_trigger: 1.0, left_trigger: 1.0, ..default() };
        assert_eq!(both.controls().throttle, 0.0);
        let mostly_brake = Pad { right_trigger: 0.2, left_trigger: 1.0, ..default() };
        assert!(mostly_brake.controls().throttle < 0.0);
        let back = Pad { look_back: true, ..default() };
        assert!(back.used());
    }

    #[test]
    fn pad_reads_the_bevy_axes_and_buttons() {
        use bevy::input::gamepad::{GamepadAxis, GamepadButton, GamepadInput};

        let mut gamepad = Gamepad::default();
        let analog = gamepad.analog_mut();
        analog.set(GamepadInput::Axis(GamepadAxis::LeftStickX), -0.8);
        analog.set(GamepadInput::Axis(GamepadAxis::LeftStickY), 0.4);
        analog.set(GamepadInput::Axis(GamepadAxis::RightStickX), 0.9);
        analog.set(GamepadInput::Axis(GamepadAxis::RightStickY), -0.6);
        analog.set(GamepadInput::Button(GamepadButton::RightTrigger2), 0.7);
        analog.set(GamepadInput::Button(GamepadButton::LeftTrigger2), 0.3);
        gamepad.digital_mut().press(GamepadButton::RightThumb);
        let pad = Pad::read(&gamepad);
        assert!(close(pad.left_stick.x, -0.8) && close(pad.left_stick.y, 0.4));
        assert!(close(pad.right_stick.x, 0.9) && close(pad.right_stick.y, -0.6));
        assert!(close(pad.right_trigger, 0.7) && close(pad.left_trigger, 0.3));
        assert!(pad.look_back);
        assert!(pad.used());
    }

    #[test]
    fn settings_are_written_and_read_back_as_text() {
        for settings in [
            LookSettings { speed: 1.5, invert_vertical: true },
            LookSettings { speed: 0.5, invert_vertical: false },
            LookSettings { speed: 2.0, invert_vertical: false },
        ] {
            assert_eq!(LookSettings::from_text(&settings.to_text()), Some(settings));
        }
        assert_eq!(
            LookSettings::from_text(" 1.25   true "),
            Some(LookSettings { speed: 1.25, invert_vertical: true })
        );
        assert_eq!(LookSettings::from_text("9.0 false").unwrap().speed, FASTEST_SPEED);
        assert_eq!(LookSettings::from_text("-3 true").unwrap().speed, SLOWEST_SPEED);
        for bad in ["", "1.5", "1.5 yes", "true 1.5", "fast false", "1.5 true extra", "NaN false", "inf true"] {
            assert_eq!(LookSettings::from_text(bad), None, "{bad:?} was read");
        }
    }

    #[test]
    fn the_file_store_saves_reads_and_refuses_corrupt_text() {
        let folder = std::env::temp_dir().join(format!("benskin-look-test-{}", std::process::id()));
        let path = folder.join("nested").join("look.txt");
        let store = FileLookStore::new(path.clone());
        assert_eq!(store.load(), None);

        let first = LookSettings { speed: 1.5, invert_vertical: true };
        store.save(first).unwrap();
        assert_eq!(FileLookStore::new(path.clone()).load(), Some(first));

        let second = LookSettings { speed: 2.0, invert_vertical: false };
        store.save(second).unwrap();
        assert_eq!(store.load(), Some(second));

        fs::write(&path, "not settings").unwrap();
        assert_eq!(store.load(), None);

        fs::write(&path, "9 true").unwrap();
        assert_eq!(store.load(), Some(LookSettings { speed: FASTEST_SPEED, invert_vertical: true }));

        let _ = fs::remove_dir_all(&folder);
    }

    #[test]
    fn the_memory_store_shares_what_it_saves() {
        let store = MemoryLookStore::default();
        let same = store.clone();
        assert_eq!(store.load(), None);
        let saved = LookSettings { speed: 0.75, invert_vertical: true };
        store.save(saved).unwrap();
        assert_eq!(same.load(), Some(saved));
    }

    #[test]
    fn the_hints_follow_the_gesture_devices() {
        assert_eq!(Device::default(), Device::Touch);
        assert!(Device::Touch.gestures() && Device::Touch.shows_hints());
        assert!(Device::Gamepad.gestures() && Device::Gamepad.shows_hints());
        assert!(!Device::Keys.gestures() && !Device::Keys.shows_hints());
    }
}
