//! The picture between two maps: it goes dark, says where the road leads, and comes back.

use benskin_sim::{region::Region, story::Language};
use bevy::prelude::*;

use crate::{
    ground::Town,
    settings::Spoken,
    settings_page::{TITLE_FONT, in_language},
    travel::Journey,
    ui::TITLE,
    view::{CHARCOAL, CREAM},
};

/// The dark sheet over everything but the pages of the settings.
#[derive(Component)]
struct Curtain;

/// Where the road leads.
#[derive(Component)]
struct Ahead;

/// Shows the way from one map to the next.
pub struct TravelViewPlugin;

impl Plugin for TravelViewPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, hang)
            .add_systems(Update, draw.run_if(resource_exists_and_changed::<Journey>));
    }
}

fn hang(mut commands: Commands, assets: Res<AssetServer>) {
    let font = TextFont {
        font: assets.load(TITLE_FONT).into(),
        font_size: FontSize::Px(TITLE),
        ..default()
    };
    commands.spawn((
        Name::new("Curtain"),
        Curtain,
        GlobalZIndex(3),
        Node {
            position_type: PositionType::Absolute,
            width: percent(100),
            height: percent(100),
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            ..default()
        },
        BackgroundColor(CHARCOAL.with_alpha(0.0)),
        Visibility::Hidden,
        children![(Ahead, Text::default(), font, TextColor(CREAM))],
    ));
}

/// What the player reads on the way from `from` to `to`: the next town, also when a road is
/// between the two.
fn words(from: Region, to: Region, language: Language) -> String {
    let town = to.town_after(from).unwrap_or(to);
    match town.name() {
        Some(name) => in_language(language, "Direction ", "To ").to_owned() + name,
        None if town == Region::LargeTown => {
            in_language(language, "Retour en ville", "Back to town").into()
        }
        // From a town beside the road, it leads two ways.
        None => in_language(language, "Vers la route nationale", "To the main road").into(),
    }
}

fn draw(
    journey: Res<Journey>,
    (town, language): (Res<Town>, Option<Res<Spoken>>),
    curtain: Single<(&mut BackgroundColor, &mut Visibility), With<Curtain>>,
    ahead: Single<(&mut Text, &mut TextColor), With<Ahead>>,
) {
    let darkness = journey.darkness();
    let (mut color, mut visibility) = curtain.into_inner();
    let shown = if darkness > 0.0 { Visibility::Inherited } else { Visibility::Hidden };
    visibility.set_if_neq(shown);
    color.0.set_alpha(darkness);
    let (mut text, mut ink) = ahead.into_inner();
    ink.0.set_alpha(darkness);
    if let Journey::Leaves(gate, _) = *journey {
        let language = language.map_or(Language::Fr, |spoken| spoken.0);
        let words = words(town.0.region, gate.to, language);
        if text.0 != words {
            text.0 = words;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_road_is_called_after_the_town_that_it_leads_to() {
        use Region::{FirstRoad, LargeTown, MountainTown, SlopeTown};
        let french = |from, to| words(from, to, Language::Fr);
        assert_eq!(french(LargeTown, FirstRoad), "Direction Nkongsamba");
        assert_eq!(french(FirstRoad, MountainTown), "Direction Nkongsamba");
        assert_eq!(french(MountainTown, FirstRoad), "Retour en ville");
        assert_eq!(french(FirstRoad, SlopeTown), "Direction Black Ground");
        assert_eq!(french(SlopeTown, FirstRoad), "Vers la route nationale");
    }
}
