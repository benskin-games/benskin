//! How fast the camera turns and which way, and where that is saved.

use std::sync::Arc;

use bevy::{ecs::system::SystemParam, prelude::*};

use crate::ports::TextStore;

pub(super) const SLOWEST_SPEED: f32 = 0.25;
pub(super) const FASTEST_SPEED: f32 = 3.0;
const SPEED_STEPS: [f32; 5] = [0.5, 0.75, 1.0, 1.5, 2.0];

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
        let speed = if speed.is_nan() { 1.0 } else { speed.clamp(SLOWEST_SPEED, FASTEST_SPEED) };
        Self { speed, ..self }
    }

    /// The speed used for turning, even if someone built nonsense settings.
    pub(super) fn valid_speed(self) -> f32 {
        if self.speed.is_finite() { self.speed.clamp(SLOWEST_SPEED, FASTEST_SPEED) } else { 1.0 }
    }

    /// The next faster speed, back to the slowest after the fastest.
    #[must_use]
    pub fn faster(self) -> Self {
        let next = SPEED_STEPS
            .iter()
            .copied()
            .find(|step| *step > self.valid_speed() + 1e-4)
            .unwrap_or(SPEED_STEPS[0]);
        self.with_speed(next)
    }

    /// The next speed on the settings page, or the one before it.
    pub(crate) fn beside(self, forward: bool) -> Self {
        self.with_speed(beside(&SPEED_STEPS, self.valid_speed(), forward))
    }

    /// The settings as one line of text.
    #[must_use]
    pub fn to_text(self) -> String {
        format!("{} {}", self.valid_speed(), self.invert_vertical)
    }

    /// The settings read from one line of text, or `None` when it is not valid.
    #[must_use]
    pub fn from_text(text: &str) -> Option<Self> {
        let mut parts = text.split_whitespace();
        let speed = parts.next()?.parse::<f32>().ok()?;
        let invert_vertical = match parts.next()? {
            "true" => true,
            "false" => false,
            _ => return None,
        };
        if parts.next().is_some() || !speed.is_finite() {
            return None;
        }
        Some(Self { invert_vertical, ..Self::NORMAL.with_speed(speed) })
    }
}

/// The value after this one in `all`, or the one before it. Both ends meet.
pub(crate) fn beside<T: Copy + PartialEq>(all: &[T], now: T, forward: bool) -> T {
    let at = all.iter().position(|value| *value == now).unwrap_or(0);
    let step = if forward { 1 } else { all.len() - 1 };
    all.get((at + step) % all.len()).copied().unwrap_or(now)
}

/// The store the systems save through.
#[derive(Resource, Clone)]
pub(super) struct Store(pub(super) Arc<dyn TextStore>);

/// Changes the look settings and saves them.
#[derive(SystemParam)]
pub(crate) struct LookChoice<'w> {
    settings: ResMut<'w, LookSettings>,
    store: Res<'w, Store>,
}

impl LookChoice<'_> {
    pub(crate) fn now(&self) -> LookSettings {
        *self.settings
    }

    pub(crate) fn choose(&mut self, next: LookSettings) {
        *self.settings = next;
        let said =
            format!("speed {} and inverted vertical {}", next.valid_speed(), next.invert_vertical);
        match self.store.0.save(&next.to_text()) {
            Ok(()) => info!("look set to {said}"),
            Err(error) => warn!("look set to {said} but not saved: {error}"),
        }
    }
}
