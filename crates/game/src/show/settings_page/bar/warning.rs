//! Why the police fined a drunk rider, for some seconds after the fine.

use bevy::prelude::*;

use crate::{
    police::Checked,
    settings::Spoken,
    settings_page::{Page, TEXT_FONT, in_language, riding},
    ui::{PLATE, SMALL},
    view::{CHARCOAL, CREAM},
};

/// Under the plate of the money, in logical pixels.
const TOP: f32 = 52.0;
/// How long the reason of a fine stays, in seconds.
const FINED_FOR: f32 = 6.0;

#[derive(Component)]
pub(super) struct Warning;

pub(super) fn build(mut commands: Commands, assets: Res<AssetServer>) {
    let row = Node {
        position_type: PositionType::Absolute,
        top: px(TOP),
        width: percent(100),
        justify_content: JustifyContent::Center,
        ..default()
    };
    let plate = Node {
        padding: UiRect::axes(px(12), px(4)),
        min_height: px(28),
        max_width: percent(60),
        border_radius: BorderRadius::all(px(8)),
        ..default()
    };
    let font = TextFont {
        font: assets.load(TEXT_FONT).into(),
        font_size: FontSize::Px(SMALL),
        ..default()
    };
    let words = (Warning, Text::default(), font, TextColor(CREAM));
    commands.spawn((
        Name::new("Why he was fined"),
        row,
        Visibility::Hidden,
        children![(plate, BackgroundColor(CHARCOAL.with_alpha(PLATE)), children![words])],
    ));
}

pub(super) fn warn(
    time: Res<Time>,
    (page, spoken): (Option<Res<Page>>, Res<Spoken>),
    mut checked: MessageReader<Checked>,
    mut fined: Local<f32>,
    text: Single<(Entity, &mut Text), With<Warning>>,
    parents: Query<&ChildOf>,
    mut looks: Query<&mut Visibility>,
) {
    *fined -= time.delta_secs();
    if checked.read().any(|check| check.smells && check.outcome.paid > 0) {
        *fined = FINED_FOR;
    }
    let (text, mut shown) = text.into_inner();
    let shows = *fined > 0.0 && riding(page);
    if let Ok(mut look) = looks.get_mut(parents.root_ancestor(text)) {
        look.set_if_neq(if shows { Visibility::Inherited } else { Visibility::Hidden });
    }
    let (french, english) =
        ("Amende\u{a0}: la police a senti l’alcool", "Fined: the police smelt the alcohol");
    let words = in_language(spoken.0, french, english);
    if shown.0 != words {
        words.clone_into(&mut shown.0);
    }
}
