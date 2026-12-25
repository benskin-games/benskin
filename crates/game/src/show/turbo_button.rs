//! The button of the turbo, with what is left of it. It lies near the thumb that accelerates.

use bevy::prelude::*;

use crate::{
    bindings::Action,
    dashboard::{Dashboard, MapPlace},
    hud::{Learned, thumbs_need_the_corners},
    look::Device,
    on_foot::OnFoot,
    settings_page::{KeyLetter, Page, Press, TEXT_FONT, riding},
    touch::Halves,
    turbo::Turbo,
    ui::{PLATE, SMALL},
    view::{CHARCOAL, CREAM, RIPE_PLANTAIN},
};

// Sizes are in logical pixels.
const BUTTON: f32 = 60.0;
/// Away from a notch, a rounded corner, and the bar of the system.
const FROM_THE_SIDE: f32 = 72.0;
const FROM_THE_BOTTOM: f32 = 28.0;
const BAR: Vec2 = Vec2::new(44.0, 8.0);

/// The button.
#[derive(Component)]
struct TurboButton;
/// The part of the bar that is full.
#[derive(Component)]
struct Charge;

/// Shows the button. It needs `SettingsPagePlugin`, which reads the presses.
pub struct TurboButtonPlugin;

impl Plugin for TurboButtonPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, build)
            .add_systems(Update, (show, place, fill.run_if(resource_changed::<Turbo>)));
    }
}

fn build(mut commands: Commands, assets: Res<AssetServer>) {
    let font = TextFont {
        font: assets.load(TEXT_FONT).into(),
        font_size: FontSize::Px(SMALL),
        ..default()
    };
    let bar = Node { width: px(BAR.x), height: px(BAR.y), ..default() };
    let charge = Node { width: percent(100), height: percent(100), ..default() };
    commands.spawn((
        TurboButton,
        Press::Turbo,
        Name::new("Turbo button"),
        Node {
            position_type: PositionType::Absolute,
            bottom: px(FROM_THE_BOTTOM),
            width: px(BUTTON),
            height: px(BUTTON),
            flex_direction: FlexDirection::Column,
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            border: UiRect::all(px(2)),
            border_radius: BorderRadius::all(px(12)),
            ..default()
        },
        BackgroundColor(CHARCOAL.with_alpha(PLATE)),
        BorderColor::all(Color::NONE),
        Visibility::Hidden,
        children![
            (Text::new("Turbo"), font, TextColor(CREAM), TextLayout::no_wrap()),
            (
                bar,
                BackgroundColor(CREAM.with_alpha(0.25)),
                children![(Charge, charge, BackgroundColor(RIPE_PLANTAIN))]
            ),
            KeyLetter::on_a_button(Action::Turbo, &assets),
        ],
    ));
}

/// Only a driver who rides has a turbo.
fn show(
    page: Option<Res<Page>>,
    walkers: Query<(), With<OnFoot>>,
    mut button: Single<&mut Visibility, With<TurboButton>>,
) {
    let shows = riding(page) && walkers.is_empty();
    button.set_if_neq(if shows { Visibility::Inherited } else { Visibility::Hidden });
}

/// Whether the button is on the left: beside the thumb that accelerates, or away from the small map.
fn is_on_the_left(thumbs: bool, halves: Halves, dashboard: &Dashboard) -> bool {
    if thumbs {
        halves.swapped
    } else {
        dashboard.map && dashboard.map_place == MapPlace::BottomRight
    }
}

fn place(
    (device, learned): (Res<Device>, Res<Learned>),
    (halves, dashboard): (Res<Halves>, Res<Dashboard>),
    mut button: Single<&mut Node, With<TurboButton>>,
) {
    let thumbs = thumbs_need_the_corners(*device, *learned);
    let beside = px(FROM_THE_SIDE);
    let (left, right) = if is_on_the_left(thumbs, *halves, &dashboard) {
        (beside, auto())
    } else {
        (auto(), beside)
    };
    if (button.left, button.right) != (left, right) {
        (button.left, button.right) = (left, right);
    }
}

/// The bar is yellow when the turbo can start, and the button has a yellow edge while it pushes.
fn fill(
    turbo: Res<Turbo>,
    mut button: Single<&mut BorderColor, With<TurboButton>>,
    charge: Single<(&mut Node, &mut BackgroundColor), With<Charge>>,
) {
    let edge = if turbo.0.is_on() { RIPE_PLANTAIN } else { Color::NONE };
    button.set_if_neq(BorderColor::all(edge));
    let (mut node, mut color) = charge.into_inner();
    node.width = percent(100.0 * turbo.0.charge());
    let ready = if turbo.0.is_ready() { RIPE_PLANTAIN } else { CREAM.with_alpha(0.6) };
    color.set_if_neq(BackgroundColor(ready));
}

#[cfg(test)]
mod tests {
    use super::*;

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
