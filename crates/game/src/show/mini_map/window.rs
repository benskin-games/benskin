//! The plates that hold the small map and the large one.

use benskin_sim::{bike_kind::MOST_SEATS, known::Known};
use bevy::{
    asset::RenderAssetUsages,
    prelude::*,
    render::render_resource::{TextureDimension, TextureFormat},
    window::PrimaryWindow,
};

use super::{
    Aim, Found, OnTop, Over, Plate, Says, SmallMapArea,
    large::Tool,
    nearby::{self, Names, Trades},
    paper::{self, Look, Paper},
    signs::{self, Sign},
    usual,
};
use crate::{
    dashboard::{Dashboard, MapPlace, Size},
    ground::{Shape, Town},
    hud::{Learned, thumbs_need_the_corners},
    look::Device,
    settings_page::{Page, Press, TEXT_FONT, TITLE_FONT, button_node, side},
    travel::{OfAMap, ThisMap},
    ui::{BODY, PLATE, SMALL},
    view::{BIKE_RED, CHARCOAL, CREAM, RIPE_PLANTAIN},
};

// Sizes are in logical pixels.
/// The small map on most screens: it is a circle, this wide.
const SMALL_SIDE: f32 = 112.0;
/// It is never higher than this share of the screen, so that a small phone keeps its street.
const SMALL_SHARE: f32 = 0.29;
const TOP: f32 = 16.0;
pub(super) const EDGE: f32 = 2.0;
pub(super) const LARGE_ICON: f32 = 36.0;
/// An icon beside words, and on a button.
const IN_A_LINE: f32 = 26.0;
/// Room for the name of a street, and between it and the ends of the street.
pub(super) const NAME: Vec2 = Vec2::new(260.0, 28.0);
/// `cloth_blue` in the palette, lighter: a road that the driver rode. `paper.wesl` has it too.
const BLUE: Color = Color::srgb_u8(0x5b, 0x8f, 0xd6);
/// The driver keeps this many visited places on the screen at most.
pub(super) const MOST_VISITED: usize = 48;
/// Every graphics chip takes a picture with sides of this many pixels.
const ON_EACH_CHIP: u32 = 2_048;
/// The large town has fewer houses that rent rooms for a night.
const MOST_ROOMS: usize = 32;

