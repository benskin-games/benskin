//! The money on the screen: cash beside a coin, in the yellow of what a thief could take, and
//! mobile money beside a phone. It shows for two seconds when the money changes, and while the bike
//! has stopped.

use avian3d::prelude::LinearVelocity;
use benskin_sim::wallet::Wallet;
use bevy::{prelude::*, window::PrimaryWindow};

use crate::{
    bike::Bike,
    purse::Purse,
    settings_page::{Page, SMALL, TITLE_FONT, riding},
    view::{CHARCOAL, CREAM, RIPE_PLANTAIN},
};

/// How long the money shows after it changed, in seconds.
const SHOWN_SECONDS: f32 = 2.0;
/// A bike slower than this has stopped, in metres per second.
const STOPPED: f32 = 0.1;

// Sizes are in logical pixels.
const CHANGE: f32 = 24.0;
const TOP: f32 = 16.0;
/// Under the small map, on a screen that has no room beside it.
const UNDER_THE_MAP: f32 = 124.0;
const NARROW: f32 = 500.0;
/// Dark enough to read the amounts in the sun, over any street.
const PLATE: f32 = 0.9;

/// Both plates.
#[derive(Component)]
struct Money;
/// The plate of the last change.
#[derive(Component)]
struct Change;

/// An amount of money.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
enum Amount {
    Cash,
    Mobile,
    LastChange,
}

/// Shows the money of the player.
pub struct MoneyPlatePlugin;

impl Plugin for MoneyPlatePlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, build).add_systems(Update, (fit, show, write));
    }
}

fn build(mut commands: Commands, assets: Res<AssetServer>) {
    let text = |amount, size, color| {
        let font = TextFont {
            font: assets.load(TITLE_FONT).into(),
            font_size: FontSize::Px(size),
            ..default()
        };
        (amount, Text::default(), font, TextColor(color), TextLayout::no_wrap())
    };
    let plate = || {
        let node = Node {
            align_items: AlignItems::Center,
            column_gap: px(6),
            padding: UiRect::axes(px(12), px(2)),
            border_radius: BorderRadius::all(px(8)),
            ..default()
        };
        (node, BackgroundColor(CHARCOAL.with_alpha(PLATE)))
    };
    let coin = Node { width: px(20), height: px(20), ..default() };
    let phone = Node {
        width: px(12),
        height: px(20),
        margin: UiRect::left(px(12)),
        border: UiRect { top: px(3), bottom: px(5), left: px(2), right: px(2) },
        border_radius: BorderRadius::all(px(2)),
        ..default()
    };
    commands.spawn((
        Money,
        Name::new("Money"),
        Node {
            position_type: PositionType::Absolute,
            width: percent(100),
            flex_direction: FlexDirection::Column,
            align_items: AlignItems::Center,
            row_gap: px(6),
            ..default()
        },
        Visibility::Hidden,
        children![
            (
                plate(),
                children![
                    (coin, ImageNode::new(assets.load("icons/money.png"))),
                    text(Amount::Cash, SMALL, RIPE_PLANTAIN),
                    (phone, BorderColor::all(CREAM)),
                    text(Amount::Mobile, SMALL, CREAM),
                ],
            ),
            (Change, plate(), children![text(Amount::LastChange, CHANGE, RIPE_PLANTAIN)]),
        ],
    ));
}

/// A whole number, with a space between thousands. A debt has a minus sign.
pub(crate) fn number(value: i64) -> String {
    let digits = value.unsigned_abs().to_string();
    let mut text = String::from(if value < 0 { "\u{2212}" } else { "" });
    for (at, digit) in digits.chars().enumerate() {
        if at > 0 && (digits.len() - at).is_multiple_of(3) {
            // This space does not break.
            text.push('\u{a0}');
        }
        text.push(digit);
    }
    text
}

impl Amount {
    fn text(self, purse: &Purse) -> String {
        match self {
            Self::Cash => number(purse.wallet().cash),
            Self::Mobile => number(purse.wallet().mobile),
            Self::LastChange => {
                let change = purse.last_change();
                let plus = if change > 0 { "+" } else { "" };
                format!("{plus}{}\u{a0}FCFA", number(change))
            }
        }
    }
}

fn fit(
    window: Single<&Window, (With<PrimaryWindow>, Changed<Window>)>,
    mut money: Single<&mut Node, With<Money>>,
) {
    money.top = px(if window.width() < NARROW { UNDER_THE_MAP } else { TOP });
}

/// Which change shows, and how long it has.
#[derive(Default)]
struct Shown {
    changes: u32,
    since: f32,
}

fn show(
    time: Res<Time>,
    purse: Res<Purse>,
    page: Option<Res<Page>>,
    bike: Single<&LinearVelocity, With<Bike>>,
    mut shown: Local<Shown>,
    mut money: Single<&mut Visibility, With<Money>>,
    mut change: Single<&mut Visibility, (With<Change>, Without<Money>)>,
) {
    if shown.changes != purse.changes() {
        *shown = Shown { changes: purse.changes(), since: 0.0 };
    } else {
        shown.since += time.delta_secs();
    }
    let changed = shown.since <= SHOWN_SECONDS;
    let stopped = bike.length() < STOPPED;
    let seen = |yes| if yes { Visibility::Inherited } else { Visibility::Hidden };
    // A new player has no money to look at yet. The money of the last start is not a change.
    let has_money = purse.changes() > 0 || purse.wallet() != Wallet::default();
    money.set_if_neq(seen(riding(page) && has_money && (changed || stopped)));
    change.set_if_neq(seen(changed && purse.changes() > 0));
}

fn write(purse: Res<Purse>, mut texts: Query<(&Amount, &mut Text)>) {
    if !purse.is_changed() {
        return;
    }
    for (amount, mut text) in &mut texts {
        text.0 = amount.text(&purse);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn thousands_stand_apart_and_a_debt_has_a_minus() {
        assert_eq!(number(0), "0");
        assert_eq!(number(400), "400");
        assert_eq!(number(-12_050), "\u{2212}12\u{a0}050");
        assert_eq!(number(1_234_567), "1\u{a0}234\u{a0}567");
    }

    #[test]
    fn a_gain_has_a_plus_and_a_loss_a_minus() {
        let mut purse = Purse::default();
        purse.update(|wallet| wallet.cash += 400);
        assert_eq!(Amount::LastChange.text(&purse), "+400\u{a0}FCFA");
        purse.update(|wallet| wallet.pay(1_050));
        assert_eq!(Amount::LastChange.text(&purse), "\u{2212}1\u{a0}050\u{a0}FCFA");
        assert_eq!(Amount::Cash.text(&purse), "0");
        assert_eq!(Amount::Mobile.text(&purse), "\u{2212}650");
    }
}
