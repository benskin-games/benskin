//! A plate over the street, with a line of buttons.

use benskin_sim::night::Risk;
use bevy::prelude::*;

use super::{NightAsk, Says, Tells};
use crate::{
    settings_page::{Page, Press, SIDE, TEXT_FONT, TITLE_FONT, button_node},
    ui::{BODY, SMALL, TITLE},
    view::{CHARCOAL, CREAM, RIPE_PLANTAIN},
};

// Sizes are in logical pixels.
const WIDTH: f32 = 620.0;
const APART: f32 = 12.0;
/// The height of the plate, also before its font is there.
const HEIGHT: f32 = 180.0;
/// At least. The buttons share the rest of the line, and four of them fit on the smallest phone.
const BUTTON: f32 = 100.0;
const BETWEEN: f32 = 8.0;

/// The whole screen, so that the plate is in its middle.
#[derive(Component)]
pub(super) struct Screen;

pub(super) fn build(mut commands: Commands, assets: Res<AssetServer>) {
    let words = |says, size, color| {
        let file = if size > SMALL { TITLE_FONT } else { TEXT_FONT };
        let font =
            TextFont { font: assets.load(file).into(), font_size: FontSize::Px(size), ..default() };
        let is_button = matches!(says, Says::Back | Says::Repair | Says::Guard | Says::Sleep);
        let side = if is_button { Justify::Center } else { Justify::Left };
        (says, Text::default(), font, TextColor(color), TextLayout::justify(side))
    };
    let button = |ask| {
        let node = Node { border: UiRect::all(px(1)), flex_grow: 1.0, ..button_node(px(BUTTON)) };
        (Press::Night(ask), node, BorderColor::all(CREAM.with_alpha(0.4)))
    };
    let screen = Node {
        position_type: PositionType::Absolute,
        width: percent(100),
        height: percent(100),
        padding: UiRect::all(px(SIDE)),
        align_items: AlignItems::Center,
        justify_content: JustifyContent::Center,
        ..default()
    };
    let plate = Node {
        width: percent(100),
        max_width: px(WIDTH),
        min_height: px(HEIGHT),
        flex_direction: FlexDirection::Column,
        padding: UiRect::all(px(2.0 * APART)),
        row_gap: px(APART),
        border_radius: BorderRadius::all(px(12)),
        ..default()
    };
    let row = Node {
        justify_content: JustifyContent::SpaceBetween,
        flex_wrap: FlexWrap::Wrap,
        column_gap: px(BETWEEN),
        row_gap: px(BETWEEN),
        margin: UiRect::top(auto()),
        ..default()
    };
    commands
        .spawn((
            Screen,
            Name::new("The night"),
            screen,
            BackgroundColor(CHARCOAL.with_alpha(0.6)),
            GlobalZIndex(1),
            Visibility::Hidden,
        ))
        .with_children(|screen| {
            screen.spawn((plate, BackgroundColor(CHARCOAL))).with_children(|plate| {
                plate.spawn(words(Says::Title, TITLE, RIPE_PLANTAIN));
                plate.spawn(words(Says::Risk, BODY, CREAM));
                plate.spawn(words(Says::Advice, SMALL, CREAM));
                plate.spawn(words(Says::Bill, SMALL, CREAM));
                plate.spawn(row).with_children(|row| {
                    row.spawn((button(NightAsk::Back), children![words(Says::Back, SMALL, CREAM)]));
                    row.spawn((
                        button(NightAsk::Repair),
                        children![words(Says::Repair, SMALL, CREAM)],
                    ));
                    row.spawn((
                        button(NightAsk::Guard),
                        children![words(Says::Guard, SMALL, CREAM)],
                    ));
                    row.spawn((
                        button(NightAsk::Sleep),
                        BackgroundColor(RIPE_PLANTAIN),
                        children![words(Says::Sleep, BODY, CHARCOAL)],
                    ));
                });
            });
        });
}

/// The words of the risk are yellow where many bikes disappear, because red on the plate is hard to
/// read. What nobody can pay is faint.
pub(super) fn color(tells: Res<Tells>, mut texts: Query<(&Says, &mut TextColor)>) {
    for (says, mut color) in &mut texts {
        let is_bad = match *tells {
            Tells::Evening(offer, _) => offer.risk == Risk::High,
            Tells::Morning(_, night, _) => night.robbed,
            Tells::Nothing => false,
        };
        let (guard, repair) = match *tells {
            Tells::Evening(offer, _) => {
                (offer.can_pay, offer.repair.is_some_and(|repair| repair.can_pay))
            }
            _ => (true, true),
        };
        let faint = |can_pay| CREAM.with_alpha(if can_pay { 1.0 } else { 0.4 });
        let now = match says {
            Says::Risk if is_bad => RIPE_PLANTAIN,
            Says::Risk => CREAM,
            Says::Guard => faint(guard),
            Says::Repair => faint(repair),
            _ => continue,
        };
        color.set_if_neq(TextColor(now));
    }
}

/// Shows the plate, and only the buttons that have words.
pub(super) fn show(
    page: Res<Page>,
    mut screen: Single<&mut Visibility, (With<Screen>, Without<Press>)>,
    texts: Query<(&Text, &ChildOf), With<Says>>,
    mut buttons: Query<&mut Visibility, With<Press>>,
) {
    let seen = |yes| if yes { Visibility::Inherited } else { Visibility::Hidden };
    screen.set_if_neq(seen(page.shows_night()));
    for (text, parent) in &texts {
        if let Ok(mut button) = buttons.get_mut(parent.parent()) {
            button.set_if_neq(seen(!text.0.is_empty()));
        }
    }
}