/// Something in the middle of the map, before it moves.
pub(super) fn in_the_middle(size: Vec2) -> Node {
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

pub(super) fn font(assets: &AssetServer, title: bool) -> TextFont {
    let (file, size) = if title { (TITLE_FONT, BODY) } else { (TEXT_FONT, SMALL) };
    TextFont { font: assets.load(file).into(), font_size: FontSize::Px(size), ..default() }
}

/// One pixel of bush.
fn bush() -> Image {
    let [red, green, blue] = paper::BUSH;
    let format = TextureFormat::Rgba8UnormSrgb;
    let usage = RenderAssetUsages::RENDER_WORLD;
    Image::new_fill(default(), TextureDimension::D2, &[red, green, blue, 0], format, usage)
}

/// The drawing of a map without what the driver found there, which shows until the one with that is done,
/// and the signs on it.
pub(super) struct Drawn {
    sheet: Image,
    trades: Vec<Sign>,
    washers: Vec<Sign>,
}

impl Drawn {
    fn signs(town: &Town, sheet: Image) -> Self {
        let washers = signs::washers(&town.0).into_iter().map(|at| Sign::Washer(at.into()));
        Self { sheet, trades: signs::trades(&town.0), washers: washers.collect() }
    }
}

impl OfAMap for Drawn {
    fn of(town: &Town, _: &Shape) -> Self {
        let fine = paper::fine_within(ON_EACH_CHIP, &town.0);
        Self::signs(town, paper::draw_at(fine, &town.0, &Known::default()))
    }
}

/// Builds the drawing of this map, in place of the one of the last map.
pub(super) fn build(
    mut commands: Commands,
    assets: Res<AssetServer>,
    last: Query<Entity, With<Plate>>,
    (town, found, map): (Res<Town>, Res<Found>, ThisMap),
    mut papers: ResMut<Assets<Paper>>,
    mut images: ResMut<Assets<Image>>,
) {
    last.iter().for_each(|plate| commands.entity(plate).despawn());
    let area = paper::area(&town.0);
    let look =
        Look { low: area.low.into(), size: area.size().into(), layer: Look::LAND, ..default() };
    // Without a drawing that is ready, there is nothing but bush until it is done.
    let ready = map.ready_part::<Drawn>();
    let Drawn { sheet, trades, washers } = ready.unwrap_or_else(|| Drawn::signs(&town, bush()));
    let paper = papers.add(Paper {
        look,
        sheet: images.add(sheet),
        ridden: images.add(paper::ridden(&town.0, &found.0)),
        // Nothing, until the large map opens.
        seen: images.add(bush()),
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
            usual::build_line(plate);
            let names = Names(vec![None; town.0.streets.len()]);
            plate.spawn((names, nearby::layer()));
            let trades = trades.into_iter().map(|sign| (sign, None));
            plate.spawn((Trades(trades.collect()), nearby::layer()));
            let signs = washers
                .into_iter()
                .chain((0..MOST_VISITED).map(Sign::Visited))
                .chain((0..MOST_ROOMS).map(Sign::Room))
                .chain(signs::wanted(&town.0))
                .chain((0..MOST_SEATS).map(Sign::Destination))
                .chain([Sign::Picked, Sign::Bike, Sign::Driver]);
            for sign in signs {
                let place = in_the_middle(Vec2::splat(LARGE_ICON));
                draw_sign(
                    sign,
                    &assets,
                    LARGE_ICON,
                    plate.spawn((sign, place, Visibility::Hidden)),
                );
            }
            usual::build_prices(plate, &assets);
        });
}

/// The name of a street, before it moves to the street.
pub(super) fn name_of_a_street(name: &str, assets: &AssetServer) -> impl Bundle {
    let text = (Text::new(name), font(assets, false), TextColor(CREAM));
    let around = Node {
        padding: UiRect::axes(px(5), px(0)),
        border_radius: BorderRadius::all(px(4)),
        ..default()
    };
    (
        in_the_middle(NAME),
        Visibility::Hidden,
        children![(
            around,
            BackgroundColor(CHARCOAL.with_alpha(0.8)),
            children![(text, TextLayout::no_wrap())]
        )],
    )
}

/// Puts the picture of this sign into its place, which is this wide.
pub(super) fn draw_sign(
    sign: Sign,
    assets: &AssetServer,
    width: f32,
    mut place: EntityCommands,
) -> Entity {
    match sign.icon() {
        Some(file) => {
            place.insert(ImageNode::new(assets.load(file)).with_color(sign.tint()));
        }
        None => {
            place.with_child(crate::wash_button::drop_of_water(width));
        }
    }
    place.id()
}

/// Builds the words and the buttons on top of the large map.
pub(super) fn build_over(mut commands: Commands, assets: Res<AssetServer>) {
    let words =
        |says, title, color| (says, Text::default(), font(&assets, title), TextColor(color));
    let dark = || BackgroundColor(CHARCOAL.with_alpha(PLATE));
    let rounded = || BorderRadius::all(px(8));
    let tool = |tool: Tool| {
        let node = Node { border: UiRect::all(px(1)), ..button_node(px(44)) };
        (tool, OnTop, node, dark(), BorderColor::all(CREAM))
    };
    let sign = |text| (Text::new(text), font(&assets, true), TextColor(CREAM));
    let icon = || Node { width: px(IN_A_LINE), height: px(IN_A_LINE), ..default() };
    let me = Sign::Driver.icon().map(|file| ImageNode::new(assets.load(file))).unwrap_or_default();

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
                (Says::Bike, Sign::Bike),
                (Says::Client, Sign::Destination(0)),
                (Says::Asked, Sign::Asked),
                (Says::Picked, Sign::Picked),
                (Says::Visited, Sign::Visited(0)),
                (Says::RepairShop, Sign::RepairShop(0)),
                (Says::Washer, Sign::Washer(Vec2::ZERO)),
                (Says::Counter, Sign::Counter),
                (Says::Home, Sign::Home),
                (Says::Room, Sign::Room(0)),
                (Says::Shop, trade(Shop)),
                (Says::Bar, trade(Bar)),
                (Says::Bank, trade(Bank)),
            ] {
                let line = Node { align_items: AlignItems::Center, column_gap: px(6), ..default() };
                legend.spawn(line).with_children(|line| {
                    draw_sign(sign, &assets, IN_A_LINE, line.spawn(icon()));
                    line.spawn((words(says, false, CREAM), TextLayout::no_wrap()));
                });
            }
            let line = Node { width: px(26), height: px(8), ..default() };
            for (says, color) in [(Says::Ridden, BLUE), (Says::Usual, BIKE_RED)] {
                legend.spawn((
                    Node { align_items: AlignItems::Center, column_gap: px(6), ..default() },
                    children![
                        (line.clone(), BackgroundColor(color)),
                        (words(says, false, CREAM), TextLayout::no_wrap())
                    ],
                ));
            }
        });
        for size in [Vec2::new(26.0, 3.0), Vec2::new(3.0, 26.0)] {
            over.spawn((Aim, in_the_middle(size), BackgroundColor(CREAM), Visibility::Hidden));
        }
    });
}

/// Where the small map is on a screen of this size: at this place, or where the thumbs leave room for it.
pub(crate) fn small_map(screen: Vec2, place: Option<MapPlace>, size: Size) -> Rect {
    corner(screen, place, Vec2::splat(SMALL_SIDE * fitting(screen) * size.share()))
}

/// How much of its ordinary size the small map has on a screen this low.
pub(crate) fn fitting(screen: Vec2) -> f32 {
    (screen.y * SMALL_SHARE / SMALL_SIDE).min(1.0)
}

/// The same place, for something of this size.
pub(crate) fn corner(screen: Vec2, place: Option<MapPlace>, size: Vec2) -> Rect {
    // A computer has no notch at the side.
    let (left, top) = (TOP, TOP);
    let (right, bottom) = (screen.x - TOP - size.x, screen.y - TOP - size.y);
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
pub(super) fn fit(
    page: Res<Page>,
    (device, learned): (Res<Device>, Res<Learned>),
    dashboard: Res<Dashboard>,
    mut area: ResMut<SmallMapArea>,
    window: Single<Ref<Window>, With<PrimaryWindow>>,
    plate: Single<(Mut<Node>, &mut Visibility), With<Plate>>,
    over: Single<(&mut Node, &mut Visibility), OfOver>,
) {
    let moved = device.is_changed() || learned.is_changed() || dashboard.is_changed();
    if !page.is_changed() && !window.is_changed() && !moved && !plate.0.is_added() {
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
                && !page.shows_bar()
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
