//! Where the games and the buttons are, on every screen.

use bevy::{prelude::*, window::PrimaryWindow};

use super::{Choice, GAMES, GameAsk, Says};
use crate::{
    settings_page::{Page, Press, TEXT_FONT, TITLE_FONT, button_node, side},
    ui::{BODY, SMALL, TITLE},
    view::{CHARCOAL, CREAM, RIPE_PLANTAIN},
};

// Sizes are in logical pixels.
/// From one card to the next, and from one line to the next.
const APART: f32 = 12.0;
const EDGE: f32 = 3.0;
/// The height of a card, also before its font is there.
const CARD: f32 = 112.0;
/// The widest that the cards become on a large screen.
const WIDEST: f32 = 900.0;

/// The whole screen.
#[derive(Component)]
pub(super) struct Screen;

/// The card of this game.
#[derive(Component)]
pub(super) struct Card(usize);

pub(super) fn build(mut commands: Commands, assets: Res<AssetServer>) {
    let words = |says, size, color| {
        let file = if size > SMALL { TITLE_FONT } else { TEXT_FONT };
        let font =
            TextFont { font: assets.load(file).into(), font_size: FontSize::Px(size), ..default() };
        (says, Text::default(), font, TextColor(color))
    };
    let row =
        || Node { width: percent(100), max_width: px(WIDEST), column_gap: px(APART), ..default() };
    let button = |press, width| {
        let node = Node { border: UiRect::all(px(1)), ..button_node(px(width)) };
        (press, node, BorderColor::all(CREAM.with_alpha(0.4)))
    };
    let card = |game| {
        let node = Node {
            // The cards share the width, whatever their words need.
            flex_grow: 1.0,
            flex_basis: px(0),
            min_width: px(0),
            min_height: px(CARD),
            flex_direction: FlexDirection::Column,
            padding: UiRect::axes(px(APART), px(6)),
            border: UiRect::all(px(EDGE)),
            border_radius: BorderRadius::all(px(8)),
            ..default()
        };
        (
            Card(game),
            Press::Game(GameAsk::Mark(game)),
            node,
            BorderColor::all(Color::NONE),
            BackgroundColor(CREAM.with_alpha(0.05)),
            children![
                words(Says::Name(game), BODY, CREAM),
                words(Says::Day(game), SMALL, CREAM),
                words(Says::Money(game), SMALL, RIPE_PLANTAIN),
                words(Says::Bike(game), SMALL, CREAM),
            ],
        )
    };

    let screen = Node {
        position_type: PositionType::Absolute,
        flex_direction: FlexDirection::Column,
        align_items: AlignItems::Center,
        justify_content: JustifyContent::Center,
        row_gap: px(APART),
        ..default()
    };
    commands
        .spawn((
            Screen,
            Name::new("Choice of a game"),
            screen,
            BackgroundColor(CHARCOAL),
            // Over the dark sheet that hides the town while it loads, and under the settings.
            GlobalZIndex(3),
            ZIndex(-1),
        ))
        .with_children(|screen| {
            screen.spawn((row(), children![words(Says::Title, TITLE, RIPE_PLANTAIN)]));
            screen.spawn(row()).with_children(|cards| {
                (0..GAMES).for_each(|game| _ = cards.spawn(card(game)));
            });
            let last = Node { justify_content: JustifyContent::SpaceBetween, ..row() };
            screen.spawn(last).with_children(|buttons| {
                buttons.spawn((
                    button(Press::Open, 165.0),
                    children![words(Says::Settings, SMALL, CREAM)],
                ));
                buttons.spawn((
                    button(Press::Game(GameAsk::New), 165.0),
                    children![words(Says::New, SMALL, CREAM)],
                ));
                buttons.spawn((
                    Press::Game(GameAsk::Play),
                    Node { flex_shrink: 0.0, ..button_node(px(180)) },
                    BackgroundColor(RIPE_PLANTAIN),
                    children![words(Says::Play, BODY, CHARCOAL)],
                ));
            });
        });
}

/// Fills the window, and keeps the cards away from a notch.
pub(super) fn fit(
    window: Single<Ref<Window>, With<PrimaryWindow>>,
    screen: Single<(&mut Node, Ref<Screen>)>,
) {
    let (mut node, new) = screen.into_inner();
    if window.is_changed() || new.is_added() {
        (node.width, node.height) = (px(window.width()), px(window.height()));
        node.padding = UiRect::axes(px(side(window.width())), px(8));
    }
}

/// Marks the game that the yellow button plays.
pub(super) fn mark(choice: Res<Choice>, mut cards: Query<(&Card, &mut BorderColor)>) {
    for (card, mut border) in &mut cards {
        let color = if card.0 == choice.marked { RIPE_PLANTAIN } else { CREAM.with_alpha(0.15) };
        border.set_if_neq(BorderColor::all(color));
    }
}

/// Leaves the place to the settings while they are open.
pub(super) fn show(page: Res<Page>, mut screen: Single<&mut Visibility, With<Screen>>) {
    let shows = page.shows_title();
    screen.set_if_neq(if shows { Visibility::Inherited } else { Visibility::Hidden });
}
