//! The button on the screen that switches the headlamp. It blinks when the player needs light and
//! rides without.

use bevy::prelude::*;

use crate::{
    bike::Bike,
    bindings::Action,
    headlamp::{self, HeadlampSwitch},
    settings_page::{Corner, KeyLetter, Page, Press, riding},
    view::{CREAM, RIPE_PLANTAIN},
    weather::Day,
};

/// How many times it blinks in a second.
const BLINKS: f32 = 1.5;

/// The button.
#[derive(Component)]
struct LampButton;
/// A part of the sign of a lamp.
#[derive(Component)]
struct Sign;

/// Shows the button. It needs `SettingsPagePlugin`, which reads the presses.
pub struct LampButtonPlugin;

impl Plugin for LampButtonPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, build).add_systems(Update, show);
    }
}

/// The sign on the switch of any car: the lamp, and three rays in front of it.
fn build(mut commands: Commands, assets: Res<AssetServer>) {
    let ray =
        || (Sign, Node { width: px(8), height: px(2.5), ..default() }, BackgroundColor(CREAM));
    let glass = Node {
        width: px(12),
        height: px(17),
        border_radius: BorderRadius::right(px(10)),
        ..default()
    };
    let sign = Node { column_gap: px(3), align_items: AlignItems::Center, ..default() };
    let rays = Node { flex_direction: FlexDirection::Column, row_gap: px(4), ..default() };
    commands.spawn((
        LampButton,
        Press::Lamp,
        Name::new("Headlamp button"),
        Corner::Lamp.button(),
        Visibility::Hidden,
        children![
            (
                sign,
                children![
                    (rays, children![ray(), ray(), ray()]),
                    (Sign, glass, BackgroundColor(CREAM)),
                ]
            ),
            KeyLetter::on_a_button(Action::Lamp, &assets),
        ],
    ));
}

/// The colour of the sign: bright when the lamp is on, and blinking when it should be.
fn color(is_on: bool, is_needed: bool, seconds: f32) -> Color {
    let blinks = is_needed && (seconds * BLINKS).fract() < 0.5;
    if is_on || blinks { RIPE_PLANTAIN } else { CREAM.with_alpha(0.6) }
}

fn show(
    page: Option<Res<Page>>,
    (time, day): (Res<Time<Real>>, Res<Day>),
    switch: Single<&HeadlampSwitch, With<Bike>>,
    mut button: Single<&mut Visibility, With<LampButton>>,
    mut signs: Query<&mut BackgroundColor, With<Sign>>,
) {
    let seen = |yes| if yes { Visibility::Inherited } else { Visibility::Hidden };
    button.set_if_neq(seen(riding(page)));
    let now = color(switch.0, headlamp::is_needed(&day), time.elapsed_secs());
    for mut sign in &mut signs {
        sign.set_if_neq(BackgroundColor(now));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_only_blinks_for_a_player_who_needs_light_and_has_none() {
        let colors = |is_on, is_needed| [0.0, 0.4].map(|at| color(is_on, is_needed, at));
        let [one, other] = colors(false, true);
        assert_ne!(one, other);
        assert_eq!(colors(true, true), [RIPE_PLANTAIN; 2]);
        let [one, other] = colors(false, false);
        assert!(one == other && one != RIPE_PLANTAIN);
    }
}
