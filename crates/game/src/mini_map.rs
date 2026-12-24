//! The small map: the streets around the driver, who stays in its middle, and the repair shop. It
//! turns with him. A touch or a key makes it large and stops the ride.
//!
//! It draws the list of streets, and not the scene from above, which would cost a second picture.
//! The police and the bandits never show: this file reads nothing about them.

use std::sync::Arc;

use benskin_sim::{
    known::{Known, Road},
    map::Street,
};
use bevy::{prelude::*, window::PrimaryWindow};

use crate::{
    bike::{self, Bike},
    ground::Town,
    parts::WORKSHOP,
    rides::GoesTo,
    settings::Spoken,
    settings_page::{Page, Press, TEXT_FONT, TITLE_FONT, button_node, in_language, side},
    store::{self, TextStore},
    ui::{BODY, SMALL},
    view::{CHARCOAL, CREAM, RIPE_PLANTAIN},
};

// Sizes are in logical pixels.
/// The small map on most screens.
const SMALL_SIDE: f32 = 100.0;
/// It is never higher than this share of the screen, so that a small phone keeps its street.
const SMALL_SHARE: f32 = 0.26;
const TOP: f32 = 16.0;
const EDGE: f32 = 2.0;
/// How many pixels a metre takes.
const SMALL_SCALE: f32 = 0.3;
const LARGE_SCALE: f32 = 0.72;
const SMALL_ICON: f32 = 22.0;
const LARGE_ICON: f32 = 36.0;
/// The width of a road beside the size of an icon.
const MAIN_WIDTH: f32 = 0.32;
const SHORTCUT_WIDTH: f32 = 0.17;

const LARGEST: Vec2 = Vec2::new(440.0, 350.0);
const LEGEND: Vec2 = Vec2::new(236.0, 256.0);
/// Between the large map and its legend.
const APART: f32 = 12.0;

/// `laterite_dust` in the palette, for a shortcut.
const DUST: Color = Color::srgb_u8(0xc9, 0x8b, 0x5e);

/// The base size of a line, which its scale stretches: a new size would lay the page out again.
/// It is long, or its soft ends would stretch into the street.
const LINE: Vec2 = Vec2::new(200.0, 10.0);

/// The shortcuts that the driver found.
#[derive(Resource, Debug, Default)]
pub struct Found(pub Known);

#[derive(Resource)]
struct Store(Arc<dyn TextStore>);

/// The dark plate under the map.
#[derive(Component)]
struct Plate;
/// The line of the street with this number.
#[derive(Component)]
struct Line(usize);
#[derive(Component)]
struct Shop;
#[derive(Component)]
struct Driver;
/// Where the client on the bike goes.
#[derive(Component)]
struct Destination;
#[derive(Component)]
struct Legend;

/// The words beside the large map.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
enum Says {
    Paused,
    Me,
    Client,
    RepairShop,
    MainRoad,
    Shortcut,
    Resume,
}

impl Says {
    fn words(self, page: &Spoken) -> &'static str {
        let (french, english) = match self {
            Self::Paused => ("En pause", "Paused"),
            Self::Me => ("Moi", "Me"),
            Self::Client => ("Le client va ici", "Client goes here"),
            Self::RepairShop => ("Garage", "Repair shop"),
            Self::MainRoad => ("Grande route", "Main road"),
            Self::Shortcut => ("Raccourci trouvé", "Shortcut found"),
            Self::Resume => ("Reprendre", "Resume"),
        };
        in_language(page.0, french, english)
    }
}

/// Shows the map, and remembers the shortcuts between two starts.
pub struct MiniMapPlugin {
    store: Arc<dyn TextStore>,
}

impl MiniMapPlugin {
    /// The plugin that keeps the shortcuts in `store`.
    pub fn new(store: impl TextStore) -> Self {
        Self { store: Arc::new(store) }
    }
}

impl Plugin for MiniMapPlugin {
    fn build(&self, app: &mut App) {
        let known = self.store.load().map(|text| Known::from_text(&text)).unwrap_or_default();
        app.insert_resource(Found(known))
            .insert_resource(Store(Arc::clone(&self.store)))
            .add_systems(Startup, build)
            .add_systems(Update, (find_shortcuts, (fit, draw).chain(), write));
    }
}

