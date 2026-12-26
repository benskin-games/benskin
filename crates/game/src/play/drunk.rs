//! How drunk the driver is now, and how that slows him down. The rule is in `benskin_sim::drink`.
//!
//! It goes away while he rides, walks or sits, and with a night of sleep. A day that ends
//! while he works does not make him sober.

use benskin_sim::drink::Drunk;
use bevy::prelude::*;

use crate::{
    bike,
    reaction::{Cause, Reactions},
    theft::night::Morning,
};

/// How drunk the driver is. The savings bring it back in the game that opens.
#[derive(Resource, Debug, Clone, Copy, Default, PartialEq)]
pub struct HowDrunk(pub Drunk);

/// Slows a drunk driver down, and sobers him up.
pub struct DrunkPlugin;

impl Plugin for DrunkPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<HowDrunk>()
            .init_resource::<Reactions>()
            .add_message::<Morning>()
            .add_systems(FixedUpdate, sober_up.before(bike::drive));
    }
}

fn sober_up(
    time: Res<Time>,
    mut mornings: MessageReader<Morning>,
    mut drunk: ResMut<HowDrunk>,
    mut reactions: ResMut<Reactions>,
) {
    let slept = mornings.read().count() > 0;
    let now = if slept { Drunk::SOBER } else { drunk.0.later(time.delta_secs()) };
    drunk.set_if_neq(HowDrunk(now));
    let reaction = now.reaction();
    if reactions.of(Cause::Drunk) != reaction {
        reactions.set(Cause::Drunk, reaction);
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use benskin_sim::night::Bill;

    use super::*;

    fn game(beers: f32) -> App {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .insert_resource(HowDrunk(Drunk::after(beers)))
            .init_resource::<Reactions>()
            .add_message::<Morning>()
            .add_systems(Update, sober_up);
        app
    }

    #[test]
    fn a_drunk_driver_reacts_late_until_he_is_sober() {
        let mut app = game(2.0);
        app.update();
        let late = |app: &App| app.world().resource::<Reactions>().now().late();
        assert!(late(&app) > 0.1);
        app.insert_resource(HowDrunk(Drunk::SOBER));
        app.world_mut().resource_mut::<Time<Virtual>>().advance_by(Duration::from_secs(1));
        app.update();
        assert_eq!(late(&app), 0.0);
    }

    #[test]
    fn a_night_of_sleep_makes_him_sober() {
        let mut app = game(4.0);
        app.world_mut().write_message(Morning { robbed: false, bill: Bill::default() });
        app.update();
        assert!(app.world().resource::<HowDrunk>().0.is_sober());
    }
}
