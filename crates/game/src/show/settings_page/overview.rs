//! Which key, button or thumb does what: the player's own choices, over the whole screen. A key and a
//! button on the screen open it during the ride, which goes on behind it, as behind the settings.

use bevy::{prelude::*, window::PrimaryWindow};

use super::{
    Page, Press, SIDE, Sheet, TEXT_FONT, THUMB, button_node, in_language,
    layout::{HEADER, OVER_THE_MAP, PADDING},
    riding, side,
};
use crate::{
    bindings::{Action, Bindings, Column, Input},
    look::Device,
    photo::Album,
    settings::Spoken,
    touch::Halves,
    ui::SMALL,
    view::{CHARCOAL, CREAM, RIPE_PLANTAIN},
};

mod sheets;

use sheets::lines;

/// Between two buttons of the screen.
const GAP: f32 = 8.0;
/// From this width on, there is room for two columns.
const TWO_COLUMNS: f32 = 560.0;
/// How high a line grows on a high screen.
const HIGHEST_LINE: f32 = 44.0;
/// How wide the lines become on a wide screen.
const WIDEST: f32 = 960.0;

/// The whole page.
#[derive(Component)]
struct Panel;
/// Holds the lines of the sheet that shows.
#[derive(Component)]
struct Lines;
/// The button on the screen that opens the page.
#[derive(Component)]
struct Opener;

/// The words that a text of the page shows.
#[derive(Component, Debug, Clone, Copy)]
enum Words {
    Name(Sheet),
    Back,
    Change,
}

/// The letter of a key in the corner of the button that does the same. It shows while the player
/// uses the keyboard.
#[derive(Component)]
pub(crate) struct KeyLetter(Action);

impl KeyLetter {
    pub(crate) fn on_a_button(action: Action, assets: &AssetServer) -> impl Bundle {
        let corner = Node {
            position_type: PositionType::Absolute,
            right: px(5),
            bottom: px(0),
            ..default()
        };
        let font = TextFont {
            font: assets.load(TEXT_FONT).into(),
            font_size: FontSize::Px(SMALL * 0.7),
            ..default()
        };
        (Self(action), corner, Text::default(), font, TextColor(CREAM), Visibility::Hidden)
    }
}

pub(super) fn add(app: &mut App) {
    app.init_resource::<Halves>()
        .add_systems(Startup, build)
        .add_systems(Update, (show_opener, write_letters, (fit, write, fill).chain()));
}

fn build(mut commands: Commands, assets: Res<AssetServer>) {
    let words = |words, color| {
        let font = TextFont {
            font: assets.load(TEXT_FONT).into(),
            font_size: FontSize::Px(SMALL),
            ..default()
        };
        (words, Text::default(), font, TextColor(color), TextLayout::no_wrap())
    };
    let font = TextFont {
        font: assets.load(super::TITLE_FONT).into(),
        font_size: FontSize::Px(crate::ui::BODY),
        ..default()
    };
    commands.spawn((
        Opener,
        Press::OpenOverview,
        Name::new("Controls button"),
        Node { position_type: PositionType::Absolute, top: px(SIDE), ..button_node(px(THUMB)) },
        BackgroundColor(CHARCOAL.with_alpha(0.7)),
        Visibility::Hidden,
        children![
            (Text::new("?"), font, TextColor(CREAM)),
            KeyLetter::on_a_button(Action::Overview, &assets),
        ],
    ));

    let sheet = |sheet| {
        let node = Node {
            padding: UiRect::axes(px(8), px(0)),
            min_width: px(THUMB),
            border: UiRect::bottom(px(3)),
            border_radius: BorderRadius::ZERO,
            ..button_node(auto())
        };
        let line = BorderColor::all(Color::NONE);
        (Press::Read(sheet), node, line, children![words(Words::Name(sheet), CREAM)])
    };
    commands.spawn((
        Panel,
        OVER_THE_MAP,
        Name::new("Overview of the controls"),
        Node {
            position_type: PositionType::Absolute,
            left: px(0),
            top: px(0),
            flex_direction: FlexDirection::Column,
            ..default()
        },
        BackgroundColor(CHARCOAL.with_alpha(0.97)),
        Visibility::Hidden,
        children![
            (
                Node {
                    height: px(HEADER),
                    flex_shrink: 0.0,
                    align_items: AlignItems::Center,
                    justify_content: JustifyContent::SpaceBetween,
                    ..default()
                },
                children![
                    (
                        Node { column_gap: px(2), ..default() },
                        children![sheet(Sheet::Keys), sheet(Sheet::Gamepad), sheet(Sheet::Thumbs)],
                    ),
                    (
                        Press::Close,
                        button_node(px(90)),
                        BackgroundColor(RIPE_PLANTAIN),
                        children![words(Words::Back, CHARCOAL)],
                    )
                ],
            ),
            (Lines, Node { flex_grow: 1.0, flex_basis: px(0), column_gap: px(16), ..default() }),
            (
                Press::ChangeControls,
                Node {
                    align_self: AlignSelf::End,
                    flex_shrink: 0.0,
                    padding: UiRect::axes(px(12), px(0)),
                    ..button_node(auto())
                },
                BackgroundColor(CREAM.with_alpha(0.08)),
                children![words(Words::Change, CREAM)],
            )
        ],
    ));
}

