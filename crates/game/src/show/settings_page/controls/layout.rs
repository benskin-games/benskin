//! Where the boxes and the words of the page are.

use bevy::{prelude::*, window::PrimaryWindow};

use super::{PARTS, editor::Editor, part_of};
use crate::{
    bindings::{Action, Bindings, Column},
    fullscreen::Fullscreen,
    photo::Album,
    settings::Spoken,
    settings_page::{
        Page, Press, TEXT_FONT, THUMB, button_node, in_language,
        layout::{HEADER, HIGHEST_ROW, OVER_THE_MAP, PADDING, page_width_of},
    },
    ui::SMALL,
    view::{CHARCOAL, CREAM, RIPE_PLANTAIN},
};

/// How wide the page is: a name and three boxes.
const WIDTH: f32 = 580.0;
/// From this width on, the rows have room for the second key.
const ROOM_FOR_THREE: f32 = 500.0;
const BOX: f32 = 126.0;
/// On the narrowest phone.
const NARROW_BOX: f32 = 116.0;

/// The whole page.
#[derive(Component)]
pub(super) struct Panel;

/// The row of an action.
#[derive(Component)]
pub(super) struct Line(Action);

/// The words that a text of the page shows.
#[derive(Component, Debug, Clone, Copy)]
pub(super) enum Words {
    Part(usize),
    Back,
    Name(Action),
    Held(Action, Column),
    Note,
    First,
}

/// Room of the page on a screen this wide: its width, and what stays free at its left and right.
pub(super) fn width(screen: f32, whole: bool) -> (f32, f32, f32) {
    page_width_of(WIDTH, screen, whole)
}

pub(super) fn has_three(width: f32) -> bool {
    width >= ROOM_FOR_THREE
}

pub(super) fn build(mut commands: Commands, assets: Res<AssetServer>) {
    let words = |words, color| {
        let font = TextFont {
            font: assets.load(TEXT_FONT).into(),
            font_size: FontSize::Px(SMALL),
            ..default()
        };
        (words, Text::default(), font, TextColor(color))
    };
    let row = |height| Node {
        min_height: px(height),
        align_items: AlignItems::Center,
        justify_content: JustifyContent::SpaceBetween,
        ..default()
    };
    let page = commands
        .spawn((
            Panel,
            OVER_THE_MAP,
            Name::new("Controls page"),
            Node {
                position_type: PositionType::Absolute,
                left: px(0),
                top: px(0),
                flex_direction: FlexDirection::Column,
                ..default()
            },
            BackgroundColor(CHARCOAL.with_alpha(0.97)),
            Visibility::Hidden,
        ))
        .id();
    let part = |part| {
        let node = Node {
            padding: UiRect::axes(px(6), px(0)),
            min_width: px(THUMB),
            border: UiRect::bottom(px(3)),
            border_radius: BorderRadius::ZERO,
            ..button_node(auto())
        };
        let line = BorderColor::all(Color::NONE);
        (Press::TurnControls(part), node, line, children![words(Words::Part(part), CREAM)])
    };
    commands.spawn((
        ChildOf(page),
        Node { flex_shrink: 0.0, ..row(HEADER) },
        children![
            (
                Node { column_gap: px(2), ..default() },
                children![part(0), part(1), part(2), part(3)]
            ),
            (
                Press::Close,
                button_node(px(90)),
                BackgroundColor(RIPE_PLANTAIN),
                children![words(Words::Back, CHARCOAL)],
            )
        ],
    ));
    let others = Action::GEARS.into_iter().chain(Action::STANDS);
    for action in PARTS.into_iter().flatten().copied().chain(others) {
        let held = |column| {
            (
                Press::Bind(action, column),
                Node {
                    border: UiRect::all(px(2)),
                    height: percent(100),
                    flex_shrink: 0.0,
                    ..button_node(px(BOX))
                },
                BackgroundColor(CREAM.with_alpha(0.08)),
                BorderColor::all(Color::NONE),
                children![(words(Words::Held(action, column), CREAM), TextLayout::no_wrap())],
            )
        };
        commands.spawn((
            Line(action),
            ChildOf(page),
            Node {
                flex_grow: 1.0,
                max_height: px(HIGHEST_ROW),
                column_gap: px(4),
                padding: UiRect { left: px(4), top: px(2), bottom: px(2), ..default() },
                ..row(0.0)
            },
            children![
                (
                    Node { flex_grow: 1.0, flex_basis: px(0), ..default() },
                    children![words(Words::Name(action), CREAM)]
                ),
                held(Column::Key),
                held(Column::OtherKey),
                held(Column::Pad),
            ],
        ));
    }
    commands.spawn((
        ChildOf(page),
        Node { flex_shrink: 0.0, column_gap: px(8), ..row(THUMB) },
        children![
            (
                Node {
                    flex_grow: 1.0,
                    flex_basis: px(0),
                    padding: UiRect::left(px(4)),
                    ..default()
                },
                children![words(Words::Note, RIPE_PLANTAIN)]
            ),
            (
                Press::FirstControls,
                Node { border: UiRect::all(px(2)), flex_shrink: 0.0, ..button_node(px(BOX)) },
                BackgroundColor(CREAM.with_alpha(0.08)),
                BorderColor::all(Color::NONE),
                children![words(Words::First, CREAM)],
            )
        ],
    ));
}

