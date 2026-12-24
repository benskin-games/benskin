//! What shows on the screen while the bike waits: the button that pays someone to look after it, and a
//! warning in the middle while a thief works on it, for a player who hears nothing or looks away.

use bevy::prelude::*;

use crate::{
    bike::Bike,
    busy::Busy,
    money_plate::number,
    on_foot::OnFoot,
    on_foot_view::{BUTTON, GAP, button},
    purse::Purse,
    runaway::Prices,
    settings_page::{Page, Press, TITLE_FONT, riding},
    theft::{Waits, offers_a_guard},
    ui::SMALL,
    view::{BIKE_RED, RIPE_PLANTAIN},
};

// Sizes are in logical pixels.
const ICON: f32 = 30.0;
const SIGN: f32 = 84.0;
/// Below the plate of the money.
const FROM_THE_TOP: f32 = 96.0;
/// How often the warning goes on and off in a second.
const BLINKS: f32 = 2.0;

/// The warning.
#[derive(Component)]
pub struct TheftSign;

/// What the guard asks for, in FCFA.
#[derive(Component)]
struct GuardPrice;

/// Shows the button and the warning. It needs `SettingsPagePlugin`, which reads the presses.
pub struct TheftButtonsPlugin;

impl Plugin for TheftButtonsPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, build).add_systems(Update, (offer, warn));
    }
}

fn build(mut commands: Commands, assets: Res<AssetServer>) {
    let icon = |file: &'static str, size: f32| {
        (Node { width: px(size), height: px(size), ..default() }, ImageNode::new(assets.load(file)))
    };
    let font = TextFont {
        font: assets.load(TITLE_FONT).into(),
        font_size: FontSize::Px(SMALL),
        ..default()
    };
    let price =
        (GuardPrice, Text::default(), font, TextColor(RIPE_PLANTAIN), TextLayout::no_wrap());
    let column = Node {
        flex_direction: FlexDirection::Column,
        align_items: AlignItems::Center,
        ..default()
    };
    commands.spawn((
        button(Press::Guard, "Pay a guard", 0.0, BUTTON + GAP),
        children![(column, children![icon("icons/padlock.png", ICON), price])],
    ));
    let middle = Node {
        position_type: PositionType::Absolute,
        top: px(FROM_THE_TOP),
        left: percent(50),
        width: px(SIGN),
        height: px(SIGN),
        margin: UiRect::left(px(-SIGN / 2.0)),
        align_items: AlignItems::Center,
        justify_content: JustifyContent::Center,
        border_radius: BorderRadius::all(px(12)),
        ..default()
    };
    commands.spawn((
        TheftSign,
        Name::new("Theft warning"),
        middle,
        BackgroundColor(BIKE_RED),
        Visibility::Hidden,
        children![icon("icons/padlock.png", 0.8 * SIGN)],
    ));
}

type Waiting = (&'static Transform, &'static Waits);
type FreeHands = (With<OnFoot>, Without<Busy>);

fn offer(
    page: Option<Res<Page>>,
    (purse, prices): (Res<Purse>, Res<Prices>),
    bike: Option<Single<Waiting, With<Bike>>>,
    walker: Option<Single<&Transform, FreeHands>>,
    mut buttons: Query<(&Press, &mut Visibility)>,
    mut texts: Query<&mut Text, With<GuardPrice>>,
) {
    let offers = bike
        .zip(walker)
        .is_some_and(|(bike, walker)| offers_a_guard(bike.1, bike.0, *walker, (&purse, &prices)));
    let seen = if offers && riding(page) { Visibility::Inherited } else { Visibility::Hidden };
    for (_, mut look) in buttons.iter_mut().filter(|(press, _)| **press == Press::Guard) {
        look.set_if_neq(seen);
    }
    let words = number(prices.0.theft.guard);
    for mut text in &mut texts {
        if text.0 != words {
            text.0.clone_from(&words);
        }
    }
}

fn warn(
    time: Res<Time>,
    page: Option<Res<Page>>,
    bikes: Query<&Waits>,
    mut signs: Query<&mut Visibility, With<TheftSign>>,
) {
    let is_on = (time.elapsed_secs() * BLINKS).fract() < 0.7;
    let warns = is_on && riding(page) && bikes.iter().any(Waits::is_worked_on);
    for mut look in &mut signs {
        look.set_if_neq(if warns { Visibility::Inherited } else { Visibility::Hidden });
    }
}
