//! One bar with how fast the bike goes, what is left of the turbo, and the button that starts it. It
//! lies near the thumb that accelerates.

use avian3d::prelude::LinearVelocity;
use benskin_sim::riding::WIDE_OPEN;
use bevy::prelude::*;

use crate::{
    bike::Bike,
    bindings::Action,
    dashboard::{Dashboard, MapPlace},
    gear_view,
    hud::{Learned, thumbs_need_the_corners},
    look::Device,
    on_foot::OnFoot,
    settings_page::{KeyLetter, Page, Press, THUMB, TITLE_FONT, riding},
    touch::Halves,
    turbo::Turbo,
    ui::{BODY, PLATE, SMALL},
    view::{CHARCOAL, CREAM, RIPE_PLANTAIN},
};

// Sizes are in logical pixels.
/// Around the button, inside the bar.
const INSET: f32 = 3.0;
/// Away from a notch and a rounded corner.
const FROM_THE_SIDE: f32 = 72.0;
/// Under the hints for the thumbs, and above the bar of the system.
const FROM_THE_BOTTOM: f32 = 20.0;
/// Room for three digits, so that the bar never changes its size.
const DIGITS: f32 = 44.0;
/// How long the line of the speed is, and the one of the turbo after it.
const SPEED: f32 = 56.0;
const CHARGE: f32 = 30.0;
const LINE: f32 = 5.0;
/// How much of the colour an empty line keeps.
const EMPTY: f32 = 0.25;
/// How wide the whole bar is at most.
const WIDTH: f32 = 260.0;
/// From metres per second to kilometres per hour.
const KMH: f32 = 3.6;

/// The whole bar.
#[derive(Component)]
struct RideBar;
/// The number of kilometres per hour.
#[derive(Component)]
struct Number;
/// The part of a line that is full.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
enum Full {
    Speed,
    Turbo,
}
/// The button of the turbo.
#[derive(Component)]
struct TurboButton;

/// Shows the bar. It needs `SettingsPagePlugin`, which reads the presses.
pub struct TurboButtonPlugin;

impl Plugin for TurboButtonPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, build)
            .add_systems(Update, (show, place, measure, fill.run_if(resource_changed::<Turbo>)));
    }
}

fn build(mut commands: Commands, assets: Res<AssetServer>) {
    let words = |text: &str, size| {
        let font = TextFont {
            font: assets.load(TITLE_FONT).into(),
            font_size: FontSize::Px(size),
            ..default()
        };
        (Text::new(text), font, TextColor(CREAM), TextLayout::no_wrap())
    };
    let line = |full, length, color: Color| {
        let border_radius = BorderRadius::MAX;
        let node = Node { width: px(length), height: px(LINE), border_radius, ..default() };
        let inner = Node { width: percent(0), height: percent(100), border_radius, ..default() };
        (
            node,
            BackgroundColor(color.with_alpha(EMPTY)),
            children![(full, inner, BackgroundColor(color))],
        )
    };
    let number = Node { width: px(DIGITS), justify_content: JustifyContent::End, ..default() };
    let speed = Node { align_items: AlignItems::Baseline, column_gap: px(4), ..default() };
    let lines = Node { column_gap: px(4), ..default() };
    let round = Node {
        width: px(THUMB),
        height: px(THUMB),
        align_items: AlignItems::Center,
        justify_content: JustifyContent::Center,
        border_radius: BorderRadius::MAX,
        ..default()
    };
    let flame = Node { width: px(28), height: px(28), ..default() };
    commands.spawn((
        RideBar,
        Name::new("Speed and turbo"),
        Node {
            position_type: PositionType::Absolute,
            bottom: px(FROM_THE_BOTTOM),
            align_items: AlignItems::Center,
            column_gap: px(10),
            padding: UiRect { left: px(12), ..UiRect::all(px(INSET)) },
            border_radius: BorderRadius::MAX,
            ..default()
        },
        BackgroundColor(CHARCOAL.with_alpha(PLATE)),
        Visibility::Hidden,
        children![
            (
                speed,
                Name::new("Speed in words"),
                children![(number, children![(Number, words("0", BODY))]), words("km/h", SMALL),]
            ),
            gear_view::number(&assets),
            (
                lines,
                children![
                    line(Full::Speed, SPEED, CREAM),
                    line(Full::Turbo, CHARGE, RIPE_PLANTAIN),
                ]
            ),
            (
                TurboButton,
                Press::Turbo,
                Name::new("Turbo button"),
                round,
                BackgroundColor(RIPE_PLANTAIN),
                children![
                    (flame, ImageNode::new(assets.load("icons/flame.png"))),
                    KeyLetter::on_a_button(Action::Turbo, &assets),
                ],
            ),
        ],
    ));
}

