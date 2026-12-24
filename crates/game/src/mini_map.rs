//! The map of the driver. The small one lies over the street, turns with him, and keeps him in its
//! middle. A touch, a click or a key opens it [over the whole screen](large) and stops the ride.
//!
//! It is [a drawing](paper) of the streets and the houses, and not the scene from above, which would
//! cost a second picture. The police and the bandits never show: this file reads nothing about them.

mod large;
mod paper;
mod signs;

use std::sync::Arc;

use avian3d::prelude::LinearVelocity;
use benskin_sim::known::Known;
use bevy::{asset::embedded_asset, prelude::*, window::PrimaryWindow};

pub use self::large::Tool;
use self::{
    large::Large,
    paper::{Look, Paper},
    signs::Sign,
};
use crate::{
    bike::Bike,
    dashboard::{Dashboard, MapPlace, Size},
    ground::Town,
    hud::{Learned, thumbs_need_the_corners},
    look::Device,
    on_foot::Player,
    rides::GoesTo,
    settings::Spoken,
    settings_page::{Page, Press, TEXT_FONT, TITLE_FONT, button_node, in_language, side},
    store::{self, TextStore},
    ui::{BODY, PLATE, SMALL},
    view::{CHARCOAL, CREAM, RIPE_PLANTAIN},
};

// Sizes are in logical pixels.
/// The small map on most screens: it is a circle, this wide.
const SMALL_SIDE: f32 = 112.0;
/// It is never higher than this share of the screen, so that a small phone keeps its street.
const SMALL_SHARE: f32 = 0.29;
const TOP: f32 = 16.0;
const EDGE: f32 = 2.0;
/// How many pixels a metre takes on the small map.
const SMALL_SCALE: f32 = 0.5;
const SMALL_ICON: f32 = 22.0;
const LARGE_ICON: f32 = 36.0;
/// Two signs keep this much of their size between their middles.
const APART: f32 = 1.2;
/// Room for the name of a street, and between it and the ends of the street.
const NAME: Vec2 = Vec2::new(260.0, 28.0);
/// The width of one letter of a name, on average.
const LETTER: f32 = 9.5;

/// The names show on a map larger than this, in pixels for each metre.
const NAMES_FROM: f32 = 0.8;

/// `cloth_blue` in the palette, lighter: a road that the driver rode. `paper.wesl` has it too.
const BLUE: Color = Color::srgb_u8(0x5b, 0x8f, 0xd6);

/// The driver keeps this many visited places on the screen at most.
const MOST_VISITED: usize = 48;
/// A driver who stops this near a shop, a bar or a bank was there, in metres.
const AT_THE_DOOR: f32 = 12.0;
/// A client who gets off within this distance is where he wanted to go, in metres.
const WITH_CLIENT: f32 = 16.0;
/// A bike slower than this stops, in metres per second. The client gets off a little later.
const STOPS: f32 = 1.0;
/// The game writes the ridden roads no more often than this, in seconds.
const SAVES_EVERY: f32 = 3.0;

/// Where the small map lies on the screen, for whatever must stay beside it.
#[derive(Resource, Debug, Clone, Copy, Default, PartialEq)]
pub(crate) struct SmallMapArea(pub Rect);

/// What the driver found, and the point that the player picked.
#[derive(Resource, Debug, Default)]
pub struct Found(pub Known);

#[derive(Resource)]
struct Store(Arc<dyn TextStore>);

/// The map, small or over the whole screen.
#[derive(Component)]
struct Plate;
/// What lies over the map only when it covers the screen.
#[derive(Component)]
struct Over;
/// A part of the screen on top of the large map, where a finger does not touch the map.
#[derive(Component)]
struct OnTop;
/// The cross in the middle, for a player without a pointer.
#[derive(Component)]
struct Aim;
/// The name of the street with this number.
#[derive(Component)]
struct StreetName(usize);

/// The words on the large map.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
enum Says {
    Paused,
    Help,
    Me,
    Client,
    Picked,
    Visited,
    RepairShop,
    Counter,
    Shop,
    Bar,
    Bank,
    Ridden,
    Resume,
}

