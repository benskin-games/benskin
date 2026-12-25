//! What shows on the screen while the bike waits: the button that pays someone to look after it, and a
//! warning in the middle while a thief works on it, for a player who hears nothing or looks away.

use bevy::prelude::*;

use crate::{
    bike::Bike,
    bindings::Action,
    busy::Busy,
    mirror::Eye,
    money_plate::number,
    on_foot::OnFoot,
    on_foot_view::{BUTTON, GAP, button},
    purse::Purse,
    runaway::Prices,
    settings_page::{KeyLetter, Page, Press, TITLE_FONT, riding},
    theft::{StolenBike, Waits, offers_a_guard},
    ui::SMALL,
    view::{BIKE_RED, RIPE_PLANTAIN},
};

// Sizes are in logical pixels.
const ICON: f32 = 30.0;
const SIGN: f32 = 84.0;
const SMALL_SIGN: f32 = 36.0;
/// From the middle of the bike to the sign, in metres.
const ABOVE: f32 = 2.2;
/// Below the plate of the money.
const FROM_THE_TOP: f32 = 96.0;
/// How often the warning goes on and off in a second.
const BLINKS: f32 = 2.0;

/// The warning.
#[derive(Component)]
pub struct TheftSign;

/// The same sign, smaller, above the thief while the driver can catch him.
#[derive(Component)]
struct ThiefSign;

/// What the guard asks for, in FCFA.
#[derive(Component)]
struct GuardPrice;

/// Shows the button and the warning. It needs `SettingsPagePlugin`, which reads the presses.
pub struct TheftButtonsPlugin;

impl Plugin for TheftButtonsPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, build).add_systems(Update, (offer, warn, point_at_the_thief));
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
        children![
            (column, children![icon("icons/padlock.png", ICON), price]),
            KeyLetter::on_a_button(Action::Guard, &assets),
        ],
    ));
    let sign = |size: f32, place: Node| {
        let node = Node {
            position_type: PositionType::Absolute,
            width: px(size),
            height: px(size),
            margin: UiRect::left(px(-size / 2.0)),
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            border_radius: BorderRadius::all(px(size / 7.0)),
            ..place
        };
        let picture = icon("icons/padlock.png", 0.8 * size);
        (node, BackgroundColor(BIKE_RED), Visibility::Hidden, children![picture])
    };
    let middle = Node { top: px(FROM_THE_TOP), left: percent(50), ..default() };
    commands.spawn((TheftSign, Name::new("Theft warning"), sign(SIGN, middle)));
    commands.spawn((ThiefSign, Name::new("Thief"), sign(SMALL_SIGN, Node::default())));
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

/// The player finds the thief in the rain and among other bikes.
fn point_at_the_thief(
    page: Option<Res<Page>>,
    cameras: Query<(&Camera, &GlobalTransform), Eye>,
    stolen: Query<(&StolenBike, &GlobalTransform)>,
    mut signs: Query<(&mut Node, &mut Visibility), With<ThiefSign>>,
) {
    let chased = stolen.iter().find(|(stolen, _)| stolen.is_chased());
    let at = chased.filter(|_| riding(page)).and_then(|(_, place)| {
        let above = place.translation() + Vec3::Y * ABOVE;
        cameras
            .iter()
            .filter(|(camera, _)| camera.is_active)
            .find_map(|(camera, eye)| camera.world_to_viewport(eye, above).ok())
    });
    for (mut node, mut look) in &mut signs {
        look.set_if_neq(if at.is_some() { Visibility::Inherited } else { Visibility::Hidden });
        if let Some(at) = at {
            (node.left, node.top) = (px(at.x), px(at.y - SMALL_SIGN));
        }
    }
}