/// Only a driver who rides has a speed and a turbo.
fn show(
    page: Option<Res<Page>>,
    walkers: Query<(), With<OnFoot>>,
    mut bar: Single<&mut Visibility, With<RideBar>>,
) {
    let shows = riding(page) && walkers.is_empty();
    bar.set_if_neq(if shows { Visibility::Inherited } else { Visibility::Hidden });
}

/// Whether the bar is on the left: beside the thumb that accelerates, or away from the small map.
pub(crate) fn is_on_the_left(thumbs: bool, halves: Halves, dashboard: &Dashboard) -> bool {
    if thumbs {
        halves.swapped
    } else {
        dashboard.map && dashboard.map_place == MapPlace::BottomRight
    }
}

/// The part of the screen that the bar takes, for whatever must stay clear of it.
pub(crate) fn bar_area(screen: Vec2, on_the_left: bool) -> Rect {
    let size = Vec2::new(WIDTH, THUMB + 2.0 * INSET);
    let left = if on_the_left { FROM_THE_SIDE } else { screen.x - FROM_THE_SIDE - size.x };
    let corner = Vec2::new(left, screen.y - FROM_THE_BOTTOM - size.y);
    Rect::from_corners(corner, corner + size)
}

fn place(
    (device, learned): (Res<Device>, Res<Learned>),
    (halves, dashboard): (Res<Halves>, Res<Dashboard>),
    mut bar: Single<&mut Node, With<RideBar>>,
) {
    let thumbs = thumbs_need_the_corners(*device, *learned);
    let beside = px(FROM_THE_SIDE);
    let (left, right) = if is_on_the_left(thumbs, *halves, &dashboard) {
        (beside, auto())
    } else {
        (auto(), beside)
    };
    if (bar.left, bar.right) != (left, right) {
        (bar.left, bar.right) = (left, right);
    }
}

/// Whole kilometres per hour. The bar only changes with them, so a steady ride costs nothing.
fn kmh(speed: f32) -> u16 {
    (speed * KMH).round() as u16
}

fn measure(
    bike: Single<&LinearVelocity, With<Bike>>,
    mut number: Single<&mut Text, With<Number>>,
    mut lines: Query<(&Full, &mut Node)>,
    mut shown: Local<Option<u16>>,
) {
    let now = kmh(bike.length());
    if shown.replace(now) == Some(now) {
        return;
    }
    number.0 = now.to_string();
    let share = (f32::from(now) / KMH / WIDE_OPEN).min(1.0);
    for (_, mut node) in lines.iter_mut().filter(|(full, _)| **full == Full::Speed) {
        node.width = percent(100.0 * share);
    }
}

/// The button is bright when the turbo can start, or pushes.
fn fill(
    turbo: Res<Turbo>,
    mut button: Single<&mut BackgroundColor, With<TurboButton>>,
    mut lines: Query<(&Full, &mut Node)>,
) {
    let bright = turbo.0.is_ready() || turbo.0.is_on();
    let color = if bright { RIPE_PLANTAIN } else { RIPE_PLANTAIN.with_alpha(0.4) };
    button.set_if_neq(BackgroundColor(color));
    for (_, mut node) in lines.iter_mut().filter(|(full, _)| **full == Full::Turbo) {
        node.width = percent(100.0 * turbo.0.charge());
    }
}

#[cfg(test)]
mod tests {
    use benskin_sim::turbo;

    use super::*;

    #[test]
    fn the_fastest_ride_has_three_digits() {
        assert_eq!((kmh(0.0), kmh(10.0)), (0, 36));
        assert!(kmh(turbo::TOP_SPEED) < 1_000);
    }

    #[test]
    fn it_follows_the_thumb_that_accelerates_and_leaves_room_for_the_map() {
        let usual = Halves::default();
        let swapped = Halves { swapped: true };
        let map = Dashboard { map_place: MapPlace::BottomRight, ..default() };
        assert!(!is_on_the_left(true, usual, &map) && is_on_the_left(true, swapped, &map));
        assert!(is_on_the_left(false, usual, &map));
        assert!(!is_on_the_left(false, swapped, &Dashboard::default()));
        assert!(!is_on_the_left(false, usual, &Dashboard { map: false, ..map }));
    }
}
