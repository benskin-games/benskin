//! The button that pays the crew for the fallen pole beside the player, with its price.

use bevy::prelude::*;

use crate::{
    bindings::Action,
    fallen_poles::{FallenPoles, Hands},
    money_plate::number,
    on_foot_view::{BUTTON, GAP, button},
    purse::Purse,
    runaway::Prices,
    settings_page::{KeyLetter, Page, Press, TITLE_FONT, riding},
    ui::SMALL,
    view::RIPE_PLANTAIN,
};

/// In logical pixels.
const ICON: f32 = 30.0;

/// What the crew asks for, in FCFA.
#[derive(Component)]
struct PolePrice;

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
    let font = TextFont {
        font: assets.load(TITLE_FONT).into(),
        font_size: FontSize::Px(SMALL),
        ..default()
    };
    let price = (PolePrice, Text::default(), font, TextColor(RIPE_PLANTAIN), TextLayout::no_wrap());
    let column = Node {
        flex_direction: FlexDirection::Column,
        align_items: AlignItems::Center,
        ..default()
    };
    // It takes the place of the button that mends the bike: they never show together.
    commands.spawn((
        button(Press::RaisePole, "Pay for the pole", BUTTON + GAP, 0.0),
        children![(column, children![icon, price]), KeyLetter::on_a_button(Action::Mend, &assets)],
    ));
}

fn offer(
    page: Option<Res<Page>>,
    (poles, purse, prices): (Res<FallenPoles>, Res<Purse>, Res<Prices>),
    hands: Hands,
    mut buttons: Query<(&Press, &mut Visibility)>,
    mut texts: Query<&mut Text, With<PolePrice>>,
) {
    let offers = hands.offer(&poles, &purse, &prices).is_some() && riding(page);
    let seen = if offers { Visibility::Inherited } else { Visibility::Hidden };
    for (_, mut look) in buttons.iter_mut().filter(|(press, _)| **press == Press::RaisePole) {
        look.set_if_neq(seen);
    }
    let words = number(prices.0.poles.repair);
    for mut text in &mut texts {
        if text.0 != words {
            text.0.clone_from(&words);
        }
    }
}
