//! The cards with the drinks, the line under the glass that sways, and the button that opens the door.

use benskin_sim::drink::Drink;
use bevy::prelude::*;

use super::{Free, Says, Tells};
use crate::{
    bar::{AtTheBar, BarAsk, Bars},
    bike::Bike,
    bindings::Action,
    drunk::HowDrunk,
    on_foot::{self, OnFoot},
    on_foot_view::{BUTTON, GAP, button},
    runaway::Prices,
    settings_page::{
        KeyLetter, Page, Press, SIDE, TEXT_FONT, THUMB, TITLE_FONT, button_node, riding,
    },
    ui::{BODY, PLATE, SMALL},
    view::{CHARCOAL, CREAM, RIPE_PLANTAIN},
};

// Sizes are in logical pixels.
const CARD: f32 = 190.0;
const APART: f32 = 12.0;
/// The line along which the glass sways.
const LINE: f32 = 420.0;
const LINE_HIGH: f32 = 22.0;
const MARK: f32 = 8.0;
const ICON: f32 = 40.0;

/// What shows only while the page tells some things.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Shown {
    /// All the visit long, at the counter.
    AtTheCounter,
    /// Only with the drinks to choose from.
    WithTheDrinks,
    /// Only with a glass in his hand.
    WithAGlass,
    /// The large part of the screen that a thumb presses.
    Anywhere,
}

/// Where the glass is on the line.
#[derive(Component)]
pub(super) struct Mark;

/// Where the mouth is on the line.
#[derive(Component)]
pub(super) struct Mouth;

pub(super) fn build(mut commands: Commands, assets: Res<AssetServer>) {
    let words = |says, size, color| {
        let file = if size > SMALL { TITLE_FONT } else { TEXT_FONT };
        let font =
            TextFont { font: assets.load(file).into(), font_size: FontSize::Px(size), ..default() };
        (says, Text::default(), font, TextColor(color), TextLayout::justify(Justify::Center))
    };
    // A finger anywhere below the button that leaves lifts the glass, or goes on.
    commands.spawn((
        Shown::Anywhere,
        Name::new("Lift the glass"),
        Press::Bar(BarAsk::Lift),
        Node {
            position_type: PositionType::Absolute,
            top: px(2.0 * SIDE + THUMB),
            bottom: px(0),
            width: percent(100),
            ..default()
        },
        Visibility::Hidden,
    ));
    commands.spawn((
        Shown::AtTheCounter,
        Name::new("Leave the bar"),
        Press::Bar(BarAsk::Leave),
        Node {
            position_type: PositionType::Absolute,
            top: px(SIDE),
            left: px(SIDE),
            ..button_node(px(110))
        },
        BackgroundColor(CHARCOAL.with_alpha(PLATE)),
        Visibility::Hidden,
        children![words(Says::Leave, SMALL, CREAM)],
    ));
    let foot = Node {
        position_type: PositionType::Absolute,
        bottom: px(SIDE),
        width: percent(100),
        padding: UiRect::axes(px(SIDE), px(0)),
        flex_direction: FlexDirection::Column,
        align_items: AlignItems::Center,
        row_gap: px(APART),
        ..default()
    };
    commands.spawn((Name::new("At the bar"), foot, GlobalZIndex(2))).with_children(|foot| {
        foot.spawn(words(Says::News, BODY, RIPE_PLANTAIN));
        foot.spawn(line());
        foot.spawn((
            Shown::WithTheDrinks,
            Node { column_gap: px(APART), max_width: percent(100), ..default() },
            Visibility::Hidden,
        ))
        .with_children(|row| {
            for (number, drink) in (1..).zip(Drink::ALL) {
                row.spawn(card(drink, number, &words, &assets));
            }
        });
        foot.spawn(words(Says::Hint, BODY, CREAM));
        foot.spawn((plate(), children![words(Says::State, SMALL, CREAM)]));
    });
    let icon = Node { width: px(ICON), height: px(ICON), ..default() };
    commands.spawn((
        button(Press::Bar(BarAsk::Enter), "Go into the bar", 0.0, 2.0 * (BUTTON + GAP)),
        children![
            (icon, ImageNode::new(assets.load("icons/map-bar.png"))),
            KeyLetter::on_a_button(Action::ChangeSeat, &assets),
        ],
    ));
}

fn plate() -> impl Bundle {
    let node = Node {
        padding: UiRect::axes(px(14), px(4)),
        min_height: px(28),
        border_radius: BorderRadius::all(px(8)),
        ..default()
    };
    (Shown::AtTheCounter, node, BackgroundColor(CHARCOAL.with_alpha(PLATE)), Visibility::Hidden)
}

