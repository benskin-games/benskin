//! The button on the screen that switches the headlamp. It blinks when the player needs light and
//! rides without.

use bevy::prelude::*;

use crate::{
    bike::Bike,
    headlamp::{self, HeadlampSwitch},
    look::Device,
    settings_page::{Page, Press, SIDE, TEXT_FONT, THUMB, riding, side},
    ui::SMALL,
    view::{CHARCOAL, CREAM, RIPE_PLANTAIN},
    weather::Day,
};

/// Between this button and the one of the settings above it, in logical pixels.
const GAP: f32 = 8.0;
/// How many times it blinks in a second.
const BLINKS: f32 = 1.5;

/// The button.
#[derive(Component)]
struct LampButton;
/// A part of the sign of a lamp.
#[derive(Component)]
struct Sign;
/// The key that does the same.
#[derive(Component)]
struct Key;

/// Shows the button. It needs `SettingsPagePlugin`, which reads the presses.
pub struct LampButtonPlugin;

impl Plugin for LampButtonPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, build).add_systems(Update, show);
    }
}

/// The sign on the switch of any car: the lamp, and three rays in front of it.
fn build(mut commands: Commands, assets: Res<AssetServer>) {
    let ray = || (Sign, Node { width: px(9), height: px(3), ..default() }, BackgroundColor(CREAM));
    let glass = Node {
        width: px(13),
        height: px(19),
        border_radius: BorderRadius::right(px(10)),
        ..default()
    };
    let rays = Node { flex_direction: FlexDirection::Column, row_gap: px(4), ..default() };
    let font = TextFont {
        font: assets.load(TEXT_FONT).into(),
        font_size: FontSize::Px(SMALL * 0.7),
        ..default()
    };
    let corner =
        Node { position_type: PositionType::Absolute, right: px(5), bottom: px(0), ..default() };
    commands.spawn((
        LampButton,
        Press::Lamp,
        Name::new("Headlamp button"),
        Node {
            position_type: PositionType::Absolute,
            top: px(SIDE + THUMB + GAP),
            width: px(THUMB),
            height: px(THUMB),
            column_gap: px(3),
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            border_radius: BorderRadius::all(px(8)),
            ..default()
        },
        BackgroundColor(CHARCOAL.with_alpha(0.7)),
        Visibility::Hidden,
        children![
            (rays, children![ray(), ray(), ray()]),
            (Sign, glass, BackgroundColor(CREAM)),
            (Key, corner, Text::new("L"), font, TextColor(CREAM), Visibility::Hidden),
        ],
    ));
}

/// The colour of the sign: bright when the lamp is on, and blinking when it should be.
fn color(is_on: bool, is_needed: bool, seconds: f32) -> Color {
    let blinks = is_needed && (seconds * BLINKS).fract() < 0.5;
    if is_on || blinks { RIPE_PLANTAIN } else { CREAM.with_alpha(0.6) }
}

fn show(
    (page, device): (Option<Res<Page>>, Option<Res<Device>>),
    (time, day): (Res<Time<Real>>, Res<Day>),
    window: Single<&Window>,
    switch: Single<&HeadlampSwitch, With<Bike>>,
    button: Single<(&mut Node, &mut Visibility), With<LampButton>>,
    mut signs: Query<&mut BackgroundColor, With<Sign>>,
    mut key: Single<&mut Visibility, (With<Key>, Without<LampButton>)>,
) {
    let seen = |yes| if yes { Visibility::Inherited } else { Visibility::Hidden };
    let (mut node, mut visibility) = button.into_inner();
    visibility.set_if_neq(seen(riding(page)));
    let right = px(side(window.width()));
    if node.right != right {
        node.right = right;
    }
    let types = device.is_some_and(|device| *device == Device::Keys);
    key.set_if_neq(seen(types));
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
