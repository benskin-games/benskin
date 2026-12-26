//! The button that pays the crew for the fallen pole beside the player, with its price.

use bevy::prelude::*;

use crate::{
    fallen_poles::{FallenPoles, Hands},
    pay_button::{ICON, PayButtons, pay_button},
    purse::Purse,
    runaway::Prices,
    settings_page::Press,
};

/// Shows the button. It needs `SettingsPagePlugin`, which reads the presses.
pub struct PoleButtonPlugin;

impl Plugin for PoleButtonPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, build).add_systems(Update, offer);
    }
}

fn build(mut commands: Commands, assets: Res<AssetServer>) {
    let node = Node { width: px(ICON), height: px(ICON), ..default() };
    let icon = (node, ImageNode::new(assets.load("icons/map-repair-shop.png")));
    commands.spawn(pay_button(Press::RaisePole, "Pay for the pole", icon, &assets));
}

fn offer(
    (poles, purse, prices): (Res<FallenPoles>, Res<Purse>, Res<Prices>),
    hands: Hands,
    mut buttons: PayButtons,
) {
    let is_offered = hands.offer(&poles, &purse, &prices).is_some();
    buttons.show(Press::RaisePole, is_offered, prices.0.poles.repair);
}
