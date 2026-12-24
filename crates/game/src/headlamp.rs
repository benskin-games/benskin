//! The switch of the headlamp: who rides with light, and when it is needed.
//!
//! The switch says nothing about the lamp itself. A lamp shines when its switch is on and it is not
//! broken: [`Damage`](crate::parts::Damage) knows that.

use benskin_sim::weather::Weather;
use bevy::prelude::*;

use crate::{bike::Bike, cars::Car, daylight::Daylight, riders::OtherRider, weather::Day};

/// How far the street lamps are turned up when night falls for a driver, from 0 to 1.
const NIGHT_FALLS: f32 = 0.3;
/// One rider in this many has a lamp that does not work, and rides without light.
const ONE_WITHOUT: u32 = 7;

/// Whether the lamps of a vehicle are switched on, in front and behind.
#[derive(Component, Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct HeadlampSwitch(pub bool);

/// The player turns their switch.
#[derive(Message, Debug, Clone, Copy, PartialEq, Eq)]
pub struct Flip;

/// Turns the switches of the player, of the other riders and of the cars.
pub struct HeadlampPlugin;

impl Plugin for HeadlampPlugin {
    fn build(&self, app: &mut App) {
        app.add_message::<Flip>()
            .add_systems(PreUpdate, (switch_by_the_hour, flip, others_switch, cars_switch).chain());
    }
}

/// Whether a careful driver rides with light now: in the rain and in the dark.
#[must_use]
pub fn is_needed(day: &Day) -> bool {
    day.weather() == Weather::Rain || is_dark(day)
}

/// Whether the street lamps are lit.
pub(crate) fn is_dark(day: &Day) -> bool {
    Daylight::at(day.hour()).lamps > NIGHT_FALLS
}

/// The driver turns the lamp on by himself when night falls, and off in the morning. The rain is up
/// to the player.
fn switch_by_the_hour(
    day: Res<Day>,
    mut was_dark: Local<bool>,
    mut bikes: Query<&mut HeadlampSwitch, With<Bike>>,
) {
    let dark = is_dark(&day);
    if dark == *was_dark {
        return;
    }
    for mut switch in &mut bikes {
        switch.0 = dark;
        *was_dark = dark;
    }
}

fn flip(mut flips: MessageReader<Flip>, mut bikes: Query<&mut HeadlampSwitch, With<Bike>>) {
    for _ in flips.read() {
        for mut switch in &mut bikes {
            switch.0 = !switch.0;
        }
    }
}

fn others_switch(day: Res<Day>, mut riders: Query<(&OtherRider, &mut HeadlampSwitch)>) {
    let needed = is_needed(&day);
    for (rider, mut switch) in &mut riders {
        switch.set_if_neq(HeadlampSwitch(needed && has_a_lamp(rider.number())));
    }
}

/// The lamps of a car always work.
fn cars_switch(day: Res<Day>, mut cars: Query<&mut HeadlampSwitch, With<Car>>) {
    let needed = HeadlampSwitch(is_needed(&day));
    for mut switch in &mut cars {
        switch.set_if_neq(needed);
    }
}

/// Whether the lamp of the rider with this number works.
fn has_a_lamp(number: u32) -> bool {
    number % ONE_WITHOUT != ONE_WITHOUT - 1
}

#[cfg(test)]
mod tests {
    use benskin_sim::weather::Sky;

    use super::*;

    fn game(weather: Weather, hour: f32) -> App {
        let mut app = App::new();
        app.add_plugins(HeadlampPlugin).insert_resource(day(weather, hour));
        app.world_mut().spawn((Bike, Transform::default()));
        app.update();
        app
    }

    fn day(weather: Weather, hour: f32) -> Day {
        Day::under(Sky::always(weather)).at_hour(hour)
    }

    fn is_on(app: &mut App) -> bool {
        let world = app.world_mut();
        world.query_filtered::<&HeadlampSwitch, With<Bike>>().single(world).unwrap().0
    }

    #[test]
    fn light_is_needed_in_the_rain_and_in_the_dark() {
        assert!(is_needed(&day(Weather::Rain, 12.0)));
        assert!(is_needed(&day(Weather::Dry, 20.0)));
        assert!(!is_needed(&day(Weather::Dry, 12.0)));
        assert!(!is_needed(&day(Weather::StrongSun, 12.0)));
    }

    #[test]
    fn in_the_rain_the_player_turns_the_lamp_on_and_off() {
        let mut app = game(Weather::Rain, 12.0);
        assert!(!is_on(&mut app));
        for expected in [true, false] {
            app.world_mut().write_message(Flip);
            app.update();
            app.update();
            assert_eq!(is_on(&mut app), expected);
        }
    }

    #[test]
    fn at_nightfall_the_lamp_turns_on_once_and_the_player_can_turn_it_off() {
        let mut app = game(Weather::Dry, 12.0);
        app.insert_resource(day(Weather::Dry, 20.0));
        app.update();
        assert!(is_on(&mut app));
        app.world_mut().write_message(Flip);
        app.update();
        app.update();
        assert!(!is_on(&mut app));
        app.insert_resource(day(Weather::Dry, 7.0));
        app.update();
        app.insert_resource(day(Weather::Dry, 20.0));
        app.update();
        assert!(is_on(&mut app), "the next night");
    }

    #[test]
    fn a_game_that_starts_at_night_starts_with_light() {
        assert!(is_on(&mut game(Weather::Dry, 21.0)));
    }

    #[test]
    fn few_riders_have_no_lamp_that_works() {
        let without = (0..8).filter(|number| !has_a_lamp(*number)).count();
        assert_eq!(without, 1);
    }
}
