//! The button that opens the picture mode, and the bar with its buttons and words.

use benskin_sim::story::Language;
use bevy::{prelude::*, window::PrimaryWindow};

use super::{News, Studio};
use crate::{
    look::Device,
    settings::Spoken,
    settings_page::{Page, Press, TEXT_FONT, button_node, in_language, riding, side},
    ui::{PLATE, SMALL},
    view::{CHARCOAL, CREAM, RIPE_PLANTAIN},
};

impl News {
    fn words(&self, language: Language) -> String {
        let (french, english) = match self {
            Self::Saved(path) => {
                let start = in_language(language, "Photo enregistrée", "Picture saved");
                return format!("{start}\u{a0}: {}", path.display());
            }
            Self::Failed => {
                ("La photo n’a pas pu être enregistrée", "The picture could not be saved")
            }
        };
        in_language(language, french, english).into()
    }
}

/// How to move the camera with this device.
fn help(device: Device, language: Language) -> &'static str {
    let (french, english) = match device {
        Device::Keys | Device::Touch => (
            "Glisser\u{a0}: tourner. Flèches\u{a0}: bouger. Espace, C\u{a0}: monter, descendre. Molette\u{a0}: zoom",
            "Drag: turn. Arrows: move. Space, C: up, down. Wheel: zoom",
        ),
        Device::Gamepad => (
            "Sticks\u{a0}: bouger, tourner. Gâchettes\u{a0}: monter, descendre. L1, R1\u{a0}: zoom",
            "Sticks: move, turn. Triggers: up, down. L1, R1: zoom",
        ),
    };
    in_language(language, french, english)
}

/// The button that stops the ride to take pictures.
#[derive(Component)]
pub(super) struct Opener;
/// The buttons and the words at the bottom of the screen.
#[derive(Component)]
pub(super) struct Bar;
/// The words that this text shows.
#[derive(Component, Debug, Clone, Copy)]
pub(super) enum Words {
    Line,
    Shoot,
    Hide,
    Back,
}

pub(super) fn build(mut commands: Commands, assets: Res<AssetServer>) {
    let text = |words, color| {
        let font = TextFont {
            font: assets.load(TEXT_FONT).into(),
            font_size: FontSize::Px(SMALL),
            ..default()
        };
        (words, Text::default(), font, TextColor(color), TextLayout::justify(Justify::Center))
    };
    let centered = Node {
        position_type: PositionType::Absolute,
        align_items: AlignItems::Center,
        justify_content: JustifyContent::Center,
        ..default()
    };
    // A camera: a box with a lens, and the button on its top.
    commands.spawn((
        Opener,
        Press::OpenPhoto,
        Name::new("Picture button"),
        // Under the buttons of the settings and of the headlamp.
        Node { top: px(116), ..button_node(px(44)) },
        BackgroundColor(CHARCOAL.with_alpha(0.7)),
        children![(
            Node {
                width: px(26),
                height: px(18),
                border: UiRect::all(px(3)),
                border_radius: BorderRadius::all(px(4)),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                ..default()
            },
            BorderColor::all(CREAM),
            children![
                (
                    Node {
                        width: px(8),
                        height: px(8),
                        border_radius: BorderRadius::MAX,
                        ..default()
                    },
                    BackgroundColor(CREAM),
                ),
                (
                    Node { top: px(-6), width: px(10), height: px(3), ..centered.clone() },
                    BackgroundColor(CREAM),
                )
            ],
        )],
    ));

    let button = |press, words, ground, color| {
        let node = Node { padding: UiRect::axes(px(14), px(0)), ..button_node(Val::Auto) };
        (press, node, BackgroundColor(ground), children![text(words, color)])
    };
    let plate = CHARCOAL.with_alpha(PLATE);
    commands
        .spawn((
            Bar,
            Name::new("Picture mode"),
            Node {
                left: px(0),
                right: px(0),
                bottom: px(12),
                padding: UiRect::axes(px(12), px(0)),
                flex_direction: FlexDirection::Column,
                row_gap: px(8),
                ..centered
            },
            Visibility::Hidden,
        ))
        .with_children(|bar| {
            bar.spawn((
                Node {
                    padding: UiRect::axes(px(12), px(2)),
                    border_radius: BorderRadius::all(px(8)),
                    ..default()
                },
                BackgroundColor(plate),
                children![text(Words::Line, CREAM)],
            ));
            bar.spawn(Node {
                flex_wrap: FlexWrap::Wrap,
                justify_content: JustifyContent::Center,
                column_gap: px(8),
                row_gap: px(8),
                ..default()
            })
            .with_children(|row| {
                row.spawn(button(Press::Shoot, Words::Shoot, RIPE_PLANTAIN, CHARCOAL));
                row.spawn(button(Press::HideButtons, Words::Hide, plate, CREAM));
                row.spawn(button(Press::Close, Words::Back, plate, CREAM));
            });
        });
}

type OnlyBar = (With<Bar>, Without<Opener>);

/// Shows the button during the ride, and the bar in the picture mode.
pub(super) fn show(
    page: Res<Page>,
    studio: Res<Studio>,
    window: Single<&Window, With<PrimaryWindow>>,
    opener: Single<(&mut Node, &mut Visibility), With<Opener>>,
    mut bar: Single<&mut Visibility, OnlyBar>,
) {
    let seen = |yes| if yes { Visibility::Inherited } else { Visibility::Hidden };
    bar.set_if_neq(seen(page.takes_pictures() && !studio.hides_buttons && !studio.shoots));
    let (mut node, mut visibility) = opener.into_inner();
    visibility.set_if_neq(seen(riding(Some(page))));
    let right = px(side(window.width()));
    if node.right != right {
        (node.position_type, node.right) = (PositionType::Absolute, right);
    }
}

pub(super) fn write(
    (studio, device, spoken): (Res<Studio>, Res<Device>, Res<Spoken>),
    mut texts: Query<(&Words, &mut Text)>,
) {
    let language = spoken.0;
    for (words, mut text) in &mut texts {
        let now = match (words, &studio.news) {
            (Words::Line, Some(news)) => news.words(language),
            (Words::Line, None) => help(*device, language).into(),
            (Words::Shoot, _) => in_language(language, "Prendre la photo", "Take picture").into(),
            (Words::Hide, _) => in_language(language, "Cacher", "Hide").into(),
            (Words::Back, _) => in_language(language, "Jouer", "Play").into(),
        };
        if text.0 != now {
            text.0 = now;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_language_has_its_own_help_for_each_device() {
        for device in [Device::Keys, Device::Gamepad] {
            assert_ne!(help(device, Language::Fr), help(device, Language::En));
        }
    }
}