type OnlyBoxes = (Without<Panel>, Without<Line>);

/// Fits the page to the screen.
pub(super) fn fit(
    window: Single<Ref<Window>, With<PrimaryWindow>>,
    (mut page, mut editor): (ResMut<Page>, ResMut<Editor>),
    (fullscreen, album): (Option<Res<Fullscreen>>, Option<Res<Album>>),
    panel: Single<(&mut Node, &mut Visibility), With<Panel>>,
    mut lines: Query<(&Line, &mut Node), Without<Panel>>,
    mut boxes: Query<(&Press, &mut Node), OnlyBoxes>,
) {
    if !window.is_changed() && !page.is_changed() && !editor.is_changed() {
        return;
    }
    let (mut node, mut seen) = panel.into_inner();
    let shows = page.changes_controls();
    seen.set_if_neq(if shows { Visibility::Inherited } else { Visibility::Hidden });
    if !shows {
        return;
    }
    let whole = fullscreen.as_ref().is_some_and(|wanted| wanted.0);
    let (width, left, right) = width(window.width(), whole);
    let three = has_three(width - left - right);
    page.set_if_neq(Page { wide: width / window.width().max(1.0), ..*page });
    if editor.wide != three {
        editor.wide = three;
    }
    node.width = px(width);
    node.height = px(window.height());
    node.padding =
        UiRect { left: px(left), right: px(right), top: px(PADDING), bottom: px(PADDING) };
    node.justify_content = if whole { JustifyContent::Center } else { JustifyContent::Start };
    for (line, mut node) in &mut lines {
        let offered = album.is_some() || line.0 != Action::Photo;
        let shown = offered && part_of(editor.part, editor.gears).contains(&line.0);
        node.display = if shown { Display::Flex } else { Display::None };
    }
    for (press, mut node) in &mut boxes {
        if let Press::Bind(_, column) = press {
            let shown = three || *column != Column::OtherKey;
            node.display = if shown { Display::Flex } else { Display::None };
            node.width = px(if three { BOX } else { NARROW_BOX });
        }
    }
}

/// Writes the words in the language of the player, and marks the box that is chosen.
pub(super) fn write(
    (page, editor, bindings): (Res<Page>, Res<Editor>, Res<Bindings>),
    spoken: Res<Spoken>,
    mut texts: Query<(&Words, &mut Text)>,
    mut borders: Query<(&Press, &mut BorderColor)>,
) {
    let changed = page.is_changed() || editor.is_changed() || bindings.is_changed();
    if !page.changes_controls() || !(changed || spoken.is_changed()) {
        return;
    }
    let language = spoken.0;
    let name = |french, english| in_language(language, french, english).to_string();
    let chosen = |action, column| editor.action() == Some(action) && editor.column == column;
    for (words, mut text) in &mut texts {
        let now = match *words {
            Words::Part(0) => name("Moto", "Ride"),
            Words::Part(1) => name("Route", "Road"),
            Words::Part(2) => name("À pied", "On foot"),
            Words::Part(_) => name("Écran", "Screen"),
            Words::Back => name("Retour", "Back"),
            Words::Name(action) => action.name(language).into(),
            Words::Held(action, column) if editor.waits && chosen(action, column) => "…".into(),
            Words::Held(action, column) => bindings
                .at(action, column)
                .map_or("–".into(), |held| bindings.name(held, language)),
            Words::Note => editor.note.words(&editor, &bindings, language),
            Words::First => name("Tout remettre", "Reset all"),
        };
        if text.0 != now {
            text.0 = now;
        }
    }
    for (press, mut border) in &mut borders {
        let marked = match *press {
            Press::TurnControls(part) => part == editor.part,
            Press::Bind(action, column) => chosen(action, column),
            Press::FirstControls => editor.action().is_none(),
            _ => continue,
        };
        border.set_if_neq(BorderColor::all(if marked { RIPE_PLANTAIN } else { Color::NONE }));
    }
}
