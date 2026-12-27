//! Where the rows and the buttons are, on every screen.

use benskin_sim::quality::Platform;
use bevy::{prelude::*, window::PrimaryWindow};

use super::{Corner, Page, Press, SIDE, TEXT_FONT, THUMB, TITLE_FONT, Tab, rows::Row};
use crate::{
    fullscreen::Fullscreen,
    gearbox,
    hud::{Learned, thumbs_need_the_corners},
    look::Device,
    quality::QualityChoice,
    ui::{SMALL, TITLE},
    view::{CHARCOAL, CREAM, RIPE_PLANTAIN},
};

/// The rows grow up to this height on a high screen.
pub(super) const HIGHEST_ROW: f32 = 60.0;
/// A screen too low for rows of this height goes without the row of the full screen.
const LOWEST_ROW: f32 = 43.0;
pub(super) const HEADER: f32 = 48.0;
pub(super) const PADDING: f32 = 6.0;
const WIDTH: f32 = 420.0;
/// How wide the rows become on a page that covers the screen.
const WIDEST: f32 = 640.0;
/// From this width on, the tabs have room for their long names.
const ROOM_FOR_LONG_NAMES: f32 = 500.0;
/// Room for a notch or a rounded corner, on a screen that is wide enough to have one at its side.
const NOTCH: f32 = 60.0;
const WITH_NOTCH: f32 = 700.0;
/// The page and its button lie over the large map and its words.
pub(super) const OVER_THE_MAP: GlobalZIndex = GlobalZIndex(3);

/// The whole page.
#[derive(Component)]
pub(super) struct Panel;

/// The button at the top right that opens the page.
#[derive(Component)]
pub(super) struct Opener;

/// The line of one setting.
#[derive(Component)]
pub(super) struct Line(pub(super) usize);

/// The words that a text of the page shows.
#[derive(Component, Debug, Clone, Copy)]
pub(super) enum Words {
    Tab(Tab),
    Play,
    Label(Row),
    Value(Row),
}

/// A button with words, as high as a thumb needs.
pub(crate) fn button_node(width: Val) -> Node {
    Node {
        width,
        height: px(THUMB),
        align_items: AlignItems::Center,
        justify_content: JustifyContent::Center,
        border_radius: BorderRadius::all(px(8)),
        ..default()
    }
}

pub(super) fn build_page(mut commands: Commands, assets: Res<AssetServer>) {
    let words = |words, title, color| {
        let (font, size) = if title { (TITLE_FONT, TITLE) } else { (TEXT_FONT, SMALL) };
        let font =
            TextFont { font: assets.load(font).into(), font_size: FontSize::Px(size), ..default() };
        (words, Text::default(), font, TextColor(color), TextLayout::no_wrap())
    };
    let centered = Node {
        align_items: AlignItems::Center,
        justify_content: JustifyContent::Center,
        ..default()
    };

    // Three lines, for a menu: the ride does not pause.
    let lines = Node { flex_direction: FlexDirection::Column, row_gap: px(4), ..default() };
    let bar = || {
        let node = Node { width: px(18), height: px(2.5), ..default() };
        (node, BackgroundColor(CREAM))
    };
    commands.spawn((
        Opener,
        Press::Open,
        OVER_THE_MAP,
        Name::new("Settings button"),
        Corner::Settings.button(),
        children![(lines, children![bar(), bar(), bar()])],
    ));

    // A line lies under the part that shows.
    let tab = |tab: Tab| {
        let node = Node {
            padding: UiRect::axes(px(4), px(0)),
            min_width: px(THUMB),
            border: UiRect::bottom(px(3)),
            border_radius: BorderRadius::ZERO,
            ..button_node(auto())
        };
        let line = BorderColor::all(Color::NONE);
        (Press::Turn(tab), node, line, children![words(Words::Tab(tab), false, CREAM)])
    };
    let page = commands
        .spawn((
            Panel,
            OVER_THE_MAP,
            Name::new("Settings page"),
            Node {
                position_type: PositionType::Absolute,
                left: px(0),
                top: px(0),
                flex_direction: FlexDirection::Column,
                ..default()
            },
            BackgroundColor(CHARCOAL.with_alpha(0.97)),
            Visibility::Hidden,
            children![(
                Node {
                    height: px(HEADER),
                    flex_shrink: 0.0,
                    align_items: AlignItems::Center,
                    justify_content: JustifyContent::SpaceBetween,
                    ..default()
                },
                children![
                    (
                        Node { column_gap: px(2), flex_shrink: 0.0, ..default() },
                        children![
                            tab(Tab::Game),
                            tab(Tab::Graphics),
                            tab(Tab::Dashboard),
                            tab(Tab::Sound)
                        ],
                    ),
                    (
                        Press::Close,
                        // On the narrowest phone, the tabs take some of its room.
                        Node { min_width: px(60), ..button_node(px(90)) },
                        BackgroundColor(RIPE_PLANTAIN),
                        children![words(Words::Play, false, CHARCOAL)],
                    )
                ],
            )],
        ))
        .id();
    for (at, row) in Row::ALL.into_iter().enumerate() {
        let arrow = |forward: bool| {
            let sign = Text::new(if forward { "›" } else { "‹" });
            let font = TextFont {
                font: assets.load(TITLE_FONT).into(),
                font_size: FontSize::Px(TITLE),
                ..default()
            };
            (
                Press::Change { row: at, forward },
                Node { width: px(THUMB), height: percent(100), ..centered.clone() },
                children![(sign, font, TextColor(RIPE_PLANTAIN))],
            )
        };
        commands.spawn((
            Line(at),
            ChildOf(page),
            Node {
                flex_grow: 1.0,
                max_height: px(HIGHEST_ROW),
                align_items: AlignItems::Center,
                padding: UiRect::left(px(10)),
                border_radius: BorderRadius::all(px(8)),
                ..default()
            },
            BackgroundColor(Color::NONE),
            children![
                (
                    Node { flex_grow: 1.0, ..default() },
                    children![words(Words::Label(row), false, CREAM)]
                ),
                arrow(false),
                (
                    Node { width: px(130), ..centered.clone() },
                    children![words(Words::Value(row), false, CREAM)]
                ),
                arrow(true),
            ],
        ));
    }
}