fn card<Words: Bundle>(
    drink: Drink,
    number: u8,
    words: &impl Fn(Says, f32, Color) -> Words,
    assets: &AssetServer,
) -> impl Bundle {
    let node = Node {
        width: px(CARD),
        min_height: px(96),
        flex_shrink: 1.0,
        flex_direction: FlexDirection::Column,
        align_items: AlignItems::Center,
        padding: UiRect::all(px(8)),
        border: UiRect::all(px(1)),
        border_radius: BorderRadius::all(px(12)),
        ..default()
    };
    let corner =
        Node { position_type: PositionType::Absolute, left: px(8), top: px(2), ..default() };
    let font = TextFont {
        font: assets.load(TEXT_FONT).into(),
        font_size: FontSize::Px(SMALL * 0.8),
        ..default()
    };
    (
        Press::Bar(BarAsk::Order(drink)),
        node,
        BackgroundColor(CHARCOAL.with_alpha(PLATE)),
        BorderColor::all(CREAM.with_alpha(0.4)),
        children![
            words(Says::Name(drink), BODY, RIPE_PLANTAIN),
            words(Says::Kind(drink), SMALL, CREAM),
            words(Says::Price(drink), SMALL, CREAM),
            (corner, Text::new(number.to_string()), font, TextColor(CREAM.with_alpha(0.7))),
        ],
    )
}

/// The line with the mouth in its middle, and the mark of the glass.
fn line() -> impl Bundle {
    let bar = |wide: Val| Node {
        position_type: PositionType::Absolute,
        width: wide,
        height: percent(100),
        border_radius: BorderRadius::all(px(6)),
        ..default()
    };
    let node = Node {
        width: px(LINE),
        max_width: percent(90),
        height: px(LINE_HIGH),
        border_radius: BorderRadius::all(px(6)),
        ..default()
    };
    (
        Shown::WithAGlass,
        node,
        BackgroundColor(CHARCOAL.with_alpha(PLATE)),
        Visibility::Hidden,
        children![
            (Mouth, bar(percent(0)), BackgroundColor(RIPE_PLANTAIN)),
            (Mark, bar(px(MARK)), BackgroundColor(CREAM), Outline::new(px(2), px(0), CHARCOAL)),
        ],
    )
}

fn seen(yes: bool) -> Visibility {
    if yes { Visibility::Inherited } else { Visibility::Hidden }
}

/// Shows what belongs to this moment. A drink that he cannot buy is faint.
pub(super) fn show(
    (tells, drunk, prices): (Res<Tells>, Res<HowDrunk>, Res<Prices>),
    mut parts: Query<(&Shown, &mut Visibility)>,
    mut cards: Query<(&Press, &mut BorderColor)>,
) {
    let is_inside = matches!(*tells, Tells::Drinks(_) | Tells::Glass(..));
    for (shown, mut look) in &mut parts {
        look.set_if_neq(seen(match shown {
            Shown::AtTheCounter => is_inside,
            Shown::WithTheDrinks => matches!(*tells, Tells::Drinks(_)),
            Shown::WithAGlass => matches!(*tells, Tells::Glass(..)),
            Shown::Anywhere => matches!(*tells, Tells::Glass(..) | Tells::Walks),
        }));
    }
    let Tells::Drinks(money) = *tells else { return };
    for (press, mut border) in &mut cards {
        let Press::Bar(BarAsk::Order(drink)) = press else { continue };
        let can = drunk.0.is_served(*drink) && money >= drink.price(&prices.0.bar);
        border.set_if_neq(BorderColor::all(CREAM.with_alpha(if can { 0.8 } else { 0.1 })));
    }
}

/// Moves the mark of the glass along the line.
pub(super) fn sway(
    visit: Option<Single<&AtTheBar>>,
    mut mouth: Single<&mut Node, (With<Mouth>, Without<Mark>)>,
    mut mark: Single<&mut Node, With<Mark>>,
) {
    let Some(glass) = visit.and_then(|visit| visit.glass) else { return };
    let wide = glass.mouth() * 100.0;
    (mouth.left, mouth.width) = (percent(50.0 - wide / 2.0), percent(wide));
    mark.left = percent(50.0 + glass.aside() * 49.0);
}

/// Shows the button in front of a bar.
pub(super) fn offer(
    page: Option<Res<Page>>,
    bars: Bars,
    walker: Option<Single<&Transform, Free>>,
    bike: Single<&Transform, (With<Bike>, Without<OnFoot>)>,
    mut buttons: Query<(&Press, &mut Visibility, &Children)>,
    mut letters: Query<&mut Node, With<KeyLetter>>,
) {
    let walker = walker.filter(|_| riding(page));
    let offers = walker.as_ref().is_some_and(|walker| bars.beside(walker).is_some());
    // Beside the bike, the key gets him back on.
    let has_key = walker.is_some_and(|walker| !on_foot::is_beside(&bike, &walker));
    for (press, mut look, parts) in &mut buttons {
        if *press != Press::Bar(BarAsk::Enter) {
            continue;
        }
        look.set_if_neq(seen(offers));
        for part in parts {
            if let Ok(mut letter) = letters.get_mut(*part) {
                let display = if has_key { Display::Flex } else { Display::None };
                if letter.display != display {
                    letter.display = display;
                }
            }
        }
    }
}
