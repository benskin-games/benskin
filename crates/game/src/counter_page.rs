//! What the player sees at the counter of the repair shop: the repair of the broken parts, one card
//! for each thing that it sells, and two ways to pay. It stops the ride. `counter.rs` takes the
//! money.

mod layout;
mod till;
mod words;

use bevy::{prelude::*, window::PrimaryWindow};

pub use self::till::Chosen;
pub(crate) use self::till::Till;
use self::{
    layout::{Card, Cards, Screen, Shelf, Tick, build},
    till::Account,
    words::Says,
};
use crate::{
    counter::Goods,
    settings::Spoken,
    settings_page::{Page, Press, side},
    view::{CREAM, RIPE_PLANTAIN},
};

// Sizes are in logical pixels.
/// From one card to the next, and from one line to the next.
const APART: f32 = 8.0;
/// A screen as narrow as a phone held upright has its cards below each other.
const NARROW: f32 = 500.0;
/// A lower screen has no room for pictures.
const LOW: f32 = 360.0;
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

/// Fills the screen, away from a notch, with the cards below each other on a narrow one.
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
        let is_narrow = window.width() < NARROW;
        cards.flex_direction = if is_narrow { FlexDirection::Column } else { FlexDirection::Row };
        for mut shelf in &mut shelves {
            shelf.display = if window.height() < LOW { Display::None } else { Display::Flex };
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
        // A whole bike needs no line for its repair.
        let is_gone = card.0 == Goods::Repair && account.is_done(card.0);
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
