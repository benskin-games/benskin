//! Where each part of the counter is on the screen.

use benskin_sim::{shop::Item, wallet::Pays};
use bevy::prelude::*;

use super::{APART, words::Says};
use crate::{
    counter::Goods,
    settings_page::{Press, TEXT_FONT, TITLE_FONT, button_node},
    ui::{BODY, SMALL, TITLE},
    view::{CHARCOAL, CREAM, RIPE_PLANTAIN},
};

// Sizes are in logical pixels.
const EDGE: f32 = 3.0;
/// High enough for a thumb and two lines of words.
const BUTTON: f32 = 56.0;
/// The widest that the lines become on a large screen.
const WIDEST: f32 = 900.0;
/// The highest that the cards become, so that they stay cards.
const HIGHEST: f32 = 340.0;

/// The whole counter.
#[derive(Component)]
pub(super) struct Screen;
/// The line of the repair or of the driver's own bike, or the card of a thing.
#[derive(Component)]
pub(super) struct Card(pub(super) Goods);
/// The tick on something that the bike has.
#[derive(Component)]
pub(super) struct Tick(pub(super) Goods);
/// Where the picture of a thing stands.
#[derive(Component)]
pub(super) struct Shelf;
/// What holds the cards.
#[derive(Component)]
pub(super) struct Cards;

pub(super) fn build(mut commands: Commands, assets: &AssetServer) {
    let words = |says, size, color| {
        let is_strong = size > SMALL || matches!(says, Says::Pay(_));
        let file = if is_strong { TITLE_FONT } else { TEXT_FONT };
        let font =
            TextFont { font: assets.load(file).into(), font_size: FontSize::Px(size), ..default() };
        (says, Text::default(), font, TextColor(color))
    };
    let line = || Node {
        width: percent(100),
        max_width: px(WIDEST),
        flex_shrink: 0.0,
        align_items: AlignItems::Center,
        justify_content: JustifyContent::SpaceBetween,
        column_gap: px(APART),
        ..default()
    };
    let framed = |node: Node| {
        let node =
            Node { border: UiRect::all(px(EDGE)), border_radius: BorderRadius::all(px(8)), ..node };
        (node, BorderColor::all(Color::NONE), BackgroundColor(CREAM.with_alpha(0.05)))
    };

    let screen = commands
        .spawn((
            Screen,
            Name::new("Counter"),
            Node {
                position_type: PositionType::Absolute,
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                row_gap: px(APART),
                ..default()
            },
            BackgroundColor(CHARCOAL),
            GlobalZIndex(1),
        ))
        .id();

    commands.spawn((ChildOf(screen), line())).with_children(|top| {
        top.spawn(words(Says::Title, TITLE, RIPE_PLANTAIN));
        let coin = Node { width: px(24), height: px(24), ..default() };
        let money = Node {
            flex_shrink: 0.0,
            align_items: AlignItems::Center,
            column_gap: px(APART),
            ..default()
        };
        top.spawn((
            money,
            children![
                (coin, ImageNode::new(assets.load("icons/money.png"))),
                (words(Says::Money, BODY, CREAM), TextLayout::no_wrap()),
            ],
        ));
    });

    for goods in Goods::ALL.into_iter().filter(|goods| !goods.is_a_card()) {
        let row =
            Node { min_height: px(BUTTON - APART), padding: UiRect::axes(px(10), px(0)), ..line() };
        commands.spawn((
            Card(goods),
            Press::Choose(goods),
            ChildOf(screen),
            framed(row),
            children![
                (
                    Node { flex_shrink: 1.0, min_width: px(0), ..default() },
                    children![words(Says::Name(goods), SMALL, CREAM)],
                ),
                (words(Says::Price(goods), BODY, RIPE_PLANTAIN), TextLayout::no_wrap()),
            ],
        ));
    }

    let cards = commands
        .spawn((
            Cards,
            ChildOf(screen),
            Node {
                display: Display::Grid,
                grid_auto_rows: GridTrack::minmax(
                    MinTrackSizingFunction::Px(0.0),
                    MaxTrackSizingFunction::Fraction(1.0),
                ),
                flex_grow: 1.0,
                flex_shrink: 1.0,
                min_height: px(0),
                align_items: AlignItems::Stretch,
                row_gap: px(APART),
                ..line()
            },
        ))
        .id();
    for item in Item::ALL {
        build_card(&mut commands, assets, cards, item, &words, &framed);
    }

    commands
        .spawn((ChildOf(screen), Node { flex_wrap: FlexWrap::Wrap, row_gap: px(APART), ..line() }))
        .with_children(|bottom| {
            for pays in [Pays::Cash, Pays::Phone] {
                bottom.spawn((
                    Press::Pay(pays),
                    Node {
                        height: px(BUTTON),
                        flex_grow: 1.0,
                        flex_direction: FlexDirection::Column,
                        border: UiRect::all(px(EDGE)),
                        padding: UiRect::axes(px(6), px(0)),
                        ..button_node(auto())
                    },
                    BorderColor::all(Color::NONE),
                    BackgroundColor(RIPE_PLANTAIN),
                    children![
                        (words(Says::Pay(pays), SMALL, CHARCOAL), TextLayout::no_wrap()),
                        (words(Says::Holds(pays), SMALL, CHARCOAL), TextLayout::no_wrap()),
                    ],
                ));
            }
            bottom.spawn((
                Press::Close,
                Node { height: px(BUTTON), ..button_node(px(104)) },
                BackgroundColor(CREAM.with_alpha(0.2)),
                children![words(Says::Leave, BODY, CREAM)],
            ));
        });
}

