//! The money on the screen: cash beside a coin, in the yellow of what a thief could take, and
//! mobile money beside a phone. It shows for two seconds when the money changes, and while the bike
//! has stopped.

use avian3d::prelude::LinearVelocity;
use benskin_sim::wallet::Wallet;
use bevy::{prelude::*, window::PrimaryWindow};

use crate::{
    bike::Bike,
    bike_plate::BikePlateArea,
    dashboard::{Dashboard, MoneyPlace, MoneyShows, Size},
    mini_map::SmallMapArea,
    purse::Purse,
    settings_page::{Page, TITLE_FONT, riding, side},
    ui::{BODY, PLATE, SMALL},
    view::{CHARCOAL, CREAM, RIPE_PLANTAIN},
};

/// How long the money shows after it changed, in seconds.
const SHOWN_SECONDS: f32 = 2.0;
/// A bike slower than this has stopped, in metres per second.
const STOPPED: f32 = 0.1;

// Sizes are in logical pixels.
const TOP: f32 = 16.0;
/// Between the small map and the plate.
const APART: f32 = 8.0;
/// Half the width that large amounts take.
const HALF_WIDTH: f32 = 115.0;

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
        app.init_resource::<Dashboard>().add_systems(Update, (build, fit, show, write).chain());
    }
}

