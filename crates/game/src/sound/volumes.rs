//! How loud the player wants the sounds of the game.

use benskin_sim::story::Language;
use bevy::prelude::*;

use super::Group;
use crate::settings_page::in_language;

/// The volumes that the player can choose.
const STEPS: [f32; 5] = [0.0, 0.25, 0.5, 0.75, 1.0];

/// How loud the player wants each group, from 0 to 1.
#[derive(Resource, Debug, Clone, Copy, PartialEq)]
pub struct Volumes {
    /// For [`Group::Effects`].
    pub effects: f32,
    /// For [`Group::Street`].
    pub street: f32,
    /// For [`Group::Radio`].
    pub radio: f32,
}

impl Default for Volumes {
    fn default() -> Self {
        Self { effects: 1.0, street: 1.0, radio: 1.0 }
    }
}

impl Volumes {
    /// The volume of this group.
    #[must_use]
    pub fn of(&self, group: Group) -> f32 {
        match group {
            Group::Effects => self.effects,
            Group::Street => self.street,
            Group::Radio => self.radio,
        }
    }

    fn of_mut(&mut self, group: Group) -> &mut f32 {
        match group {
            Group::Effects => &mut self.effects,
            Group::Street => &mut self.street,
            Group::Radio => &mut self.radio,
        }
    }

    /// Goes to the next volume of this group, or to the one before it. The loudest is not next to
    /// silence.
    pub(crate) fn turn(&mut self, group: Group, louder: bool) {
        let volume = self.of_mut(group);
        let now = STEPS.iter().position(|step| *step >= *volume).unwrap_or(STEPS.len() - 1);
        let next = if louder { now + 1 } else { now.saturating_sub(1) };
        *volume = STEPS[next.min(STEPS.len() - 1)];
    }

    /// One line for each group, in percent.
    pub(crate) fn to_text(self) -> String {
        Group::ALL
            .map(|group| format!("{} {:.0}\n", group.saved_as(), self.of(group) * 100.0))
            .concat()
    }

    /// Reads one line of [`Volumes::to_text`]. Any other line changes nothing.
    pub(crate) fn read(&mut self, name: &str, value: &str) {
        let group = Group::ALL.into_iter().find(|group| group.saved_as() == name);
        if let (Some(group), Ok(percent)) = (group, value.parse::<u8>()) {
            *self.of_mut(group) = f32::from(percent.min(100)) / 100.0;
        }
    }
}

impl Group {
    /// Every group.
    pub(crate) const ALL: [Self; 3] = [Self::Effects, Self::Street, Self::Radio];

    fn saved_as(self) -> &'static str {
        match self {
            Self::Effects => "volume-effects",
            Self::Street => "volume-street",
            Self::Radio => "volume-radio",
        }
    }

    pub(crate) fn label(self, language: Language) -> &'static str {
        let (french, english) = match self {
            Self::Effects => ("Moto et voix", "Bike and voices"),
            Self::Street => ("Rue et météo", "Street and weather"),
            Self::Radio => ("Radio des bars", "Bar radio"),
        };
        in_language(language, french, english)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_volume_stops_at_silence_and_at_the_loudest() {
        let mut volumes = Volumes::default();
        volumes.turn(Group::Radio, true);
        assert_eq!(volumes, Volumes::default());
        (0..9).for_each(|_| volumes.turn(Group::Radio, false));
        assert_eq!(volumes, Volumes { radio: 0.0, ..Volumes::default() });
    }

    #[test]
    fn an_unreadable_volume_keeps_its_value() {
        let mut volumes = Volumes::default();
        volumes.read("volume-street", "loud");
        volumes.read("volume-radio", "250");
        assert_eq!(volumes, Volumes::default());
    }
}
