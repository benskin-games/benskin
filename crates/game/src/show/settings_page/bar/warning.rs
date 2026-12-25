//! What a drunk rider reads on the road: that he is drunk, and why the police fined him.

use benskin_sim::{drink::Drunk, story::Language};
use bevy::prelude::*;

use super::state;
use crate::{
    drunk::HowDrunk,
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
        Name::new("Drunk"),
        row,
        Visibility::Hidden,
        children![(plate, BackgroundColor(CHARCOAL.with_alpha(PLATE)), children![words])],
    ));
}

/// What the rider reads now, or `None` when he is sober.
fn words(language: Language, drunk: Drunk, was_fined: bool) -> Option<&'static str> {
    let (french, english) = if was_fined {
        ("Amende\u{a0}: la police a senti l’alcool", "Fined: the police smelt the alcohol")
    } else if drunk.is_sober() {
        return None;
    } else {
        state(drunk)
    };
    Some(in_language(language, french, english))
}

pub(super) fn warn(
    time: Res<Time>,
    (page, spoken, drunk): (Option<Res<Page>>, Res<Spoken>, Res<HowDrunk>),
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
    let now = words(spoken.0, drunk.0, *fined > 0.0).filter(|_| riding(page));
    if let Some(mut look) = looks.get_mut(parents.root_ancestor(text)).ok() {
        look.set_if_neq(if now.is_some() { Visibility::Inherited } else { Visibility::Hidden });
    }
    if let Some(now) = now.filter(|now| shown.0 != *now) {
        now.clone_into(&mut shown.0);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_sober_rider_reads_nothing() {
        assert_eq!(words(Language::Fr, Drunk::SOBER, false), None);
        assert!(words(Language::Fr, Drunk::after(0.5), false).is_some());
        assert_ne!(
            words(Language::En, Drunk::after(3.0), true),
            words(Language::En, Drunk::after(3.0), false)
        );
    }
}