impl Says {
    fn words(self, page: &Spoken) -> &'static str {
        let (french, english) = match self {
            Self::Paused => ("En pause", "Paused"),
            Self::Help => ("Touche la carte pour choisir un point", "Tap the map to pick a point"),
            Self::Me => ("Moi", "Me"),
            Self::Client => ("Le client va ici", "Client goes here"),
            Self::Picked => ("Mon point", "My point"),
            Self::Visited => ("Déjà visité", "Visited"),
            Self::RepairShop => ("Garage", "Repair shop"),
            Self::Counter => ("Kiosque", "Kiosk"),
            Self::Shop => ("Boutique", "Shop"),
            Self::Bar => ("Bar", "Bar"),
            Self::Bank => ("Banque", "Bank"),
            Self::Ridden => ("Route déjà prise", "Ridden road"),
            Self::Resume => ("Reprendre", "Resume"),
        };
        in_language(page.0, french, english)
    }
}

/// Shows the map, and remembers between two starts what the driver found.
pub struct MiniMapPlugin {
    store: Arc<dyn TextStore>,
}

impl MiniMapPlugin {
    /// The plugin that keeps what the driver found in `store`.
    pub fn new(store: impl TextStore) -> Self {
        Self { store: Arc::new(store) }
    }
}

impl Plugin for MiniMapPlugin {
    fn build(&self, app: &mut App) {
        embedded_asset!(app, "mini_map/paper.wesl");
        let known = self.store.load().map(|text| Known::from_text(&text)).unwrap_or_default();
        app.add_plugins(UiMaterialPlugin::<Paper>::default())
            .insert_resource(Found(known))
            .init_resource::<SmallMapArea>()
            .init_resource::<Large>()
            .insert_resource(Store(Arc::clone(&self.store)))
            .add_systems(Startup, (build, build_over))
            .add_systems(
                Update,
                ((learn, large::steer, draw_again, (fit, draw)).chain(), save, write),
            );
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

/// Learns where the driver is, and where he stops.
fn learn(
    town: Res<Town>,
    (player, speed): (Player, Single<&LinearVelocity, With<Bike>>),
    clients: Query<&GoesTo>,
    signs: Query<&Sign>,
    mut found: ResMut<Found>,
    mut stopped: Local<bool>,
) {
    let at = player.place().translation.xz();
    let known = &mut found.bypass_change_detection().0;
    let mut new = known.ride(&town.0, at.x, at.y);
    let stops = speed.length() < STOPS;
    if stops && !std::mem::replace(&mut *stopped, stops) {
        let client = clients.iter().map(|to| to.0).find(|to| to.distance(at) < WITH_CLIENT);
        let doors: Vec<_> = signs
            .iter()
            .filter_map(|sign| match sign {
                Sign::Trade { at, .. } => Some(*at),
                _ => None,
            })
            .collect();
        if let Some(place) = client.or_else(|| signs::visited(&doors, at, AT_THE_DOOR)) {
            new |= known.visit(place.into());
        }
    }
    *stopped = stops;
    if new {
        found.set_changed();
    }
}

/// What the game writes at once: how many shortcuts and places he found, and the picked point.
type Rare = (usize, usize, Option<(f32, f32)>);

/// Writes what the driver found: a road that he only rides, not at every metre.
fn save(
    time: Res<Time<Real>>,
    store: Res<Store>,
    found: Res<Found>,
    mut last: Local<Option<f32>>,
    (mut waits, mut kept): (Local<bool>, Local<Rare>),
) {
    let known = &found.0;
    let rare = (known.shortcuts(), known.visited().len(), known.picked());
    let at_once = std::mem::replace(&mut *kept, rare) != rare;
    *waits |= found.is_changed() && !found.is_added();
    let now = time.elapsed_secs();
    if !*waits || !at_once && last.is_some_and(|last| now - last < SAVES_EVERY) {
        return;
    }
    (*waits, *last) = (false, Some(now));
    if let Err(error) = store.0.save(&found.0.to_text()) {
        warn!("the map is not saved: {error}");
    }
}

/// Draws the ridden roads again, and the whole map when it has one more shortcut.
fn draw_again(
    (town, found): (Res<Town>, Res<Found>),
    map: Single<&MaterialNode<Paper>>,
    mut papers: ResMut<Assets<Paper>>,
    mut images: ResMut<Assets<Image>>,
    mut drawn: Local<Option<(usize, usize)>>,
) {
    let now = (found.0.shortcuts(), found.0.ridden().len());
    let Some(before) = drawn.replace(now) else { return };
    if before == now {
        return;
    }
    let Some(mut paper) = papers.get_mut(&map.0) else { return };
    paper.ridden = images.add(paper::ridden(&town.0, &found.0));
    if before.0 != now.0 {
        paper.sheet = images.add(paper::draw(&town.0, &found.0));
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
        align_items: AlignItems::Center,
        justify_content: JustifyContent::Center,
        ..default()
    }
}

fn font(assets: &AssetServer, title: bool) -> TextFont {
    let (file, size) = if title { (TITLE_FONT, BODY) } else { (TEXT_FONT, SMALL) };
    TextFont { font: assets.load(file).into(), font_size: FontSize::Px(size), ..default() }
}

fn build(
    mut commands: Commands,
    assets: Res<AssetServer>,
    (town, found): (Res<Town>, Res<Found>),
    mut papers: ResMut<Assets<Paper>>,
    mut images: ResMut<Assets<Image>>,
) {
    let area = paper::area(&town.0);
    let look = Look { low: area.low.into(), size: area.size().into(), ..default() };
    let paper = papers.add(Paper {
        look,
        sheet: images.add(paper::draw(&town.0, &found.0)),
        ridden: images.add(paper::ridden(&town.0, &found.0)),
    });
    commands
        .spawn((
            Plate,
            Press::OpenMap,
            // The large map covers every other plate, and its own words cover it.
            GlobalZIndex(1),
            Name::new("Map"),
            Node { position_type: PositionType::Absolute, overflow: Overflow::clip(), ..default() },
            BackgroundColor(CHARCOAL),
            BorderColor::all(CREAM),
        ))
        .with_children(|plate| {
            let whole = Node { width: percent(100), height: percent(100), ..default() };
            plate.spawn((MaterialNode(paper), whole));
            for (number, street) in town.0.streets.iter().enumerate() {
                let Some(name) = street.name else { continue };
                let text = (Text::new(name), font(&assets, false), TextColor(CREAM));
                let around = Node {
                    padding: UiRect::axes(px(5), px(0)),
                    border_radius: BorderRadius::all(px(4)),
                    ..default()
                };
                plate.spawn((
                    StreetName(number),
                    in_the_middle(NAME),
                    Visibility::Hidden,
                    children![(
                        around,
                        BackgroundColor(CHARCOAL.with_alpha(0.8)),
                        children![(text, TextLayout::no_wrap())]
                    )],
                ));
            }
            let signs = signs::trades(&town.0)
                .into_iter()
                .chain((0..MOST_VISITED).map(Sign::Visited))
                .chain([Sign::Counter, Sign::RepairShop, Sign::Destination, Sign::Picked])
                .chain([Sign::Driver]);
            for sign in signs {
                let icon = ImageNode::new(assets.load(sign.icon()));
                plate.spawn((
                    sign,
                    in_the_middle(Vec2::splat(LARGE_ICON)),
                    icon,
                    Visibility::Hidden,
                ));
            }
        });
}

/// Builds the words and the buttons on top of the large map.
fn build_over(mut commands: Commands, assets: Res<AssetServer>) {
    let words =
        |says, title, color| (says, Text::default(), font(&assets, title), TextColor(color));
    let dark = || BackgroundColor(CHARCOAL.with_alpha(PLATE));
    let rounded = || BorderRadius::all(px(8));
    let tool = |tool: Tool| {
        let node = Node { border: UiRect::all(px(1)), ..button_node(px(44)) };
        (tool, OnTop, node, dark(), BorderColor::all(CREAM))
    };
    let sign = |text| (Text::new(text), font(&assets, true), TextColor(CREAM));
    let me = ImageNode::new(assets.load(Sign::Driver.icon()));
    let icon = || Node { width: px(26), height: px(26), ..default() };

    let mut over = commands.spawn((
        Over,
        GlobalZIndex(2),
        Name::new("On the large map"),
        Node {
            position_type: PositionType::Absolute,
            width: percent(100),
            height: percent(100),
            flex_direction: FlexDirection::Column,
            justify_content: JustifyContent::SpaceBetween,
            ..default()
        },
        Visibility::Hidden,
    ));
    over.with_children(|over| {
        over.spawn((
            Node { align_items: AlignItems::Start, column_gap: px(8), ..default() },
            children![
                (
                    OnTop,
                    Node {
                        flex_direction: FlexDirection::Column,
                        flex_shrink: 1.0,
                        padding: UiRect::axes(px(12), px(4)),
                        border_radius: rounded(),
                        ..default()
                    },
                    dark(),
                    children![
                        (words(Says::Paused, true, RIPE_PLANTAIN), TextLayout::no_wrap()),
                        words(Says::Help, false, CREAM)
                    ],
                ),
                Node { flex_grow: 1.0, ..default() },
                (
                    Node {
                        flex_direction: FlexDirection::Column,
                        align_items: AlignItems::End,
                        row_gap: px(8),
                        flex_shrink: 0.0,
                        ..default()
                    },
                    children![
                        (
                            Press::Close,
                            OnTop,
                            Node {
                                // The button of the settings is beside it.
                                margin: UiRect::right(px(52)),
                                ..button_node(px(130))
                            },
                            BackgroundColor(RIPE_PLANTAIN),
                            children![(words(Says::Resume, true, CHARCOAL), TextLayout::no_wrap())],
                        ),
                        (tool(Tool::Closer), children![sign("+")]),
                        (tool(Tool::Farther), children![sign("–")]),
                        (tool(Tool::ToMe), children![(icon(), me)]),
                    ],
                )
            ],
        ));
        over.spawn((
            OnTop,
            Name::new("Legend of the map"),
            Node {
                flex_wrap: FlexWrap::Wrap,
                align_self: AlignSelf::Start,
                column_gap: px(16),
                padding: UiRect::axes(px(12), px(6)),
                border_radius: rounded(),
                ..default()
            },
            dark(),
        ))
        .with_children(|legend| {
            use signs::Trade::{Bank, Bar, Shop};
            let trade = |kind| Sign::Trade { kind, at: Vec2::ZERO, free: 0.0 };
            for (says, sign) in [
                (Says::Me, Sign::Driver),
                (Says::Client, Sign::Destination),
                (Says::Picked, Sign::Picked),
                (Says::Visited, Sign::Visited(0)),
                (Says::RepairShop, Sign::RepairShop),
                (Says::Counter, Sign::Counter),
                (Says::Shop, trade(Shop)),
                (Says::Bar, trade(Bar)),
                (Says::Bank, trade(Bank)),
            ] {
                let image = ImageNode::new(assets.load(sign.icon()));
                legend.spawn((
                    Node { align_items: AlignItems::Center, column_gap: px(6), ..default() },
                    children![(icon(), image), (words(says, false, CREAM), TextLayout::no_wrap())],
                ));
            }
            let line = Node { width: px(26), height: px(8), ..default() };
            legend.spawn((
                Node { align_items: AlignItems::Center, column_gap: px(6), ..default() },
                children![
                    (line, BackgroundColor(BLUE)),
                    (words(Says::Ridden, false, CREAM), TextLayout::no_wrap())
                ],
            ));
        });
        for size in [Vec2::new(26.0, 3.0), Vec2::new(3.0, 26.0)] {
            over.spawn((Aim, in_the_middle(size), BackgroundColor(CREAM), Visibility::Hidden));
        }
    });
}

/// Where the small map is on a screen of this size: at this place, or where the thumbs leave room for it.
fn small_map(screen: Vec2, place: Option<MapPlace>, size: Size) -> Rect {
    let size = SMALL_SIDE.min(screen.y * SMALL_SHARE) * size.share();
    // A computer has no notch at the side.
    let (left, top) = (TOP, TOP);
    let (right, bottom) = (screen.x - TOP - size, screen.y - TOP - size);
    let corner = match place {
        None => Vec2::new(side(screen.x), TOP),
        Some(MapPlace::BottomLeft) => Vec2::new(left, bottom),
        Some(MapPlace::BottomRight) => Vec2::new(right, bottom),
        Some(MapPlace::TopLeft) => Vec2::new(left, top),
    };
    Rect::from_corners(corner, corner + size)
}

type OfOver = (With<Over>, Without<Plate>);

/// Fits the map to the screen, when it opens or moves, or the screen changes.
fn fit(
    page: Res<Page>,
    (device, learned): (Res<Device>, Res<Learned>),
    dashboard: Res<Dashboard>,
    mut area: ResMut<SmallMapArea>,
    window: Single<Ref<Window>, With<PrimaryWindow>>,
    plate: Single<(&mut Node, &mut Visibility), With<Plate>>,
    over: Single<(&mut Node, &mut Visibility), OfOver>,
) {
    let moved = device.is_changed() || learned.is_changed() || dashboard.is_changed();
    if !page.is_changed() && !window.is_changed() && !moved {
        return;
    }
    let place = (!thumbs_need_the_corners(*device, *learned)).then_some(dashboard.map_place);
    let large = page.shows_map();
    let seen = |yes| if yes { Visibility::Inherited } else { Visibility::Hidden };
    let screen = window.size();
    // While the player changes the dashboard, the map lies beside the page.
    let previews = page.previews();
    let left = if previews { page.covers() * screen.x } else { 0.0 };
    let beside = screen - Vec2::X * left;
    let mut small = small_map(beside, place, dashboard.map_size);
    small = Rect::from_corners(small.min + Vec2::X * left, small.max + Vec2::X * left);
    // A map that is hidden leaves its place to the others.
    area.set_if_neq(SmallMapArea(if dashboard.map { small } else { Rect::default() }));
    let (mut node, mut visibility) = plate.into_inner();
    visibility.set_if_neq(seen(
        large
            || (dashboard.map
                && (previews || !page.is_open())
                && !page.asks_first()
                && !page.shows_counter()
                && !page.takes_pictures()),
    ));
    let map = if large { Rect::from_corners(Vec2::ZERO, screen) } else { small };
    (node.left, node.top) = (px(map.min.x), px(map.min.y));
    (node.width, node.height) = (px(map.width()), px(map.height()));
    node.border = UiRect::all(px(if large { 0.0 } else { EDGE }));
    node.border_radius = if large { BorderRadius::ZERO } else { BorderRadius::MAX };
    let (mut node, mut visibility) = over.into_inner();
    visibility.set_if_neq(seen(large));
    node.padding = UiRect::axes(px(side(screen.x)), px(12));
}

/// What a map shows: the place in its middle, what is at its top, and how much fits.
#[derive(Debug, Clone, Copy)]
struct View {
    at: Vec2,
    ahead: Vec2,
    scale: f32,
    /// From the middle of the map to its edges.
    half: Vec2,
    /// Whether the map is a circle, and has no corners.
    round: bool,
}

impl View {
    /// To the right on the map.
    fn right(&self) -> Vec2 {
        Vec2::new(-self.ahead.y, self.ahead.x)
    }

    /// Where a place is on the map, from its middle.
    fn place(&self, at: Vec2) -> Vec2 {
        let away = (at - self.at) * self.scale;
        Vec2::new(away.dot(self.right()), -away.dot(self.ahead))
    }

    /// The same place, or the nearest one on the map when a sign of this size would leave it.
    fn held(&self, at: Vec2, size: f32) -> Vec2 {
        let half = (self.half - size / 2.0).max(Vec2::ZERO);
        let place = self.place(at);
        if self.round { place.clamp_length_max(half.x) } else { place.clamp(-half, half) }
    }

    /// Whether a sign of this size is on the map: all of it on a round one, which cannot cut it
    /// at its edge, and a part of it on any other.
    fn shows(&self, at: Vec2, size: f32) -> bool {
        let place = self.place(at);
        if self.round {
            place.length() <= self.half.x - size / 2.0
        } else {
            place.abs().cmple(self.half + size / 2.0).all()
        }
    }

    /// The part of the drawing that shows.
    fn look(&self, drawing: Look) -> Look {
        let metres = 2.0 * self.half / self.scale;
        Look {
            at: self.at,
            across: self.right() * metres.x,
            down: -self.ahead * metres.y,
            round: f32::from(self.round),
            ..drawing
        }
    }
}

type OnTheMap = (&'static mut UiTransform, &'static mut Visibility);
type OfNames = (Without<Sign>, Without<Aim>);
/// Where the streets meet, once a name needs it.
type Crossings = Option<Vec<(f32, f32)>>;

/// Moves the map under the driver, and the signs with it.
fn draw(
    (page, town, found, dashboard): (Res<Page>, Res<Town>, Res<Found>, Res<Dashboard>),
    (large, window): (Res<Large>, Single<&Window, With<PrimaryWindow>>),
    (player, clients): (Player, Query<&GoesTo>),
    (map, mut papers): (Single<&MaterialNode<Paper>>, ResMut<Assets<Paper>>),
    mut signs: Query<(&Sign, OnTheMap)>,
    (mut names, mut crossings): (Query<(&StreetName, OnTheMap), OfNames>, Local<Crossings>),
    mut aim: Query<&mut Visibility, (With<Aim>, Without<Sign>)>,
) {
    let whole = page.shows_map();
    if page.is_open() && !page.previews()
        || page.asks_first()
        || page.shows_counter()
        || page.takes_pictures()
        || !(whole || dashboard.map)
    {
        return;
    }
    let ahead = player.ahead();
    let driver = player.place().translation.xz();
    let (view, icon) = if whole {
        let half = window.size() / 2.0;
        let view =
            View { at: large.at, ahead: Vec2::NEG_Y, scale: large.scale, half, round: false };
        (view, LARGE_ICON)
    } else {
        // A larger map shows the same places, larger.
        let size = dashboard.map_size;
        let half = small_map(window.size(), None, size).size() / 2.0 - EDGE;
        let scale = SMALL_SCALE * size.share();
        (View { at: driver, ahead, scale, half, round: true }, SMALL_ICON * size.share())
    };
    if let Some(look) = papers.get(&map.0).map(|paper| paper.look)
        && look != view.look(look)
        && let Some(mut paper) = papers.get_mut(&map.0)
    {
        paper.look = view.look(look);
    }

    let seen = |yes| if yes { Visibility::Inherited } else { Visibility::Hidden };
    let visited: Vec<Vec2> = found.0.visited().map(Vec2::from).collect();
    let nearest = nearest(visited, view.at);
    for (sign, (mut place, mut visibility)) in &mut signs {
        let size = icon * sign.share();
        let at = match *sign {
            Sign::Trade { at, free, .. } => (free * view.scale > size * APART).then_some(at),
            Sign::Visited(number) => nearest.get(number).copied(),
            Sign::Counter => Some(crate::purse::KIOSK),
            Sign::RepairShop => Some(crate::parts::WORKSHOP),
            Sign::Destination => clients.iter().next().map(|to| to.0),
            Sign::Picked => found.0.picked().map(Vec2::from),
            Sign::Driver => Some(driver),
        };
        let at = at.filter(|at| sign.waits_at_the_edge() || view.shows(*at, size));
        visibility.set_if_neq(seen(at.is_some()));
        let Some(at) = at else { continue };
        let mut middle =
            if sign.waits_at_the_edge() { view.held(at, size) } else { view.place(at) };
        if matches!(sign, Sign::Visited(_)) {
            // Beside the sign of the place, and not over it.
            middle += icon * 0.25;
        }
        let turn = match sign {
            Sign::Driver => Vec2::NEG_Y.angle_to(view.place(view.at + ahead)),
            _ => 0.0,
        };
        place.set_if_neq(UiTransform {
            translation: Val2::px(middle.x, middle.y),
            scale: Vec2::splat(size / LARGE_ICON),
            rotation: Rot2::radians(turn),
        });
    }
    for (StreetName(number), (mut place, mut visibility)) in &mut names {
        let street = town.0.streets.get(*number).filter(|street| {
            // A small map has no room for names, nor has a road seen from far.
            whole && view.scale > NAMES_FROM && found.0.road(street).is_some()
        });
        let at = street.and_then(|street| {
            let ends = [street.from, street.to].map(|end| view.place(Vec2::from(end)));
            let crossings = crossings.get_or_insert_with(|| town.0.crossings()).iter();
            let crossings = crossings.filter(|at| street.passes(**at)).copied().map(Vec2::from);
            let busy: Vec<Vec2> = crossings.chain([driver]).map(|at| view.place(at)).collect();
            let letters = street.name?.chars().count() as f32;
            // The plates at the top and at the bottom would hide a name there.
            let clear = view.half * Vec2::new(1.0, 0.75);
            name_place(inside(ends, clear)?, letters * LETTER + NAME.y, &busy)
        });
        visibility.set_if_neq(seen(at.is_some()));
        let (Some(at), Some(street)) = (at, street) else { continue };
        let turn = upright(Vec2::from(street.ahead()));
        place.set_if_neq(UiTransform {
            translation: Val2::px(at.x, at.y),
            rotation: Rot2::radians(turn),
            ..default()
        });
    }
    for mut visibility in &mut aim {
        visibility.set_if_neq(seen(whole && large.aims));
    }
}

/// How far to turn words so that they follow a road, and nobody reads them upside down.
fn upright(along: Vec2) -> f32 {
    let along = if along.x > 1e-3 || along.x > -1e-3 && along.y < 0.0 { along } else { -along };
    along.to_angle()
}

/// Where the name of a street has room on the part of the street that shows: clear of what is
/// busy, when it can be.
fn name_place((from, to): (Vec2, Vec2), room: f32, busy: &[Vec2]) -> Option<Vec2> {
    let length = from.distance(to);
    // On a short piece, the name would hide the whole street.
    if length < room * 1.25 {
        return None;
    }
    let edge = room / 2.0 / length;
    let shares = [0.25, 0.7, 0.4, 0.55, 0.85, 0.15].map(|share: f32| share.clamp(edge, 1.0 - edge));
    let mut places = shares.into_iter().map(|share| from.lerp(to, share));
    let first = places.clone().next();
    places.find(|at| busy.iter().all(|busy| busy.distance(*at) > room / 2.0)).or(first)
}

/// The visited places that show: the nearest ones when there are too many.
fn nearest(mut places: Vec<Vec2>, at: Vec2) -> Vec<Vec2> {
    if places.len() > MOST_VISITED {
        places.sort_by(|a, b| a.distance(at).total_cmp(&b.distance(at)));
        places.truncate(MOST_VISITED);
    }
    places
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
    use super::*;
    use crate::parts::WORKSHOP;

    /// From the smallest phone to the largest one, held sideways, one held upright, a computer.
    const SCREENS: [Vec2; 5] = [
        Vec2::new(568.0, 320.0),
        Vec2::new(844.0, 390.0),
        Vec2::new(956.0, 440.0),
        Vec2::new(360.0, 740.0),
        Vec2::new(1920.0, 1080.0),
    ];

    fn view(at: Vec2, ahead: Vec2) -> View {
        View { at, ahead, scale: 0.3, half: Vec2::splat(48.0), round: true }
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

    /// What `paper.wesl` does with the numbers it gets.
    #[test]
    fn the_drawing_and_the_signs_agree_on_every_place() {
        for turn in 0_u8..36 {
            let ahead = Vec2::from_angle(f32::from(turn) * 10_f32.to_radians());
            let view = view(Vec2::new(-60.0, -100.0), ahead);
            let look = view.look(Look::default());
            for share in [Vec2::ZERO, Vec2::new(0.4, -0.2), Vec2::new(-0.5, 0.5)] {
                let place = look.at + look.across * share.x + look.down * share.y;
                let sign = view.place(place);
                assert!(sign.distance(share * 2.0 * view.half) < 1e-2, "{sign} {share}");
            }
        }
    }

    #[test]
    fn a_street_that_is_far_away_does_not_show() {
        assert_eq!(inside([Vec2::new(60.0, -9.0), Vec2::new(60.0, 9.0)], Vec2::splat(48.0)), None);
        assert_eq!(inside([Vec2::new(60.0, 0.0), Vec2::new(90.0, 5.0)], Vec2::splat(48.0)), None);
    }

    #[test]
    fn the_name_of_a_street_stays_clear_of_its_crossings() {
        let street = (Vec2::new(0.0, 300.0), Vec2::new(0.0, -300.0));
        let clear = name_place(street, 150.0, &[]);
        assert_eq!(clear, Some(Vec2::new(0.0, 150.0)));
        let moved = name_place(street, 150.0, &[Vec2::new(0.0, 140.0)]);
        assert!(moved.is_some_and(|at| at.y < 0.0), "{moved:?}");
        assert_eq!(name_place((Vec2::ZERO, Vec2::X * 180.0), 150.0, &[]), None);
    }

    #[test]
    fn a_name_follows_its_road_and_is_never_upside_down() {
        for turn in 0_u8..36 {
            let road = Vec2::from_angle(f32::from(turn) * 10_f32.to_radians());
            let words = Vec2::from_angle(upright(road));
            assert!(words.perp_dot(road).abs() < 1e-3, "{road} {words}");
            assert!(words.x > -1e-3, "{road} {words}");
        }
        for road in [Vec2::Y, Vec2::NEG_Y] {
            assert_eq!(upright(road), -std::f32::consts::FRAC_PI_2);
        }
    }

    #[test]
    fn the_repair_shop_waits_at_the_edge_when_it_is_far() {
        let view = view(Vec2::new(0.0, 250.0), Vec2::NEG_Y);
        let place = view.held(WORKSHOP, SMALL_ICON);
        assert!((place.length() - (48.0 - SMALL_ICON / 2.0)).abs() < 1e-3, "{place}");
        assert!(place.y < 0.0, "ahead of him");
    }

    #[test]
    fn no_sign_reaches_over_the_edge_of_the_round_map() {
        let view = view(Vec2::ZERO, Vec2::NEG_Y);
        let corner = Vec2::new(130.0, 130.0);
        assert!(view.place(corner).max_element() < 48.0, "a square map would show it");
        assert!(!view.shows(corner, SMALL_ICON));
        assert!(view.shows(corner / 2.0, SMALL_ICON));
        assert!(view.held(corner, SMALL_ICON).length() <= 48.0 - SMALL_ICON / 2.0 + 1e-3);
    }

    /// The ticket allows 8% for the marks of the thumbs and the map together.
    #[test]
    fn the_small_map_and_the_marks_cover_less_than_eight_percent() {
        for screen in SCREENS {
            let map = small_map(screen, None, Size::default()).size();
            let marks = 2.0 * std::f32::consts::PI * 32.0_f32.powi(2);
            let share =
                (std::f32::consts::FRAC_PI_4 * map.x * map.y + marks) / (screen.x * screen.y);
            assert!(share < 0.08, "{share} of {screen}");
        }
    }

    #[test]
    fn the_small_map_is_on_the_screen_at_every_place() {
        for screen in SCREENS {
            use MapPlace::{BottomLeft, BottomRight, TopLeft};
            for place in [None, Some(BottomLeft), Some(BottomRight), Some(TopLeft)] {
                let map = small_map(screen, place, Size::LARGEST);
                let whole = Rect::from_corners(Vec2::ZERO, screen).inflate(-10.0);
                assert!(whole.contains(map.min) && whole.contains(map.max), "{place:?} {screen}");
            }
        }
    }
}
