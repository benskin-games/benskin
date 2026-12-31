//! A short line on a dark plate, in the middle under the plate of the money.

use bevy::prelude::*;

use crate::{
    settings_page::TEXT_FONT,
    ui::{PLATE, SMALL},
    view::{CHARCOAL, CREAM},
};

/// Under the plate of the money, in logical pixels.
pub(crate) const TOP: f32 = 52.0;
/// From one line to the one below it, in logical pixels.
pub(crate) const NEXT: f32 = 34.0;

/// The line, hidden and empty at first. `row` marks what shows or hides, and `words` the text in it. Nobody can
/// look for the row from its text: [while it is hidden](super::asleep), it hangs on something else.
pub(crate) fn notice(
    name: &'static str,
    top: f32,
    row: impl Component,
    words: impl Component,
    assets: &AssetServer,
) -> impl Bundle {
    let place = Node {
        position_type: PositionType::Absolute,
        top: px(top),
        width: percent(100),
        justify_content: JustifyContent::Center,
        ..default()
    };
    let plate = Node {
        padding: UiRect::axes(px(12), px(4)),
        min_height: px(28),
        max_width: percent(60),
        border_radius: BorderRadius::all(px(8)),
        ..default()
    };
    let font = TextFont {
        font: assets.load(TEXT_FONT).into(),
        font_size: FontSize::Px(SMALL),
        ..default()
    };
    let words = (words, Text::default(), font, TextColor(CREAM));
    (
        Name::new(name),
        row,
        place,
        Visibility::Hidden,
        children![(plate, BackgroundColor(CHARCOAL.with_alpha(PLATE)), children![words])],
    )
}