/// The store that this build uses.
#[must_use]
pub fn platform_store() -> impl TextStore {
    #[cfg(target_arch = "wasm32")]
    {
        store::WebStore("benskin.map")
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        store::FileStore::new(store::settings_folder().join("map.txt"))
    }
}

fn find_shortcuts(
    town: Res<Town>,
    bike: Single<&Transform, With<Bike>>,
    store: Res<Store>,
    mut found: ResMut<Found>,
) {
    let at = bike.translation;
    if found.bypass_change_detection().0.ride(&town.0, at.x, at.z)
        && let Err(error) = store.0.save(&found.0.to_text())
    {
        warn!("the shortcuts are not saved: {error}");
    }
}

/// Something in the middle of the map, before it moves.
fn in_the_middle(size: Vec2) -> Node {
    Node {
        position_type: PositionType::Absolute,
        left: percent(50),
        top: percent(50),
        width: px(size.x),
        height: px(size.y),
        margin: UiRect { left: px(-size.x / 2.0), top: px(-size.y / 2.0), ..default() },
        ..default()
    }
}

fn build(mut commands: Commands, assets: Res<AssetServer>, town: Res<Town>) {
    let driver: Handle<Image> = assets.load("icons/map-driver.png");
    let shop: Handle<Image> = assets.load("icons/map-repair-shop.png");
    let destination: Handle<Image> = assets.load("icons/map-destination.png");
    let words = |says, title, color| {
        let (file, size) = if title { (TITLE_FONT, BODY) } else { (TEXT_FONT, SMALL) };
        let font =
            TextFont { font: assets.load(file).into(), font_size: FontSize::Px(size), ..default() };
        (says, Text::default(), font, TextColor(color), TextLayout::no_wrap())
    };

    commands
        .spawn((
            Plate,
            Press::OpenMap,
            Name::new("Map"),
            Node {
                position_type: PositionType::Absolute,
                border: UiRect::all(px(EDGE)),
                border_radius: BorderRadius::all(px(8)),
                overflow: Overflow::clip(),
                ..default()
            },
            BackgroundColor(CHARCOAL.with_alpha(0.97)),
            BorderColor::all(CREAM),
        ))
        .with_children(|plate| {
            // The main roads lie over the shortcuts.
            for number in (0..town.0.streets.len()).rev() {
                let line = in_the_middle(LINE);
                plate.spawn((Line(number), line, BackgroundColor(CREAM), Visibility::Hidden));
            }
            let icon = in_the_middle(Vec2::splat(LARGE_ICON));
            plate.spawn((Shop, icon.clone(), ImageNode::new(shop.clone())));
            let to = ImageNode::new(destination.clone());
            plate.spawn((Destination, icon.clone(), to, Visibility::Hidden));
            plate.spawn((Driver, icon, ImageNode::new(driver.clone())));
        });

    let row = || Node { align_items: AlignItems::Center, column_gap: px(12), ..default() };
    let sample = Node { width: px(26), height: px(26), ..default() };
    let line = |icon_share: f32| Node {
        width: px(26),
        height: px((icon_share * LARGE_ICON * 0.7).round()),
        ..default()
    };
    commands.spawn((
        Legend,
        Name::new("Legend of the map"),
        Node {
            position_type: PositionType::Absolute,
            width: px(LEGEND.x),
            height: px(LEGEND.y),
            flex_direction: FlexDirection::Column,
            justify_content: JustifyContent::SpaceBetween,
            padding: UiRect::axes(px(16), px(10)),
            border_radius: BorderRadius::all(px(8)),
            ..default()
        },
        BackgroundColor(CHARCOAL.with_alpha(0.97)),
        Visibility::Hidden,
        children![
            words(Says::Paused, true, RIPE_PLANTAIN),
            (
                row(),
                children![(sample.clone(), ImageNode::new(driver)), words(Says::Me, false, CREAM)]
            ),
            (
                row(),
                children![
                    (sample.clone(), ImageNode::new(destination)),
                    words(Says::Client, false, CREAM)
                ]
            ),
            (
                row(),
                children![(sample, ImageNode::new(shop)), words(Says::RepairShop, false, CREAM)]
            ),
            (
                row(),
                children![
                    (line(MAIN_WIDTH), BackgroundColor(CREAM)),
                    words(Says::MainRoad, false, CREAM)
                ]
            ),
            (
                row(),
                children![
                    (line(SHORTCUT_WIDTH), BackgroundColor(DUST)),
                    words(Says::Shortcut, false, CREAM)
                ]
            ),
            (
                Press::Close,
                button_node(percent(100)),
                BackgroundColor(RIPE_PLANTAIN),
                children![words(Says::Resume, true, CHARCOAL)],
            ),
        ],
    ));
}

