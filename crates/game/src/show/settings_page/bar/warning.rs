//! Why the police fined a drunk rider, for some seconds after the fine.

use bevy::prelude::*;

use crate::{
    notice::{TOP, notice},
    police::Checked,
    settings::Spoken,
    settings_page::{Page, in_language, riding},
};

/// How long the reason of a fine stays, in seconds.
const FINED_FOR: f32 = 6.0;

/// The text.
#[derive(Component)]
pub(super) struct Warning;

/// What shows or hides it.
#[derive(Component)]
pub(super) struct Row;

pub(super) fn build(mut commands: Commands, assets: Res<AssetServer>) {
    commands.spawn(notice("Why he was fined", TOP, Row, Warning, &assets));
}

pub(super) fn warn(
    time: Res<Time>,
    (page, spoken): (Option<Res<Page>>, Res<Spoken>),
    mut checked: MessageReader<Checked>,
    mut fined: Local<f32>,
    mut shown: Single<&mut Text, With<Warning>>,
    mut look: Single<&mut Visibility, With<Row>>,
) {
    *fined -= time.delta_secs();
    if checked.read().any(|check| check.smells && check.outcome.paid > 0) {
        *fined = FINED_FOR;
    }
    let shows = *fined > 0.0 && riding(page);
    look.set_if_neq(if shows { Visibility::Inherited } else { Visibility::Hidden });
    let (french, english) =
        ("Amende\u{a0}: la police a senti l’alcool", "Fined: the police smelt the alcohol");
    let words = in_language(spoken.0, french, english);
    if shown.0 != words {
        words.clone_into(&mut shown.0);
    }
}
