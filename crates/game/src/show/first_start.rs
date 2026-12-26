//! The first start: the player picks the quality of the picture before the first ride. The game
//! has already picked one, so a single touch is enough. The settings page can change it later.

use benskin_sim::{
    quality::{Level, Quality},
    story::Language,
};
use bevy::{prelude::*, window::PrimaryWindow};

use crate::{
    quality::{AwaitingFirstChoice, QualityChoice},
    settings::Spoken,
    settings_page::{
        Page, Press, TEXT_FONT, TITLE_FONT, button_node, in_language, quality_name, side,
    },
    ui::{SMALL, TITLE},
    view::{CHARCOAL, CREAM, RIPE_PLANTAIN},
};

// Sizes are in logical pixels.
/// From one card to the next, and from one line to the next.
const APART: f32 = 12.0;
const EDGE: f32 = 3.0;
/// The size of the pictures in their files.
const PICTURE: Vec2 = Vec2::new(440.0, 176.0);
/// The widest that the cards become on a large screen.
const WIDEST: f32 = 900.0;

/// The whole screen.
#[derive(Component)]
struct Screen;
/// The card of a tier.
#[derive(Component)]
struct Card(Quality);

/// The words of the screen.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
enum Says {
    Title,
    Tier(Quality),
    What(Quality, Level),
    Suggested,
    Settings,
    OtherLanguage,
    Play,
}

impl Says {
    fn words(self, language: Language) -> &'static str {
        let (french, english) = match self {
            Self::Title => ("Qualité de l’image", "Picture quality"),
            Self::Tier(quality) => return quality_name(quality, language),
            Self::What(Quality::Low, _) => ("La plus fluide", "The smoothest"),
            Self::What(_, Level::Least | Level::Light | Level::Medium) => {
                ("Avec des ombres", "With shadows")
            }
            Self::What(_, Level::Strong) => {
                ("Ombres nettes, plus de lampes", "Sharp shadows, more lamps")
            }
            Self::What(_, Level::Full) => ("Plus de détails au loin", "More detail far away"),
            Self::Suggested => ("Conseillée", "Suggested"),
            Self::Settings => ("Tous les réglages", "All settings"),
            // In the language of the player who looks for it.
            Self::OtherLanguage => ("English", "Français"),
            Self::Play => ("Jouer", "Play"),
        };
        in_language(language, french, english)
    }
}

/// The drawing of what the game shows on this level.
fn picture_of(level: Level) -> &'static str {
    match level {
        Level::Least | Level::Light => "icons/picture-low.png",
        Level::Medium => "icons/picture-medium.png",
        Level::Strong => "icons/picture-high.png",
        Level::Full => "icons/picture-full.png",
    }
}

/// Asks the player for a tier, until they have picked one.
pub struct FirstStartPlugin;

impl Plugin for FirstStartPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, ask.run_if(|first: Res<AwaitingFirstChoice>| first.0))
            .add_systems(
                Update,
                (fit, (mark, write), hide, leave).chain().run_if(any_with_component::<Screen>),
            );
    }
}

