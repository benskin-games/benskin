//! The gears of a player who shifts: what the keys and the gamepad ask, and the number beside the speed.

use avian3d::prelude::LinearVelocity;
use bevy::prelude::*;

use crate::{
    bike::Bike,
    bindings::{Action, Bindings},
    gearbox::Gearbox,
    on_foot::OnFoot,
    settings_page::{PageInput, TITLE_FONT, riding},
    ui::BODY,
    view::{CREAM, RIPE_PLANTAIN},
};

/// Room for one digit, in logical pixels, so that the bar never changes its size.
const DIGIT: f32 = 14.0;

/// The number of the gear.
#[derive(Component)]
struct Number;

/// The number, for the bar of the speed. It has no room there while the bike shifts by itself.
pub(crate) fn number(assets: &AssetServer) -> impl Bundle {
    let font = TextFont {
        font: assets.load(TITLE_FONT).into(),
        font_size: FontSize::Px(BODY),
        ..default()
    };
    let node = Node { width: px(DIGIT), display: Display::None, ..default() };
    (Number, Name::new("Gear"), node, Visibility::Hidden, Text::default(), font, TextColor(CREAM))
}

/// Shifts the gears and shows which one is in. `TurboButtonPlugin` spawns the number.
pub struct GearShiftPlugin;

impl Plugin for GearShiftPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Gearbox>()
            .init_resource::<Bindings>()
            .add_systems(PreUpdate, shift.after(PageInput).run_if(riding))
            .add_systems(Update, write);
    }
}

fn shift(
    (keys, gamepads): (Res<ButtonInput<KeyCode>>, Query<&Gamepad>),
    bindings: Res<Bindings>,
    walkers: Query<(), With<OnFoot>>,
    mut gearbox: ResMut<Gearbox>,
) {
    if gearbox.0.is_none() || !walkers.is_empty() {
        return;
    }
    for (action, up) in [(Action::GearUp, true), (Action::GearDown, false)] {
        if bindings.asks(action, &keys, gamepads) {
            gearbox.shift(up);
        }
    }
}

/// The number turns yellow when the engine calls for the next gear.
fn write(
    gearbox: Res<Gearbox>,
    bike: Single<&LinearVelocity, With<Bike>>,
    number: Single<(&mut Node, &mut Visibility, &mut Text, &mut TextColor), With<Number>>,
) {
    let (mut node, mut visibility, mut text, mut color) = number.into_inner();
    let (display, seen) = match gearbox.0 {
        Some(_) => (Display::Flex, Visibility::Inherited),
        None => (Display::None, Visibility::Hidden),
    };
    visibility.set_if_neq(seen);
    if node.display != display {
        node.display = display;
    }
    let Some(gear) = gearbox.0 else { return };
    let calls = gear.calls_for_the_next(bike.length());
    color.set_if_neq(TextColor(if calls { RIPE_PLANTAIN } else { CREAM }));
    let now = gear.number().to_string();
    if text.0 != now {
        text.0 = now;
    }
}
