//! What someone who waves pays, over their head, with the length of the normal way. So the player
//! compares clients before one gets on. In a rich quarter it also says what they add for a clean bike
//! and a good driver, or why they add little.

use benskin_sim::{
    region::Region,
    standards::{Bonus, Lacks},
    story::Language,
};
use bevy::prelude::*;

use crate::{
    bargain::Agreed,
    client,
    mini_map::price,
    mirror::Eye,
    moving::Beyond,
    second_client::Asks,
    settings::Spoken,
    settings_page::{Page, TITLE_FONT, in_language, riding},
    ui::{PLATE, SMALL},
    view::{CHARCOAL, CREAM, RIPE_PLANTAIN},
};

// Sizes are in logical pixels.
const WIDTH: f32 = 440.0;
const HEIGHT: f32 = 30.0;
/// Between the head and the tag, in metres.
const ABOVE: f32 = 0.55;

/// The tag of this person.
#[derive(Component)]
struct Tag(Entity);

/// The price, what the client adds to it, and the length of the way.
#[derive(Component, Clone, Copy)]
enum Part {
    Price,
    Bonus,
    Way,
}

/// Shows the prices of the people who wave.
pub struct PriceTagPlugin;

impl Plugin for PriceTagPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, (hang, follow, write).chain());
    }
}

/// Everyone who asks has a tag, and nobody else.
fn hang(
    mut commands: Commands,
    assets: Res<AssetServer>,
    new: Query<Entity, Added<Asks>>,
    asking: Query<(), With<Asks>>,
    tags: Query<(Entity, &Tag)>,
) {
    for (tag, person) in &tags {
        if !asking.contains(person.0) || new.contains(person.0) {
            commands.entity(tag).despawn();
        }
    }
    for person in &new {
        let font = || TextFont {
            font: assets.load(TITLE_FONT).into(),
            font_size: FontSize::Px(SMALL),
            ..default()
        };
        let part =
            |part, color| (part, Text::default(), font(), TextColor(color), TextLayout::no_wrap());
        commands.spawn((
            Tag(person),
            Name::new("Price"),
            Node {
                position_type: PositionType::Absolute,
                width: px(WIDTH),
                height: px(HEIGHT),
                justify_content: JustifyContent::Center,
                ..default()
            },
            // Under every other plate.
            GlobalZIndex(-1),
            Visibility::Hidden,
            children![(
                Node {
                    column_gap: px(8),
                    align_items: AlignItems::Center,
                    padding: UiRect::axes(px(8), px(0)),
                    border_radius: BorderRadius::all(px(8)),
                    ..default()
                },
                BackgroundColor(CHARCOAL.with_alpha(PLATE)),
                children![
                    part(Part::Price, RIPE_PLANTAIN),
                    part(Part::Bonus, RIPE_PLANTAIN),
                    part(Part::Way, CREAM)
                ],
            )],
        ));
    }
}

fn follow(
    page: Option<Res<Page>>,
    camera: Query<(&Camera, &GlobalTransform), Eye>,
    people: Query<&GlobalTransform, With<Asks>>,
    mut tags: Query<(&Tag, &mut Node, &mut Visibility)>,
) {
    let seen = camera.iter().next().filter(|_| riding(page));
    for (tag, mut node, mut visibility) in &mut tags {
        let head = people.get(tag.0).ok().and_then(|person| {
            let (camera, from) = seen?;
            let over = person.translation() + Vec3::Y * (client::SIZE.y / 2.0 + ABOVE);
            camera.world_to_viewport(from, over).ok()
        });
        let shows = if head.is_some() { Visibility::Inherited } else { Visibility::Hidden };
        visibility.set_if_neq(shows);
        if let Some(head) = head {
            node.left = px(head.x - WIDTH / 2.0);
            node.top = px(head.y - HEIGHT);
        }
    }
}

fn write(
    agreed: Query<(&Agreed, Option<&Beyond>)>,
    language: Option<Res<Spoken>>,
    tags: Query<(Entity, &Tag)>,
    children: Query<&Children>,
    mut texts: Query<(&Part, &mut Text)>,
) {
    let language = language.as_deref().map_or(Language::Fr, |it| it.0);
    for (entity, tag) in &tags {
        let Ok((agreed, beyond)) = agreed.get(tag.0) else { continue };
        for child in children.iter_descendants(entity) {
            let Ok((part, mut text)) = texts.get_mut(child) else { continue };
            text.set_if_neq(Text(match part {
                Part::Price => price(agreed),
                Part::Bonus => bonus(agreed.bonus(), language),
                Part::Way => way(agreed.metres(), beyond.map(|it| it.0), language),
            }));
        }
    }
}

/// What the client adds, or what keeps them from it. Nothing where nobody looks at the bike.
fn bonus(bonus: Bonus, language: Language) -> String {
    match bonus.lacks {
        Some(Lacks::CleanBike) => in_language(language, "moto sale", "dirty bike").into(),
        Some(Lacks::GoodRecord) => {
            in_language(language, "clients mécontents", "unhappy clients").into()
        }
        None if bonus.share < 0.005 => String::new(),
        None => format!("+{:.0}\u{a0}%", bonus.share * 100.0),
    }
}

/// The length of the way, and the town where it ends when that is another one.
fn way(metres: f32, town: Option<Region>, language: Language) -> String {
    let length = length(metres);
    town.map_or_else(
        || length.clone(),
        |town| {
            let name = town.name().unwrap_or(in_language(language, "Grande ville", "Large town"));
            format!("{name} · {length}")
        },
    )
}

/// A length as the player reads it: to 10 m, and from 1 km on to 100 m.
fn length(metres: f32) -> String {
    let tens = (metres / 10.0).round() * 10.0;
    if tens < 1_000.0 {
        format!("{tens:.0}\u{a0}m")
    } else {
        format!("{:.1}\u{a0}km", metres / 1_000.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_length_is_short_to_read() {
        assert_eq!(length(83.0), "80\u{a0}m");
        assert_eq!(length(998.0), "1.0\u{a0}km");
        assert_eq!(length(4_260.0), "4.3\u{a0}km");
    }

    #[test]
    fn a_bonus_says_how_much_or_what_is_missing() {
        let says = |share, lacks| bonus(Bonus { share, lacks }, Language::Fr);
        assert_eq!(says(0.0, None), "");
        assert_eq!(says(0.36, None), "+36\u{a0}%");
        assert_eq!(says(0.1, Some(Lacks::CleanBike)), "moto sale");
        assert_eq!(says(0.1, Some(Lacks::GoodRecord)), "clients mécontents");
    }

    #[test]
    fn a_way_to_another_town_says_its_name() {
        let to = |town| way(5_100.0, town, Language::Fr);
        assert_eq!(to(None), "5.1\u{a0}km");
        assert_eq!(to(Some(Region::MarketTown)), "Grand Tchop · 5.1\u{a0}km");
        assert_eq!(to(Some(Region::LargeTown)), "Big Wata · 5.1\u{a0}km");
    }
}
