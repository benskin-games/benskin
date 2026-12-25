//! The button with a moon, for a player who stands beside the bike.

use bevy::prelude::*;

use super::NightAsk;
use crate::{
    bindings::Action,
    on_foot::OnFoot,
    on_foot_view::{BUTTON, GAP, button},
    settings_page::{KeyLetter, Page, Press, riding},
    theft::night::Here,
    view::{CHARCOAL, RIPE_PLANTAIN},
};

// Sizes are in logical pixels.
const MOON: f32 = 30.0;
/// The dark side of the moon starts this far from its edge.
const CRESCENT: f32 = 10.0;

pub(super) fn build(mut commands: Commands, assets: Res<AssetServer>) {
    let disc = |left: f32, top: f32, color| {
        let node = Node {
            position_type: PositionType::Absolute,
            left: px(left),
            top: px(top),
            width: px(MOON),
            height: px(MOON),
            border_radius: BorderRadius::MAX,
            ..default()
        };
        (node, BackgroundColor(color))
    };
    let middle = (BUTTON - MOON) / 2.0;
    commands.spawn((
        button(Press::Night(NightAsk::Open), "End the day", BUTTON + GAP, BUTTON + GAP),
        children![
            disc(middle, middle, RIPE_PLANTAIN),
            disc(middle + CRESCENT, middle - CRESCENT / 2.0, CHARCOAL),
            KeyLetter::on_a_button(Action::Sleep, &assets),
        ],
    ));
}

/// Who sits on the bike has only the key, so that the button hides nothing of the ride.
pub(super) fn offer(
    page: Option<Res<Page>>,
    here: Option<Here>,
    walkers: Query<(), With<OnFoot>>,
    mut buttons: Query<(&Press, &mut Visibility)>,
) {
    let offers = !walkers.is_empty() && here.is_some_and(|here| here.can_stop()) && riding(page);
    let seen = if offers { Visibility::Inherited } else { Visibility::Hidden };
    for (press, mut look) in &mut buttons {
        if *press == Press::Night(NightAsk::Open) {
            look.set_if_neq(seen);
        }
    }
}