/// Where the map and its legend are on a screen of this size.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Layout {
    map: Rect,
    legend: Vec2,
}

impl Layout {
    fn small(screen: Vec2) -> Self {
        let size = SMALL_SIDE.min(screen.y * SMALL_SHARE);
        let corner = Vec2::new(side(screen.x), TOP);
        Self { map: Rect::from_corners(corner, corner + size), legend: Vec2::ZERO }
    }

    fn large(screen: Vec2) -> Self {
        let edge = side(screen.x);
        let beside = screen.x > screen.y;
        let mut room = screen - 2.0 * Vec2::new(edge, TOP);
        if beside {
            room.x -= LEGEND.x + APART;
        } else {
            room.y -= LEGEND.y + APART;
        }
        let map = Rect::from_corners(Vec2::ZERO, room.min(LARGEST));
        let whole = if beside {
            Vec2::new(map.width() + APART + LEGEND.x, map.height())
        } else {
            Vec2::new(map.width(), map.height() + APART + LEGEND.y)
        };
        let corner = ((screen - whole) / 2.0).round();
        let map = Rect::from_corners(corner, corner + map.size());
        let legend = if beside {
            Vec2::new(map.max.x + APART, map.min.y)
        } else {
            Vec2::new(map.min.x, map.max.y + APART)
        };
        Self { map, legend }
    }
}

type OfLegend = (With<Legend>, Without<Plate>);

/// Fits the map and its legend to the screen, when the map opens or the screen changes.
fn fit(
    page: Res<Page>,
    window: Single<Ref<Window>, With<PrimaryWindow>>,
    plate: Single<(&mut Node, &mut Visibility), With<Plate>>,
    legend: Single<(&mut Node, &mut Visibility), OfLegend>,
) {
    if !page.is_changed() && !window.is_changed() {
        return;
    }
    let large = page.shows_map();
    let seen = |yes| if yes { Visibility::Inherited } else { Visibility::Hidden };
    let layout = if large { Layout::large(window.size()) } else { Layout::small(window.size()) };
    let (mut node, mut visibility) = plate.into_inner();
    visibility.set_if_neq(seen(!page.is_open() && !page.takes_pictures() && !page.asks_first()));
    let map = layout.map;
    (node.left, node.top) = (px(map.min.x), px(map.min.y));
    (node.width, node.height) = (px(map.width()), px(map.height()));
    let (mut node, mut visibility) = legend.into_inner();
    visibility.set_if_neq(seen(large));
    (node.left, node.top) = (px(layout.legend.x), px(layout.legend.y));
}

/// What the driver sees on the map: where he is, where he goes, and how much fits.
#[derive(Debug, Clone, Copy)]
struct View {
    at: Vec2,
    ahead: Vec2,
    scale: f32,
    icon: f32,
    /// From the middle of the map to its edges.
    half: Vec2,
}

impl View {
    /// Where a place is on the map, from its middle. He goes to the top.
    fn place(&self, at: Vec2) -> Vec2 {
        let away = (at - self.at) * self.scale;
        Vec2::new(away.dot(Vec2::new(-self.ahead.y, self.ahead.x)), -away.dot(self.ahead))
    }

    /// The part of a street that is on the map, for a line of this width.
    fn line(&self, street: &Street, width: f32) -> Option<(Vec2, Vec2)> {
        let ends = [street.from, street.to].map(|end| self.place(Vec2::from(end)));
        // The corners of the line stay inside too.
        inside(ends, self.half - width / 2.0)
    }

