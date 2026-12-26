//! The button that pays for a clean bike, with its price, and the drop of water that stands for it
//! there and on the map.

use bevy::prelude::*;

use crate::{
    fallen_poles::Hands,
    pay_button::{ICON, PayButtons, pay_button},
    purse::Purse,
    runaway::Prices,
    settings_page::Press,
    washing::Washers,
};

/// `cloth_blue` in the palette, lighter, so that it shows on `charcoal`.
const WATER: Color = Color::srgb_u8(0x7f, 0xb4, 0xe8);
/// How much of the place of an icon the drop takes: its tip needs the rest.
const SHARE: f32 = 0.62;

/// Shows the button. It needs `SettingsPagePlugin`, which reads the presses.
pub struct WashButtonPlugin;

impl Plugin for WashButtonPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, build).add_systems(Update, offer);
    }
}

/// A drop of water in the middle of a square this wide: a circle with one corner, turned up.
pub(crate) fn drop_of_water(width: f32) -> impl Bundle {
    let drop = Node {
        width: px(width * SHARE),
        height: px(width * SHARE),
        margin: UiRect::top(px(width * (1.0 - SHARE) / 2.0)),
        border_radius: BorderRadius { top_left: px(0).into(), ..BorderRadius::all(percent(50)) },
        ..default()
    };
    let place = Node {
        width: px(width),
        height: px(width),
        align_items: AlignItems::Center,
        justify_content: JustifyContent::Center,
        ..default()
    };
    let turned = UiTransform::from_rotation(Rot2::degrees(45.0));
    (place, children![(drop, turned, BackgroundColor(WATER))])
}

fn build(mut commands: Commands, assets: Res<AssetServer>) {
    commands.spawn(pay_button(Press::Wash, "Pay for a clean bike", drop_of_water(ICON), &assets));
}

fn offer(
    (purse, prices): (Res<Purse>, Res<Prices>),
    hands: Hands,
    washers: Washers,
    mut buttons: PayButtons,
) {
    let is_offered = washers.offer(&hands, &purse, &prices).is_some();
    buttons.show(Press::Wash, is_offered, prices.0.wash.bike);
}