fn build_card<W: Bundle, F: Bundle>(
    commands: &mut Commands,
    assets: &AssetServer,
    cards: Entity,
    item: Item,
    words: &impl Fn(Says, f32, Color) -> W,
    framed: &impl Fn(Node) -> F,
) {
    let goods = Goods::Object(item);
    let picture = match item {
        Item::Umbrella => "icons/umbrella.png",
        Item::Padlock => "icons/padlock.png",
        Item::Finish => "icons/finish.png",
        Item::TrailBike => "icons/trail.png",
        Item::Scooter => "icons/scooter.png",
        Item::Giant => "icons/giant.png",
        Item::Keke => "icons/keke.png",
        Item::Cargo => "icons/cargo.png",
    };
    let card = Node {
        // The cards share the room, whatever their words need.
        min_width: px(0),
        min_height: px(0),
        max_height: px(HIGHEST),
        flex_direction: FlexDirection::Column,
        overflow: Overflow::clip(),
        ..default()
    };
    // The picture takes the height that the words leave.
    let shelf = Node {
        flex_grow: 1.0,
        flex_basis: px(0),
        min_height: px(0),
        overflow: Overflow::clip(),
        ..default()
    };
    // It takes no part in the layout, or the picture would ask for its own height.
    let frame = Node {
        position_type: PositionType::Absolute,
        width: percent(100),
        height: percent(100),
        justify_content: JustifyContent::Center,
        ..default()
    };
    let tick = Node {
        position_type: PositionType::Absolute,
        top: px(4),
        right: px(4),
        width: px(28),
        height: px(28),
        ..default()
    };
    let texts = Node {
        flex_direction: FlexDirection::Column,
        flex_shrink: 0.0,
        padding: UiRect::axes(px(6), px(2)),
        ..default()
    };
    commands
        .spawn((Card(goods), Press::Choose(goods), ChildOf(cards), framed(card)))
        .with_children(|card| {
            card.spawn((
                Shelf,
                shelf,
                BackgroundColor(CREAM),
                children![(
                    frame,
                    children![(
                        ImageNode::new(assets.load(picture)),
                        Node { height: percent(100), ..default() },
                    )],
                )],
            ));
            card.spawn((
                texts,
                children![
                    words(Says::Name(goods), BODY, CREAM),
                    words(Says::Price(goods), SMALL, RIPE_PLANTAIN),
                    words(Says::Effect(item), SMALL, CREAM),
                ],
            ));
            card.spawn((
                Tick(goods),
                tick,
                ImageNode::new(assets.load("icons/check.png")),
                BackgroundColor(CHARCOAL),
                Visibility::Hidden,
            ));
        });
}