/// Builds the plates at the start, and again in another size.
fn build(
    mut commands: Commands,
    assets: Res<AssetServer>,
    dashboard: Res<Dashboard>,
    old: Query<Entity, With<Money>>,
    mut built: Local<Option<Size>>,
) {
    let size = dashboard.money_size;
    if built.replace(size) == Some(size) {
        return;
    }
    old.iter().for_each(|old| commands.entity(old).despawn());
    let share = size.share();
    let px = |pixels: f32| px(pixels * share);
    let text = |amount, size, color| {
        let font = TextFont {
            font: assets.load(TITLE_FONT).into(),
            font_size: FontSize::Px(size * share),
            ..default()
        };
        (amount, Text::default(), font, TextColor(color), TextLayout::no_wrap())
    };
    let plate = || {
        let node = Node {
            align_items: AlignItems::Center,
            column_gap: px(6.0),
            padding: UiRect::axes(px(12.0), px(2.0)),
            border_radius: BorderRadius::all(px(8.0)),
            ..default()
        };
        (node, BackgroundColor(CHARCOAL.with_alpha(PLATE)))
    };
    let coin = Node { width: px(20.0), height: px(20.0), ..default() };
    let phone = Node {
        width: px(12.0),
        height: px(20.0),
        margin: UiRect::left(px(12.0)),
        border: UiRect { top: px(3.0), bottom: px(5.0), left: px(2.0), right: px(2.0) },
        border_radius: BorderRadius::all(px(2.0)),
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
            row_gap: px(6.0),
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
            (Change, plate(), children![text(Amount::LastChange, BODY, RIPE_PLANTAIN)]),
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

/// What holds both the small map and the drawing of the bike. Either may be hidden.
fn around(map: Rect, bike: Rect) -> Rect {
    match (map.is_empty(), bike.is_empty()) {
        (true, _) => bike,
        (_, true) => map,
        _ => map.union(bike),
    }
}

/// Puts the money at its place, past the small map and the bike when it would cover them.
fn fit(
    window: Single<Ref<Window>, With<PrimaryWindow>>,
    (map, bike): (Option<Res<SmallMapArea>>, Option<Res<BikePlateArea>>),
    (page, dashboard): (Option<Res<Page>>, Res<Dashboard>),
    mut money: Single<&mut Node, With<Money>>,
) {
    let moved = map.as_ref().is_some_and(|map| map.is_changed())
        || bike.as_ref().is_some_and(|bike| bike.is_changed());
    let turned = page.as_ref().is_some_and(|page| page.is_changed());
    let changed = window.is_changed() || dashboard.is_changed() || moved || turned;
    if !changed && !money.is_added() {
        return;
    }
    let place = dashboard.money_place;
    // While the player changes the dashboard, the money lies beside the page.
    let covered = page.filter(|page| page.previews()).map_or(0.0, |page| page.covers());
    let left = covered * window.width();
    let screen = window.size() - Vec2::X * left;
    let map = around(
        map.map_or(Rect::default(), |map| map.0),
        bike.map_or(Rect::default(), |bike| bike.0),
    );
    let map = Rect::from_corners(map.min - Vec2::X * left, map.max - Vec2::X * left);
    let from_the_edge = px(from_the_edge(place, dashboard.money_size, screen, map));
    let side = if place == MoneyPlace::TopLeft { side(screen.x) } else { 0.0 };
    (money.top, money.bottom) =
        if place == MoneyPlace::Bottom { (auto(), from_the_edge) } else { (from_the_edge, auto()) };
    money.padding.left = px(left + side);
    money.align_items =
        if place == MoneyPlace::TopLeft { AlignItems::Start } else { AlignItems::Center };
}

/// How far the money is from the edge of the screen above it, or under it at the bottom.
fn from_the_edge(place: MoneyPlace, size: Size, screen: Vec2, map: Rect) -> f32 {
    let half_width = HALF_WIDTH * size.share();
    let middle = match place {
        MoneyPlace::TopLeft => side(screen.x) + half_width,
        MoneyPlace::Top | MoneyPlace::Bottom => screen.x / 2.0,
    };
    let bottom = place == MoneyPlace::Bottom;
    let same_edge = (map.center().y > screen.y / 2.0) == bottom;
    let beside =
        map.max.x + APART <= middle - half_width || map.min.x - APART >= middle + half_width;
    if map.is_empty() || !same_edge || beside {
        TOP
    } else if bottom {
        screen.y - map.min.y + APART
    } else {
        map.max.y + APART
    }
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
    (page, dashboard): (Option<Res<Page>>, Res<Dashboard>),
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
    let previews = page.as_ref().is_some_and(|page| page.previews());
    // A new player has no money to look at yet. The money of the last start is not a change.
    let has_money = purse.changes() > 0 || purse.wallet() != Wallet::default();
    let shows = match dashboard.money {
        MoneyShows::Always => true,
        // The player sees where it goes.
        MoneyShows::Changes if previews => true,
        MoneyShows::Changes => has_money && (changed || stopped),
        MoneyShows::Never => false,
    };
    money.set_if_neq(seen((previews || riding(page)) && shows));
    // `Shown` also starts at zero, before any change.
    change.set_if_neq(seen(changed && purse.changes() > 0));
}

fn write(purse: Res<Purse>, mut texts: Query<(&Amount, &mut Text)>) {
    for (amount, mut text) in &mut texts {
        if purse.is_changed() || text.is_added() {
            text.0 = amount.text(&purse);
        }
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

    #[test]
    fn the_money_stays_clear_of_the_small_map() {
        let map = |x: f32, y: f32, side: f32| Rect::new(x, y, x + side, y + side);
        let (sideways, upright) = (Vec2::new(844.0, 390.0), Vec2::new(360.0, 740.0));
        let edge = |place, screen, map| from_the_edge(place, Size::default(), screen, map);
        assert_eq!(edge(MoneyPlace::Top, sideways, map(60.0, 16.0, 100.0)), TOP);
        assert_eq!(edge(MoneyPlace::Top, sideways, map(60.0, 16.0, 260.0)), 284.0);
        assert_eq!(edge(MoneyPlace::Top, upright, map(12.0, 16.0, 100.0)), 124.0);
        assert_eq!(edge(MoneyPlace::Top, upright, map(16.0, 624.0, 100.0)), TOP);
        assert_eq!(edge(MoneyPlace::TopLeft, sideways, map(60.0, 16.0, 100.0)), 124.0);
        assert_eq!(edge(MoneyPlace::TopLeft, sideways, Rect::default()), TOP);
        assert_eq!(edge(MoneyPlace::Bottom, upright, map(16.0, 624.0, 100.0)), 124.0);
    }
}
