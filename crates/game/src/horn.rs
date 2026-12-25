//! The horn: a key, a stick or a quick tap of the thumb that steers. Riders who hear it give way
//! more often: their rule is in `benskin_sim::traffic`.

use benskin_sim::noise::{HORN, Source};
use bevy::{input::touch::Touches, prelude::*, window::PrimaryWindow};

use crate::{
    bike::Bike,
    bindings::{Action, Bindings},
    noise::Noise,
    settings_page::{Page, riding},
    sound::{Heard, Short, Sound},
    touch::Halves,
};

/// A press this long becomes the long horn, in seconds.
const LONG_AFTER: f32 = 0.25;
/// Riders still react this long after the horn, in seconds. They do not all choose at once.
const REMEMBERED: f32 = 1.0;
/// A thumb that stays longer than this on the screen steers, in seconds.
const LONGEST_TAP: f32 = 0.25;
/// A thumb that slides further than this steers, in logical pixels.
const FURTHEST_TAP: f32 = 12.0;

/// The horn of the player.
#[derive(Resource, Debug, Clone, Copy, Default, PartialEq)]
pub struct Horn {
    /// How long the player has pressed it, in seconds.
    held: Option<f32>,
    /// How long riders still react to it, in seconds.
    remembered: f32,
}

/// What the horn does at this moment.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Blast {
    Short,
    Long,
    Ends,
}

impl Horn {
    #[cfg(test)]
    pub(crate) const fn sounding() -> Self {
        Self { held: Some(0.0), remembered: REMEMBERED }
    }

    /// Whether the riders around react to it.
    #[must_use]
    pub fn is_heard(&self) -> bool {
        self.remembered > 0.0
    }

    /// Lets time pass, with the horn pressed or not, or tapped since the last frame.
    fn step(&mut self, pressed: bool, tapped: bool, seconds: f32) -> Option<Blast> {
        let before = self.held;
        self.held = pressed.then(|| before.map_or(0.0, |held| held + seconds));
        if pressed || tapped {
            self.remembered = REMEMBERED;
        } else {
            self.remembered = (self.remembered - seconds).max(0.0);
        }
        match (before, self.held) {
            (None, Some(_)) => Some(Blast::Short),
            (Some(before), Some(now)) if before < LONG_AFTER && now >= LONG_AFTER => {
                Some(Blast::Long)
            }
            (Some(_), None) => Some(Blast::Ends),
            (None, None) if tapped => Some(Blast::Short),
            _ => None,
        }
    }
}

/// Lets the player sound the horn.
pub struct HornPlugin;

impl Plugin for HornPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Horn>()
            .init_resource::<Halves>()
            .init_resource::<Bindings>()
            .add_message::<Heard>()
            .add_message::<Noise>()
            .add_systems(Update, sound);
    }
}

/// Whether one of the thumbs that steer has just tapped the screen.
fn tapped(ended: &[(Vec2, Vec2, f32)], halves: Halves, width: f32) -> bool {
    ended.iter().any(|&(start, end, seconds)| {
        let steers = start.x + halves.shift(start, width).x < width / 2.0;
        steers && seconds < LONGEST_TAP && start.distance(end) < FURTHEST_TAP
    })
}

#[allow(clippy::too_many_arguments, reason = "each device has its own resource")]
fn sound(
    mut commands: Commands,
    time: Res<Time<Real>>,
    (keys, touches, gamepads): (Res<ButtonInput<KeyCode>>, Res<Touches>, Query<&Gamepad>),
    (page, halves, bindings): (Option<Res<Page>>, Res<Halves>, Res<Bindings>),
    window: Single<&Window, With<PrimaryWindow>>,
    mut horn: ResMut<Horn>,
    (mut landed, mut rode): (Local<Vec<(u64, f32)>>, Local<bool>),
    playing: Query<(Entity, &Short)>,
    bike: Option<Single<&Transform, With<Bike>>>,
    (mut heard, mut noises): (MessageWriter<Heard>, MessageWriter<Noise>),
) {
    let now = time.elapsed_secs();
    let rides = riding(page);
    // The key that closes a page is not for the horn.
    let ready = std::mem::replace(&mut *rode, rides) && rides;
    if !ready {
        landed.clear();
    } else {
        landed.extend(touches.iter_just_pressed().map(|touch| (touch.id(), now)));
    }
    let ended: Vec<_> = touches
        .iter_just_released()
        .filter_map(|touch| {
            let at = landed.iter().position(|(id, _)| *id == touch.id())?;
            let (_, since) = landed.swap_remove(at);
            Some((touch.start_position(), touch.position(), now - since))
        })
        .collect();
    landed.retain(|(id, _)| touches.get_pressed(*id).is_some());

    let first = bindings.asks(Action::Horn, &keys, gamepads);
    let holds = bindings.holds(Action::Horn, &keys, gamepads);
    let pressed = ready && (first || (holds && horn.held.is_some()));
    let tapped = ready && tapped(&ended, *halves, window.width());
    let mut blow = |sound, loudness| {
        heard.write(Heard::here(sound));
        if let Some(bike) = &bike {
            noises.write(Noise { source: Source::Horn, at: bike.translation, loudness });
        }
    };
    match horn.step(pressed, tapped, time.delta_secs()) {
        Some(Blast::Short) => blow(Sound::HornShort, HORN.0),
        Some(Blast::Long) => blow(Sound::HornLong, HORN.1),
        Some(Blast::Ends) => {
            for (long, _) in playing.iter().filter(|(_, short)| short.sound == Sound::HornLong) {
                commands.entity(long).despawn();
            }
        }
        None => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const FRAME: f32 = 0.05;

    /// What the horn does in each frame.
    fn blasts(pressed: &[bool]) -> Vec<Blast> {
        let mut horn = Horn::default();
        pressed.iter().filter_map(|&pressed| horn.step(pressed, false, FRAME)).collect()
    }

    #[test]
    fn a_quick_press_is_short_and_a_long_one_goes_on_until_its_end() {
        assert_eq!(blasts(&[true, true, false]), [Blast::Short, Blast::Ends]);
        let mut held = vec![true; 20];
        held.push(false);
        assert_eq!(blasts(&held), [Blast::Short, Blast::Long, Blast::Ends]);
    }

    #[test]
    fn riders_react_to_the_horn_for_a_moment() {
        let mut horn = Horn::default();
        assert!(!horn.is_heard());
        assert_eq!(horn.step(false, true, FRAME), Some(Blast::Short));
        assert!(horn.is_heard());
        for _ in 0..30 {
            horn.step(false, false, FRAME);
        }
        assert!(!horn.is_heard());
    }

    #[test]
    fn only_a_quick_tap_of_the_thumb_that_steers_sounds_the_horn() {
        let (left, right) = (Vec2::new(100.0, 300.0), Vec2::new(700.0, 300.0));
        let normal =
            |start, end, seconds| tapped(&[(start, end, seconds)], Halves::default(), 800.0);
        assert!(normal(left, left + Vec2::X * 3.0, 0.1));
        assert!(!normal(left, left, 0.6), "it rests");
        assert!(!normal(left, left + Vec2::X * 40.0, 0.1), "it steers");
        assert!(!normal(right, right, 0.1), "it accelerates");
        assert!(tapped(&[(right, right, 0.1)], Halves { swapped: true }, 800.0));
    }
}