/// Room at the side of a screen this wide.
pub(crate) fn side(width: f32) -> f32 {
    if width >= WITH_NOTCH { NOTCH } else { SIDE }
}

/// Width of the page on a screen this wide, and the room on its left and on its right.
pub(super) fn page_width(screen: f32, whole: bool) -> (f32, f32, f32) {
    page_width_of(WIDTH, screen, whole)
}

/// The same, for a page whose rows are `rail` wide beside the street.
pub(super) fn page_width_of(rail: f32, screen: f32, whole: bool) -> (f32, f32, f32) {
    if whole {
        let beside = side(screen).max((screen - WIDEST) / 2.0);
        (screen, beside, beside)
    } else {
        ((side(screen) + rail + PADDING).min(screen), side(screen), PADDING)
    }
}

/// How many rows the dashboard of a high screen has, without the names of the towns.
const MOST_ROWS: f32 = 7.0;

/// Whether a screen this high has room for every row.
pub(super) fn fits_every_row(height: f32) -> bool {
    has_room_for(MOST_ROWS, height)
}

/// Whether the dashboard has room for the names of the towns too.
pub(super) fn fits_town_names(height: f32) -> bool {
    has_room_for(MOST_ROWS + 1.0, height)
}

fn has_room_for(rows: f32, height: f32) -> bool {
    height >= HEADER + 2.0 * PADDING + LOWEST_ROW * rows
}

type OnlyLines = Without<Panel>;

/// Fits the page and the button to the screen: a rail, or the whole of it.
pub(super) fn fit(
    window: Single<Ref<Window>, With<PrimaryWindow>>,
    mut page: ResMut<Page>,
    (fullscreen, quality): (Option<Res<Fullscreen>>, Option<Res<QualityChoice>>),
    hands: (Option<Res<Device>>, Option<Res<Learned>>),
    mut panel: Single<&mut Node, With<Panel>>,
    mut lines: Query<(&Line, &mut Node), OnlyLines>,
) {
    if !window.is_changed() && !page.is_changed() {
        return;
    }
    let whole = fullscreen.as_ref().is_some_and(|wanted| wanted.0);
    let every_row = fits_every_row(window.height());
    let mut next = *page;
    next.high = every_row;
    next.highest = fits_town_names(window.height());
    next.fullscreen = fullscreen.is_some() && every_row;
    next.gears = gearbox::OFFERED && every_row;
    let platform = quality.map_or(Platform::of_this_build(), |choice| choice.platform);
    next.sharpness = platform == Platform::Computer && every_row;
    next.places_the_map = every_row
        && !matches!(hands, (Some(device), Some(learned)) if thumbs_need_the_corners(*device, *learned));
    if !next.has(Row::ALL[next.chosen]) {
        next.turn_to(next.tab);
    }
    for (line, mut node) in &mut lines {
        node.display = if next.has(Row::ALL[line.0]) { Display::Flex } else { Display::None };
    }
    let (width, left, right) = page_width(window.width(), whole);
    next.narrow = width - left - right < ROOM_FOR_LONG_NAMES;
    if !next.changes_controls() && !next.shows_overview() {
        next.wide = width / window.width().max(1.0);
    }
    page.set_if_neq(next);
    panel.width = px(width);
    panel.height = px(window.height());
    panel.padding =
        UiRect { left: px(left), right: px(right), top: px(PADDING), bottom: px(PADDING) };
    // The rows of a screen that is higher than they need stay together, in its middle.
    panel.justify_content = if whole { JustifyContent::Center } else { JustifyContent::Start };
}