    /// The same place, or the nearest one on the map when it is outside.
    fn held(&self, at: Vec2) -> Vec2 {
        let half = self.half - self.icon / 2.0;
        self.place(at).clamp(-half, half)
    }
}

/// The part of a line inside a box around zero.
fn inside([from, to]: [Vec2; 2], half: Vec2) -> Option<(Vec2, Vec2)> {
    let along = to - from;
    let (mut start, mut end) = (0.0_f32, 1.0_f32);
    for axis in 0..2 {
        if along[axis].abs() < 1e-6 {
            if from[axis].abs() > half[axis] {
                return None;
            }
            continue;
        }
        let one = (-half[axis] - from[axis]) / along[axis];
        let other = (half[axis] - from[axis]) / along[axis];
        start = start.max(one.min(other));
        end = end.min(one.max(other));
    }
    (start < end).then(|| (from + along * start, from + along * end))
}

/// A line of the interface between two places, from the middle of the map.
fn stretched(from: Vec2, to: Vec2, width: f32) -> UiTransform {
    let (middle, along) = ((from + to) / 2.0, to - from);
    // A little longer than the street, to close the corner with the next one.
    UiTransform {
        translation: Val2::px(middle.x, middle.y),
        scale: Vec2::new(along.length() + width, width) / LINE,
        rotation: Rot2::radians(along.to_angle()),
    }
}