fn ask(
    mut commands: Commands,
    assets: Res<AssetServer>,
    suggested: Res<QualityChoice>,
    mut page: ResMut<Page>,
    mut clock: ResMut<Time<Virtual>>,
) {
    page.ask_first();
    clock.pause();

    let words = |says, size, color| {
        let file = if size > SMALL { TITLE_FONT } else { TEXT_FONT };
        let font =
            TextFont { font: assets.load(file).into(), font_size: FontSize::Px(size), ..default() };
        (says, Text::default(), font, TextColor(color))
    };
    let line = || Node {
        align_items: AlignItems::Center,
        justify_content: JustifyContent::SpaceBetween,
        column_gap: px(APART),
        ..default()
    };

    let screen = commands
        .spawn((
            Screen,
            Name::new("First start"),
            Node {
                position_type: PositionType::Absolute,
                width: percent(100),
                height: percent(100),
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                row_gap: px(APART),
                ..default()
            },
            BackgroundColor(CHARCOAL),
            // Over the dark sheet that hides the town while it loads, and under the settings.
            GlobalZIndex(3),
            ZIndex(-1),
        ))
        .id();
    let row = |commands: &mut Commands, node: Node| {
        let node = Node { width: percent(100), max_width: px(WIDEST), ..node };
        commands.spawn((node, ChildOf(screen))).id()
    };

    let top = row(&mut commands, line());
    commands.entity(top).with_children(|top| {
        top.spawn(words(Says::Title, TITLE, RIPE_PLANTAIN));
        top.spawn((
            Press::OtherLanguage,
            Node { border: UiRect::all(px(1)), ..button_node(px(104)) },
            BorderColor::all(CREAM.with_alpha(0.4)),
            children![words(Says::OtherLanguage, SMALL, CREAM)],
        ));
    });

    let cards = row(
        &mut commands,
        Node { align_items: AlignItems::Stretch, column_gap: px(APART), ..default() },
    );
    for quality in Quality::ALL {
        let level = quality.on(suggested.platform);
        let picture = assets.load(picture_of(level));
        let card = commands
            .spawn((
                Card(quality),
                Press::Pick(quality),
                ChildOf(cards),
                Node {
                    // The three cards share the width, whatever their words need.
                    flex_grow: 1.0,
                    flex_basis: px(0),
                    min_width: px(0),
                    flex_direction: FlexDirection::Column,
                    border: UiRect::all(px(EDGE)),
                    border_radius: BorderRadius::all(px(8)),
                    ..default()
                },
                BorderColor::all(Color::NONE),
                BackgroundColor(CREAM.with_alpha(0.05)),
            ))
            .id();
        commands.spawn((
            ChildOf(card),
            ImageNode::new(picture),
            Node { width: percent(100), aspect_ratio: Some(PICTURE.x / PICTURE.y), ..default() },
        ));
        let texts = Node {
            flex_direction: FlexDirection::Column,
            padding: UiRect::axes(px(6), px(4)),
            ..default()
        };
        commands.spawn((ChildOf(card), texts)).with_children(|texts| {
            texts.spawn(words(Says::Tier(quality), 24.0, CREAM));
            texts.spawn(words(Says::What(quality, level), SMALL, CREAM));
            if quality == suggested.tier {
                texts.spawn(words(Says::Suggested, SMALL, RIPE_PLANTAIN));
            }
        });
    }

    let bottom = row(&mut commands, line());
    commands.entity(bottom).with_children(|bottom| {
        bottom.spawn((
            Press::Open,
            Node { border: UiRect::all(px(1)), ..button_node(px(170)) },
            BorderColor::all(CREAM.with_alpha(0.4)),
            children![words(Says::Settings, SMALL, CREAM)],
        ));
        bottom.spawn((
            Press::Close,
            Node { flex_shrink: 0.0, ..button_node(px(150)) },
            BackgroundColor(RIPE_PLANTAIN),
            children![words(Says::Play, 24.0, CHARCOAL)],
        ));
    });
}

/// Keeps the cards away from a notch.
fn fit(window: Single<Ref<Window>, With<PrimaryWindow>>, screen: Single<(&mut Node, Ref<Screen>)>) {
    let (mut node, new) = screen.into_inner();
    if window.is_changed() || new.is_added() {
        node.padding = UiRect::axes(px(side(window.width())), px(8));
    }
}

/// Marks the tier that the game uses now.
fn mark(choice: Res<QualityChoice>, mut cards: Query<(&Card, &mut BorderColor)>) {
    for (card, mut border) in &mut cards {
        let color = if card.0 == choice.tier { RIPE_PLANTAIN } else { CREAM.with_alpha(0.15) };
        border.set_if_neq(BorderColor::all(color));
    }
}

fn write(spoken: Res<Spoken>, mut texts: Query<(&Says, &mut Text)>) {
    for (says, mut text) in &mut texts {
        let words = says.words(spoken.0);
        if text.0 != words {
            text.0 = words.into();
        }
    }
}

/// Leaves the place to the settings while they are open.
fn hide(page: Res<Page>, mut screen: Single<&mut Visibility, With<Screen>>) {
    let shows = page.shows_first_start();
    screen.set_if_neq(if shows { Visibility::Inherited } else { Visibility::Hidden });
}

/// The screen never comes back during this start.
fn leave(mut commands: Commands, page: Res<Page>, screen: Single<Entity, With<Screen>>) {
    if !page.asks_first() {
        commands.entity(*screen).despawn();
    }
}
