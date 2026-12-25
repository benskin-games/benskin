//! How tired the driver is, and how late his hands follow. The rule is in `benskin_sim::fatigue`.

use benskin_sim::fatigue::Fatigue;
use bevy::prelude::*;

use crate::{
    daylight::MORNING,
    reaction::{Cause, Reactions},
    weather::Day,
};

/// How tired the driver was at 7:00 this morning. Each saved game has its own.
#[derive(Resource, Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct WokeUp(pub Fatigue);

impl WokeUp {
    /// How tired he is now.
    #[must_use]
    pub fn now(self, day: &Day) -> Fatigue {
        self.0.after(day.hour() - MORNING)
    }
}

/// Lets the hands of a tired driver follow late.
pub struct TiredPlugin;

impl Plugin for TiredPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<WokeUp>()
            .init_resource::<Reactions>()
            .add_systems(FixedUpdate, slow_down.before(crate::bike::drive));
    }
}

fn slow_down(woke_up: Res<WokeUp>, day: Res<Day>, mut reactions: ResMut<Reactions>) {
    reactions.set(Cause::Tired, woke_up.now(&day).reaction());
}