type OnTheMap = (&'static mut UiTransform, &'static mut Visibility, &'static mut BackgroundColor);
type OfIcons = (Or<(With<Shop>, With<Driver>)>, Without<Line>);
type OfDestination = (With<Destination>, Without<Line>, Without<Shop>, Without<Driver>);

/// Moves the streets under the driver.
fn draw(
    (page, town, found): (Res<Page>, Res<Town>, Res<Found>),
    window: Single<&Window, With<PrimaryWindow>>,
    bike: Single<&Transform, With<Bike>>,
    mut lines: Query<(&Line, OnTheMap)>,
    mut icons: Query<(&mut UiTransform, Has<Shop>), OfIcons>,
    destination: Single<(&mut UiTransform, &mut Visibility), OfDestination>,
    clients: Query<&GoesTo>,
) {
    if page.is_open() {
        return;
    }
    let (layout, scale, icon) = if page.shows_map() {
        (Layout::large(window.size()), LARGE_SCALE, LARGE_ICON)
    } else {
        (Layout::small(window.size()), SMALL_SCALE, SMALL_ICON)
    };
    let ahead = bike::heading(&bike).xz().normalize_or(Vec2::NEG_Y);
    let half = layout.map.size() / 2.0 - EDGE;
    let view = View { at: bike.translation.xz(), ahead, scale, icon, half };

    for (line, (mut place, mut visibility, mut color)) in &mut lines {
        let shown = town.0.streets.get(line.0).and_then(|street| {
            let (share, paint) = match found.0.road(street)? {
                Road::Main => (MAIN_WIDTH, CREAM),
                Road::Shortcut => (SHORTCUT_WIDTH, DUST),
            };
            let width = share * icon;
            let (from, to) = view.line(street, width * std::f32::consts::SQRT_2)?;
            Some((stretched(from, to, width), paint))
        });
        let Some((stretched, paint)) = shown else {
            visibility.set_if_neq(Visibility::Hidden);
            continue;
        };
        visibility.set_if_neq(Visibility::Inherited);
        place.set_if_neq(stretched);
        color.set_if_neq(BackgroundColor(paint));
    }
    let icon_at = |at: Vec2| UiTransform {
        translation: Val2::px(at.x, at.y),
        scale: Vec2::splat(icon / LARGE_ICON),
        ..default()
    };
    for (mut place, is_shop) in &mut icons {
        place.set_if_neq(icon_at(if is_shop { view.held(WORKSHOP) } else { Vec2::ZERO }));
    }
    let (mut place, mut visibility) = destination.into_inner();
    let to = clients.iter().next();
    visibility.set_if_neq(if to.is_some() { Visibility::Inherited } else { Visibility::Hidden });
    if let Some(to) = to {
        place.set_if_neq(icon_at(view.held(to.0)));
    }
}

fn write(spoken: Res<Spoken>, mut texts: Query<(&Says, &mut Text)>) {
    if !spoken.is_changed() {
        return;
    }
    for (says, mut text) in &mut texts {
        text.0 = says.words(&spoken).into();
    }
}

#[cfg(test)]
mod tests {
    use benskin_sim::map::Map;

    use super::*;

    /// From the smallest phone to the largest one, held sideways, one held upright, a computer.
    const SCREENS: [Vec2; 5] = [
        Vec2::new(568.0, 320.0),
        Vec2::new(844.0, 390.0),
        Vec2::new(956.0, 440.0),
        Vec2::new(360.0, 740.0),
        Vec2::new(1920.0, 1080.0),
    ];

    fn view(at: Vec2, ahead: Vec2) -> View {
        View { at, ahead, scale: 0.3, icon: SMALL_ICON, half: Vec2::splat(48.0) }
    }

    #[test]
    fn what_is_ahead_is_at_the_top_whichever_way_he_goes() {
        for ahead in [Vec2::NEG_Y, Vec2::Y, Vec2::X, Vec2::new(0.6, 0.8)] {
            let view = view(Vec2::new(10.0, 20.0), ahead);
            let place = view.place(view.at + ahead * 100.0);
            assert!((place - Vec2::new(0.0, -30.0)).length() < 1e-3, "{place}");
        }
    }

    /// `x` goes to the right of a rider who leaves towards `-z`.
    #[test]
    fn what_is_on_his_right_is_on_the_right() {
        let place = view(Vec2::ZERO, Vec2::NEG_Y).place(Vec2::new(100.0, 0.0));
        assert!((place - Vec2::new(30.0, 0.0)).length() < 1e-3, "{place}");
    }

    #[test]
    fn no_street_leaves_the_map() {
        for turn in 0_u8..36 {
            let ahead = Vec2::from_angle(f32::from(turn) * 10_f32.to_radians());
            let view = view(Vec2::new(-60.0, -100.0), ahead);
            let lines = Map::first(1).streets;
            let lines: Vec<_> = lines.iter().filter_map(|it| view.line(it, 7.0)).collect();
            assert!(!lines.is_empty());
            for at in lines.into_iter().flat_map(|(from, to)| [from, to]) {
                assert!(at.abs().max_element() <= 48.0 - 3.5 + 1e-3, "{at}");
            }
        }
    }

    #[test]
    fn a_street_that_is_far_away_does_not_show() {
        assert_eq!(inside([Vec2::new(60.0, -9.0), Vec2::new(60.0, 9.0)], Vec2::splat(48.0)), None);
        assert_eq!(inside([Vec2::new(60.0, 0.0), Vec2::new(90.0, 5.0)], Vec2::splat(48.0)), None);
    }

    #[test]
    fn the_repair_shop_waits_at_the_edge_when_it_is_far() {
        let view = view(Vec2::new(0.0, 250.0), Vec2::NEG_Y);
        let place = view.held(WORKSHOP);
        assert_eq!(place.y, -48.0 + SMALL_ICON / 2.0);
    }

    /// The ticket allows 8% for the marks of the thumbs and the map together.
    #[test]
    fn the_small_map_and_the_marks_cover_less_than_eight_percent() {
        for screen in SCREENS {
            let map = Layout::small(screen).map.size();
            let marks = 2.0 * std::f32::consts::PI * 32.0_f32.powi(2);
            let share = (map.x * map.y + marks) / (screen.x * screen.y);
            assert!(share < 0.08, "{share} of {screen}");
        }
    }

    #[test]
    fn the_large_map_and_its_legend_fit_every_screen() {
        for screen in SCREENS {
            let layout = Layout::large(screen);
            let legend = Rect::from_corners(layout.legend, layout.legend + LEGEND);
            let all = layout.map.union(legend);
            let whole = Rect::from_corners(Vec2::ZERO, screen);
            assert!(whole.contains(all.min) && whole.contains(all.max), "{layout:?} on {screen}");
            assert!(layout.map.intersect(legend).is_empty(), "{layout:?} on {screen}");
            assert!(layout.map.size().min_element() > 200.0, "{layout:?} on {screen}");
        }
    }
}