/// The button is beside the one of the settings, while the player rides. A narrow screen has the money
/// there, so it goes below the other buttons.
fn show_opener(
    page: Option<Res<Page>>,
    window: Single<&Window, With<PrimaryWindow>>,
    opener: Single<(&mut Node, &mut Visibility), With<Opener>>,
) {
    let (mut node, mut visibility) = opener.into_inner();
    let shown = if riding(page) { Visibility::Inherited } else { Visibility::Hidden };
    visibility.set_if_neq(shown);
    let one = THUMB + GAP;
    let narrow = window.width() < TWO_COLUMNS;
    let (along, down) = if narrow { (0.0, 3.0 * one) } else { (one, 0.0) };
    let (right, top) = (px(side(window.width()) + along), px(SIDE + down));
    if (node.right, node.top) != (right, top) {
        (node.right, node.top) = (right, top);
    }
}

fn write_letters(
    device: Option<Res<Device>>,
    (bindings, spoken): (Res<Bindings>, Option<Res<Spoken>>),
    mut letters: Query<(&KeyLetter, &mut Text, &mut Visibility)>,
) {
    let language = spoken.map_or_else(|| Spoken::default().0, |spoken| spoken.0);
    let types = device.is_some_and(|device| *device == Device::Keys);
    for (letter, mut text, mut visibility) in &mut letters {
        // The corner has no room for the name of a longer key.
        let keys = [Column::Key, Column::OtherKey].map(|column| bindings.at(letter.0, column));
        let names = keys.into_iter().flatten().map(|key: Input| bindings.name(key, language));
        let short = names.into_iter().find(|name| name.chars().count() == 1);
        let shown = types && short.is_some();
        visibility.set_if_neq(if shown { Visibility::Inherited } else { Visibility::Hidden });
        let short = short.unwrap_or_default();
        if text.0 != short {
            text.0 = short;
        }
    }
}

/// Fits the page to the screen.
fn fit(
    window: Single<Ref<Window>, With<PrimaryWindow>>,
    page: Res<Page>,
    panel: Single<(&mut Node, &mut Visibility), With<Panel>>,
) {
    if !window.is_changed() && !page.is_changed() {
        return;
    }
    let (mut node, mut visibility) = panel.into_inner();
    let shown = if page.shows_overview() { Visibility::Inherited } else { Visibility::Hidden };
    visibility.set_if_neq(shown);
    let beside = side(window.width()).max((window.width() - WIDEST) / 2.0);
    (node.width, node.height) = (px(window.width()), px(window.height()));
    node.padding = UiRect::axes(px(beside), px(PADDING));
}

/// Writes the words of the buttons, and marks the sheet that shows.
fn write(
    (page, spoken): (Res<Page>, Res<Spoken>),
    mut texts: Query<(&Words, &mut Text)>,
    mut sheets: Query<(&Press, &mut BorderColor)>,
) {
    if !page.shows_overview() || !(page.is_changed() || spoken.is_changed()) {
        return;
    }
    let name = |french, english| in_language(spoken.0, french, english);
    for (words, mut text) in &mut texts {
        text.0 = match *words {
            Words::Name(Sheet::Keys) => name("Clavier", "Keyboard"),
            Words::Name(Sheet::Gamepad) => name("Manette", "Gamepad"),
            Words::Name(Sheet::Thumbs) => name("Pouces", "Thumbs"),
            Words::Back => name("Retour", "Back"),
            Words::Change => name("Changer les touches", "Change the controls"),
        }
        .into();
    }
    for (press, mut border) in &mut sheets {
        if let Press::Read(sheet) = press {
            let color = if *sheet == page.sheet { RIPE_PLANTAIN } else { Color::NONE };
            border.set_if_neq(BorderColor::all(color));
        }
    }
}

/// Draws the lines of the sheet: what it does, then each key on a plate of its own.
fn fill(
    mut commands: Commands,
    assets: Res<AssetServer>,
    window: Single<Ref<Window>, With<PrimaryWindow>>,
    (page, bindings, spoken): (Res<Page>, Res<Bindings>, Res<Spoken>),
    (halves, album): (Res<Halves>, Option<Res<Album>>),
    holder: Single<Entity, With<Lines>>,
) {
    let changed = window.is_changed()
        || page.is_changed()
        || bindings.is_changed()
        || spoken.is_changed()
        || halves.is_changed();
    if !page.shows_overview() || !changed {
        return;
    }
    let text = |words: String, color| {
        let font = TextFont {
            font: assets.load(TEXT_FONT).into(),
            font_size: FontSize::Px(SMALL),
            ..default()
        };
        (Text(words), font, TextColor(color), TextLayout::no_wrap())
    };
    let lines = lines(page.sheet, &bindings, *halves, album.is_some(), spoken.0);
    let columns = if window.width() >= TWO_COLUMNS { 2 } else { 1 };
    let in_one = lines.len().div_ceil(columns);
    commands.entity(*holder).despawn_children().with_children(|holder| {
        for lines in lines.chunks(in_one) {
            let column = Node {
                flex_direction: FlexDirection::Column,
                flex_grow: 1.0,
                flex_basis: px(0),
                ..default()
            };
            holder.spawn(column).with_children(|column| {
                for (name, keys) in lines {
                    let line = Node {
                        height: percent(100.0 / in_one as f32),
                        max_height: px(HIGHEST_LINE),
                        align_items: AlignItems::Center,
                        column_gap: px(4),
                        ..default()
                    };
                    column.spawn(line).with_children(|line| {
                        let node = Node { flex_grow: 1.0, ..default() };
                        line.spawn((node, children![text((*name).into(), CREAM)]));
                        for key in keys {
                            line.spawn((
                                Node {
                                    padding: UiRect::axes(px(7), px(0)),
                                    min_width: px(26),
                                    justify_content: JustifyContent::Center,
                                    border_radius: BorderRadius::all(px(5)),
                                    ..default()
                                },
                                BackgroundColor(CREAM.with_alpha(0.12)),
                                children![text(key.clone(), RIPE_PLANTAIN)],
                            ));
                        }
                    });
                }
            });
        }
    });
}
