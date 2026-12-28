//! The picture between two maps: it goes dark, says where the road leads, and comes back. At the start
//! it is dark too, until the town around the player is there.

use benskin_sim::{
    region::{Region, RegionKind},
    story::Language,
};
use bevy::prelude::*;

use crate::{
    ground::Town,
    settings::Spoken,
    settings_page::{TITLE_FONT, in_language},
    town_view::Veil,
    travel::Journey,
    ui::TITLE,
    view::{CHARCOAL, CREAM},
};

/// The dark sheet over everything but the settings and the pages that open the game. Those have the
/// same global layer, and a higher `ZIndex`.
#[derive(Component)]
struct Curtain;

/// Where the road leads.
#[derive(Component)]
struct Ahead;

/// Shows the way from one map to the next.
pub struct TravelViewPlugin;

impl Plugin for TravelViewPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, hang).add_systems(Update, draw);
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
        ZIndex(-2),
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
        // From a town or village beside the road, it leads two ways.
        None if from.kind() != RegionKind::Road => {
            in_language(language, "Vers la route nationale", "To the main road").into()
        }
        None => String::new(),
    }
}

fn draw(
    (journey, veil): (Option<Res<Journey>>, Option<Res<Veil>>),
    (town, language): (Res<Town>, Option<Res<Spoken>>),
    curtain: Single<(&mut BackgroundColor, &mut Visibility), With<Curtain>>,
    ahead: Single<(&mut Text, &mut TextColor), With<Ahead>>,
) {
    let journey = journey.map_or(Journey::Rides, |journey| *journey);
    let darkness = journey.darkness().max(veil.map_or(0.0, |veil| veil.darkness()));
    let (mut color, mut visibility) = curtain.into_inner();
    let shown = if darkness > 0.0 { Visibility::Inherited } else { Visibility::Hidden };
    visibility.set_if_neq(shown);
    if color.0.alpha() == darkness {
        return;
    }
    color.0.set_alpha(darkness);
    let (mut text, mut ink) = ahead.into_inner();
    ink.0.set_alpha(darkness);
    let language = language.map_or(Language::Fr, |spoken| spoken.0);
    if darkness == 0.0 {
        // The next time, it may hide something else.
        text.0.clear();
    } else if let Journey::Leaves(gate, _) = journey {
        let words = words(town.0.region, gate.to, language);
        if text.0 != words {
            text.0 = words;
        }
    } else if text.0.is_empty() {
        text.0 = in_language(language, "La ville se charge", "Loading the town").into();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_road_is_called_after_the_town_that_it_leads_to() {
        use Region::{FirstRoad, ForestVillage, LargeTown, MountainTown, SlopeTown};
        let french = |from, to| words(from, to, Language::Fr);
        assert_eq!(french(LargeTown, FirstRoad), "Direction Vieux Kwat");
        assert_eq!(french(FirstRoad, MountainTown), "Direction Vieux Kwat");
        assert_eq!(french(MountainTown, FirstRoad), "Direction Big Wata");
        assert_eq!(french(FirstRoad, SlopeTown), "Direction Black Ground");
        assert_eq!(french(SlopeTown, FirstRoad), "Vers la route nationale");
        assert_eq!(french(FirstRoad, ForestVillage), "Direction Fond Brousse");
        assert_eq!(french(ForestVillage, FirstRoad), "Vers la route nationale");
    }
}
