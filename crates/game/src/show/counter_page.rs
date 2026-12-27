//! What the player sees at the counter of the repair shop: the repair of the broken parts, one card
//! for each thing that it sells, and two ways to pay. It stops the ride. `counter.rs` takes the
//! money.

mod layout;
mod till;
mod words;

use benskin_sim::shop::Item;
use bevy::{prelude::*, window::PrimaryWindow};

pub use self::till::Chosen;
pub(crate) use self::till::Till;
use self::{
    layout::{Card, Cards, Screen, Shelf, Tick, build},
    till::Account,
    words::Says,
};
use crate::{
    settings::Spoken,
    settings_page::{Page, Press, side},
    view::{CREAM, RIPE_PLANTAIN},
};

// Sizes are in logical pixels.
/// From one card to the next, and from one line to the next.
const APART: f32 = 8.0;
/// How many cards stand side by side, and how many on a screen as narrow as a phone held upright.
const COLUMNS: usize = 4;
const NARROW_COLUMNS: usize = 2;
const NARROW: f32 = 500.0;
/// A screen lower than this has room for one row only, or a thumb misses the cards.
const ONE_ROW: f32 = 350.0;
/// With less height of the screen for each row of cards, there is no room for pictures.
const LOW: f32 = 220.0;
/// How much of its colour something keeps when the player cannot choose or pay it.
const FADED: f32 = 0.35;

/// Shows the counter of the repair shop.
pub struct CounterPagePlugin;

impl Plugin for CounterPagePlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            Update,
            (open_and_close, (fit, mark, write).run_if(any_with_component::<Screen>)).chain(),
        );
    }
}

fn open_and_close(
    commands: Commands,
    assets: Res<AssetServer>,
    page: Res<Page>,
    screens: Query<Entity, With<Screen>>,
) {
    match (page.shows_counter(), screens.single()) {
        (true, Err(_)) => build(commands, &assets),
        (false, Ok(screen)) => close(commands, screen),
        _ => {}
    }
}

fn close(mut commands: Commands, screen: Entity) {
    commands.entity(screen).despawn();
}

type IsShelf = (With<Shelf>, Without<Cards>, Without<Screen>);

/// Fills the screen, away from a notch, with fewer cards side by side on a narrow one.
fn fit(
    window: Single<Ref<Window>, With<PrimaryWindow>>,
    screen: Single<(&mut Node, Ref<Screen>)>,
    mut cards: Single<&mut Node, (With<Cards>, Without<Screen>)>,
    mut shelves: Query<&mut Node, IsShelf>,
) {
    let (mut node, new) = screen.into_inner();
    if window.is_changed() || new.is_added() {
        node.width = px(window.width());
        node.height = px(window.height());
        node.padding = UiRect::axes(px(side(window.width())), px(APART));
        let all = Item::ALL.len();
        let columns = match window.size() {
            size if size.x < NARROW => NARROW_COLUMNS,
            size if size.y < ONE_ROW => all,
            _ => COLUMNS,
        };
        let (from, to) = (MinTrackSizingFunction::Px(0.0), MaxTrackSizingFunction::Fraction(1.0));
        cards.grid_template_columns = RepeatedGridTrack::minmax(columns as u16, from, to);
        let row = window.height() / all.div_ceil(columns) as f32;
        for mut shelf in &mut shelves {
            shelf.display = if row < LOW { Display::None } else { Display::Flex };
        }
    }
}

/// Marks what the player chose, what the bike has and what the money can pay.
fn mark(
    chosen: Res<Chosen>,
    account: Account,
    mut cards: Query<(&Card, &mut BorderColor, &mut Node)>,
    mut buttons: Query<(&Press, &mut BorderColor, &mut BackgroundColor), Without<Card>>,
    mut ticks: Query<(&Tick, &mut Visibility)>,
    mut words: Query<(&Says, &mut TextColor)>,
) {
    for (card, mut border, mut node) in &mut cards {
        let color = if card.0 == chosen.goods { RIPE_PLANTAIN } else { CREAM.with_alpha(0.15) };
        border.set_if_neq(BorderColor::all(color));
        let is_gone = !card.0.is_a_card() && account.is_done(card.0);
        let display = if is_gone { Display::None } else { Display::Flex };
        if node.display != display {
            node.display = display;
        }
    }
    for (press, mut border, mut color) in &mut buttons {
        if let Press::Pay(pays) = *press {
            let can = account.price_now(chosen.goods, pays).is_some();
            let edge = if chosen.pays == pays { CREAM } else { Color::NONE };
            border.set_if_neq(BorderColor::all(edge));
            let shown = RIPE_PLANTAIN.with_alpha(if can { 1.0 } else { FADED });
            color.set_if_neq(BackgroundColor(shown));
        }
    }
    for (says, mut color) in &mut words {
        if let Says::Price(goods) = *says {
            let shown = if goods == chosen.goods { RIPE_PLANTAIN } else { CREAM.with_alpha(0.7) };
            color.set_if_neq(TextColor(shown));
        }
    }
    for (tick, mut visibility) in &mut ticks {
        let has = account.is_done(tick.0);
        visibility.set_if_neq(if has { Visibility::Inherited } else { Visibility::Hidden });
    }
}

fn write(
    spoken: Res<Spoken>,
    chosen: Res<Chosen>,
    account: Account,
    mut texts: Query<(&Says, &mut Text)>,
) {
    for (says, mut text) in &mut texts {
        let words = says.words(spoken.0, *chosen, &account);
        if text.0 != words {
            text.0 = words;
        }
    }
}
