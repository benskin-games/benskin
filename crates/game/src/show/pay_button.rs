//! A button that pays for something beside the player, with an icon and its price on it. Such buttons
//! take the place of the one that mends the bike: they never show together.

use bevy::{ecs::system::SystemParam, prelude::*};

use crate::{
    bindings::Action,
    money_plate::number,
    on_foot_view::{BUTTON, GAP, button},
    settings_page::{KeyLetter, Page, Press, TITLE_FONT, riding},
    ui::SMALL,
    view::RIPE_PLANTAIN,
};

/// How wide its icon is, in logical pixels.
pub(crate) const ICON: f32 = 30.0;

/// What this press costs, in FCFA.
#[derive(Component)]
pub(crate) struct PriceOf(Press);

/// The button, hidden at first. The icon has the size [`ICON`].
pub(crate) fn pay_button(
    press: Press,
    name: &'static str,
    icon: impl Bundle,
    assets: &AssetServer,
) -> impl Bundle {
    let font = TextFont {
        font: assets.load(TITLE_FONT).into(),
        font_size: FontSize::Px(SMALL),
        ..default()
    };
    let text = (Text::default(), font, TextColor(RIPE_PLANTAIN), TextLayout::no_wrap());
    let column = Node {
        flex_direction: FlexDirection::Column,
        align_items: AlignItems::Center,
        ..default()
    };
    (
        button(press, name, BUTTON + GAP, 0.0),
        children![
            (column, children![icon, (PriceOf(press), text)]),
            KeyLetter::on_a_button(Action::Mend, assets)
        ],
    )
}

/// The buttons that pay for something.
#[derive(SystemParam)]
pub(crate) struct PayButtons<'w, 's> {
    page: Option<Res<'w, Page>>,
    buttons: Query<'w, 's, (&'static Press, &'static mut Visibility)>,
    texts: Query<'w, 's, (&'static PriceOf, &'static mut Text)>,
}

impl PayButtons<'_, '_> {
    /// Shows the button of this press while the player can pay, and writes its price.
    pub(crate) fn show(&mut self, press: Press, is_offered: bool, price: i64) {
        let is_seen = is_offered && riding(self.page.as_ref().map(Res::clone));
        let seen = if is_seen { Visibility::Inherited } else { Visibility::Hidden };
        for (_, mut look) in self.buttons.iter_mut().filter(|(it, _)| **it == press) {
            look.set_if_neq(seen);
        }
        let words = number(price);
        for (_, mut text) in self.texts.iter_mut().filter(|(it, _)| it.0 == press) {
            if text.0 != words {
                text.0.clone_from(&words);
            }
        }
    }
}
