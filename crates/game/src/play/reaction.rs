//! How late the bike answers the player, for each thing that slows the driver down, and what is left
//! of his attention. The rules are in `benskin_sim::reaction` and `benskin_sim::focus`.

use benskin_sim::{
    fatigue::Fatigue,
    focus::Mood,
    reaction::{Delay, Reaction},
};
use bevy::prelude::*;

use crate::{bike::Controls, games::OpenGame};

/// What slows the driver down.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Cause {
    /// He has been awake for too long.
    Tired,
    /// He drank alcohol.
    Drunk,
}

/// How the driver reacts now. `BikePlugin` holds it, since it drives with it.
#[derive(Resource, Debug, Clone, Default)]
pub struct Reactions {
    causes: [Reaction; 2],
    fatigue: Fatigue,
    mood: Mood,
    on_the_way: Delay<Controls>,
}

impl Reactions {
    /// How much this cause slows him down, from now on.
    pub fn set(&mut self, cause: Cause, reaction: Reaction) {
        self.causes[cause as usize] = reaction;
    }

    /// How much this cause alone slows him down now.
    #[must_use]
    pub fn of(&self, cause: Cause) -> Reaction {
        self.causes[cause as usize]
    }

    /// Some seconds pass for a driver who is this tired.
    pub(crate) fn pass_time(&mut self, fatigue: Fatigue, seconds: f32) {
        self.fatigue = fatigue;
        self.mood.pass(seconds);
        self.set(Cause::Tired, self.mood.reaction(fatigue));
    }

    /// Something shocks him this hard, from 0 to 1. Returns for how many hours it tires him.
    pub(crate) fn shock(&mut self, hard: f32) -> f32 {
        self.mood.shock(hard)
    }

    /// He slept, or another morning came.
    pub(crate) fn forget(&mut self) {
        self.mood = Mood::default();
    }

    /// All the causes together.
    #[must_use]
    pub fn now(&self) -> Reaction {
        self.causes.into_iter().fold(Reaction::SHARP, Reaction::and)
    }

    /// What is left of his attention, from 0 to 1.
    #[must_use]
    pub fn focus(&self) -> f32 {
        self.mood.focus(self.fatigue, self.causes[Cause::Drunk as usize])
    }

    /// How tired he feels. A shock keeps his eyes open, however tired he is.
    pub(crate) fn feels(&self) -> Fatigue {
        if self.mood.is_frightened() { Fatigue::default() } else { self.mood.feels(self.fatigue) }
    }

    /// What the bike does while the player asks this for some seconds.
    pub(crate) fn pass(&mut self, asked: Controls, seconds: f32) -> Controls {
        let late = self.now().late();
        self.on_the_way.pass(asked, late, seconds)
    }
}

/// Another game has another driver. Each cause sets its own again.
pub(crate) fn wake_up(mut reactions: ResMut<Reactions>) {
    *reactions = Reactions::default();
}

/// Forgets the driver of the last game.
pub(crate) fn add(app: &mut App) {
    app.init_resource::<Reactions>().add_systems(OpenGame, wake_up);
}

#[cfg(test)]
mod tests {
    use super::*;

    const LEFT: Controls = Controls { throttle: 1.0, steer: 1.0 };

    #[test]
    fn a_rested_and_sober_driver_answers_at_once() {
        assert_eq!(Reactions::default().pass(LEFT, 0.1), LEFT);
    }

    #[test]
    fn both_causes_count_and_each_one_ends_alone() {
        let mut reactions = Reactions::default();
        reactions.set(Cause::Tired, Reaction::new(0.1, 0.9));
        reactions.set(Cause::Drunk, Reaction::new(0.2, 0.5));
        assert_eq!(reactions.now(), Reaction::new(0.1 + 0.2, 0.9 * 0.5));
        reactions.set(Cause::Drunk, Reaction::SHARP);
        assert_eq!(reactions.now(), Reaction::new(0.1, 0.9));
    }

    #[test]
    fn a_drunk_driver_brakes_late() {
        let brake = Controls { throttle: -1.0, steer: 0.0 };
        let mut reactions = Reactions::default();
        reactions.set(Cause::Drunk, Reaction::new(0.3, 0.5));
        assert_eq!(reactions.pass(brake, 0.1), Controls::default());
        let answered = (0..9).any(|_| reactions.pass(brake, 0.1) == brake);
        assert!(answered);
    }
}
