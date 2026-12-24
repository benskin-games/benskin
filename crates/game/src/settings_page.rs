//! The settings page, in four tabs: the game, the graphics, the dashboard and the sound. It is a rail
//! on the left, so that the player sees each camera as they choose it, or the whole screen when
//! the game fills the screen.
//!
//! It opens at any time, with a finger, the mouse, the keyboard or a gamepad. The ride goes on
//! behind it without the player's hands: whoever reads the settings in the traffic pays for it.

use std::mem::take;

use benskin_sim::{on_foot::Push, quality::Quality, story::Language, wallet::Pays};
use bevy::{
    ecs::system::SystemParam,
    input::{InputSystems, touch::Touches},
    prelude::*,
    ui::UiGlobalTransform,
    window::{CursorGrabMode, CursorOptions, PrimaryWindow},
};

use crate::{
    bike::Controls,
    busy::Mend,
    camera::{CAMERA_KEY, CameraMode},
    counter::{AtTheCounter, Goods},
    counter_page::{Chosen, Till},
    dashboard::{Dashboard, Item},
    finish::ModelDetail,
    fullscreen::Fullscreen,
    headlamp::Flip,
    hud::{Learned, thumbs_need_the_corners},
    look::{Captured, Device, LookChoice, LookInput, LookSettings},
    on_foot::{ChangeSeat, Steps},
    photo::{Album, PhotoAsk},
    quality::QualityPicker,
    settings::{Spoken, beside},
    sound::{Group, Volumes},
    touch::{Halves, OnButtons},
    ui::{SMALL, TITLE},
    view::{CHARCOAL, CREAM, RIPE_PLANTAIN},
};

pub(crate) const TEXT_FONT: &str = "fonts/Baloo2-Medium.ttf";
pub(crate) const TITLE_FONT: &str = "fonts/Baloo2-Bold.ttf";

// Sizes are in logical pixels.
/// A thumb needs this much to hit a button.
pub(crate) const THUMB: f32 = 44.0;
/// The rows grow up to this height on a high screen.
const HIGHEST_ROW: f32 = 60.0;
/// A screen too low for rows of this height goes without the row of the full screen.
const LOWEST_ROW: f32 = 43.0;
const HEADER: f32 = 48.0;
const PADDING: f32 = 6.0;
const WIDTH: f32 = 420.0;
/// How wide the rows become on a page that covers the screen.
const WIDEST: f32 = 640.0;
/// From this width on, the tabs have room for their long names.
const ROOM_FOR_LONG_NAMES: f32 = 500.0;
/// Room for a notch or a rounded corner, on a screen that is wide enough to have one at its side.
const NOTCH: f32 = 60.0;
const WITH_NOTCH: f32 = 700.0;
/// Room at the side of any other screen.
pub(crate) const SIDE: f32 = 12.0;
/// The page leaves the bike in the middle when it covers more than this share of the width.
const TOO_WIDE: f32 = 0.8;

/// The page and its button lie over the large map and its words.
const OVER_THE_MAP: GlobalZIndex = GlobalZIndex(3);

/// What lies over the street. All but the settings stop the ride.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
enum Shows {
    #[default]
    Ride,
    Settings,
    /// [The large map](crate::mini_map).
    Map,
    /// [The picture mode](crate::photo).
    Photo,
    /// [The choice of the first start](crate::first_start).
    FirstStart,
    /// [The counter of the repair shop](crate::counter_page).
    Counter,
}

/// The part of the settings that the page shows.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Tab {
    /// The game itself.
    #[default]
    Game,
    /// How the game looks.
    Graphics,
    /// [What lies over the street during a ride](crate::dashboard).
    Dashboard,
    /// [How loud the sounds are](crate::sound).
    Sound,
}

impl Tab {
    const ALL: [Self; 4] = [Self::Game, Self::Graphics, Self::Dashboard, Self::Sound];

    /// Its name. The long name of the dashboard does not fit in a narrow page.
    fn name(self, language: Language, narrow: bool) -> &'static str {
        let (french, english) = match self {
            Self::Game => ("Jeu", "Game"),
            Self::Graphics => ("Graphismes", "Graphics"),
            Self::Dashboard if narrow => ("Tableau", "Dashboard"),
            Self::Dashboard => ("Tableau de bord", "Dashboard"),
            Self::Sound => ("Son", "Sound"),
        };
        in_language(language, french, english)
    }
}

/// What the player sees over the street, and what the settings page shows.
#[derive(Resource, Debug, Clone, Copy, Default, PartialEq)]
pub struct Page {
    shows: Shows,
    /// The finger or the mouse button that closed the page is still down. It must not ride.
    held: bool,
    /// The player has not answered the first start yet: the ride waits, also behind the settings.
    first: bool,
    tab: Tab,
    /// The bike came to rest at the repair shop while the settings showed.
    counter_waits: bool,
    chosen: usize,
    /// Whether the small map goes where the player wants: not where the thumbs need the corners.
    places_the_map: bool,
    /// Whether the page has the row of the full screen.
    fullscreen: bool,
    /// Whether the tabs have no room for their long names.
    narrow: bool,
    /// Share of the width of the screen that the open page covers.
    wide: f32,
}

impl Page {
    /// Whether the player sees the settings.
    #[must_use]
    pub fn is_open(&self) -> bool {
        self.shows == Shows::Settings
    }

    /// Whether the player sees the large map.
    #[must_use]
    pub fn shows_map(&self) -> bool {
        self.shows == Shows::Map
    }

    /// Whether the player moves the camera to take a picture.
    #[must_use]
    pub fn takes_pictures(&self) -> bool {
        self.shows == Shows::Photo
    }

    /// Whether the player still picks a tier for the first ride.
    #[must_use]
    pub fn asks_first(&self) -> bool {
        self.first
    }

    /// Whether the player is at the counter of the repair shop.
    #[must_use]
    pub fn shows_counter(&self) -> bool {
        self.shows == Shows::Counter
    }

    /// Whether nothing of the street shows.
    pub(crate) fn covers_everything(&self) -> bool {
        self.shows_first_start() || self.shows_counter()
    }

    /// Whether what the player asks for may come over what they see now.
    fn can_show(&self, ask: Ask) -> bool {
        let settings = matches!(ask, Ask::Press(Press::Open));
        !self.covers_the_ride() || settings && (self.shows_map() || self.shows_first_start())
    }

    pub(crate) fn ask_first(&mut self) {
        self.shows = Shows::FirstStart;
        self.first = true;
    }

    /// Whether the choice of the first start is what the player sees.
    pub(crate) fn shows_first_start(&self) -> bool {
        self.shows == Shows::FirstStart
    }

    fn covers_the_ride(&self) -> bool {
        self.shows != Shows::Ride
    }

    fn stops_the_ride(&self) -> bool {
        self.first || self.shows_map() || self.takes_pictures() || self.shows_counter()
    }

    /// Goes back to what the player saw before the settings, or to the ride.
    fn close(&mut self) {
        if self.is_open() && self.first {
            self.shows = Shows::FirstStart;
        } else {
            self.shows = Shows::Ride;
            self.first = false;
        }
    }

    /// The row that many rows below the chosen one, without those that do not show.
    fn below(&self, rows: usize) -> usize {
        let count = Row::ALL.len();
        let mut next = (1..=count).map(|times| (self.chosen + times * rows) % count);
        next.find(|row| self.has(Row::ALL[*row])).unwrap_or(self.chosen)
    }

    /// Whether the open page has this row.
    fn has(&self, row: Row) -> bool {
        match row {
            Row::Dashboard(Item::MapPlace) => self.tab == Tab::Dashboard && self.places_the_map,
            Row::Dashboard(_) => self.tab == Tab::Dashboard,
            Row::Volume(_) => self.tab == Tab::Sound,
            Row::Picture | Row::Relief | Row::Round => self.tab == Tab::Graphics,
            Row::Fullscreen => self.tab == Tab::Graphics && self.fullscreen,
            _ => self.tab == Tab::Game,
        }
    }

    /// Shows this part of the settings, from its first row.
    fn turn_to(&mut self, tab: Tab) {
        self.tab = tab;
        self.chosen = Row::ALL.iter().position(|row| self.has(*row)).unwrap_or_default();
    }

    /// The sounds that the player tries now: those of the volume that is chosen.
    pub(crate) fn tries(&self) -> Option<Group> {
        match Row::ALL[self.chosen] {
            Row::Volume(group) if self.is_open() => Some(group),
            _ => None,
        }
    }

    /// Whether the player changes the dashboard and sees it beside the page.
    pub(crate) fn previews(&self) -> bool {
        self.tab == Tab::Dashboard && self.covers() > 0.0
    }

    /// The share of the width of the screen that the page takes from the bike.
    pub(crate) fn covers(&self) -> f32 {
        if self.is_open() && self.wide <= TOO_WIDE { self.wide } else { 0.0 }
    }
}

/// Whether the player's hands ride the bike: not on the page, nor without one.
pub(crate) fn riding(page: Option<Res<Page>>) -> bool {
    page.is_none_or(|page| !page.covers_the_ride() && !page.held)
}

/// One setting of the page.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Row {
    Camera,
    Picture,
    Fullscreen,
    LookSpeed,
    LookUp,
    Thumbs,
    Language,
    Dashboard(Item),
    Volume(Group),
    Relief,
    Round,
}

impl Row {
    const ALL: [Self; 19] = [
        Self::Camera,
        Self::Picture,
        Self::Fullscreen,
        Self::LookSpeed,
        Self::LookUp,
        Self::Thumbs,
        Self::Language,
        Self::Dashboard(Item::Map),
        Self::Dashboard(Item::MapPlace),
        Self::Dashboard(Item::Money),
        Self::Dashboard(Item::MoneySize),
        Self::Dashboard(Item::MoneyPlace),
        Self::Dashboard(Item::Hints),
        Self::Dashboard(Item::Faces),
        Self::Volume(Group::Effects),
        Self::Volume(Group::Street),
        Self::Volume(Group::Radio),
        Self::Relief,
        Self::Round,
    ];

    fn label(self, language: Language) -> &'static str {
        let (french, english) = match self {
            Self::Camera => ("Caméra", "Camera"),
            Self::Picture => ("Image", "Picture"),
            Self::Fullscreen => ("Plein écran", "Full screen"),
            Self::LookSpeed => ("Vitesse du regard", "Look speed"),
            Self::LookUp => ("Haut et bas", "Up and down"),
            Self::Thumbs => ("Pouces", "Thumbs"),
            Self::Language => ("Langue", "Language"),
            Self::Relief => ("Relief", "Relief"),
            Self::Round => ("Formes arrondies", "Rounder shapes"),
            Self::Dashboard(item) => return item.label(language),
            Self::Volume(group) => return group.label(language),
        };
        in_language(language, french, english)
    }
}

/// The words for a player who reads `language`.
pub(crate) fn in_language(
    language: Language,
    french: &'static str,
    english: &'static str,
) -> &'static str {
    match language {
        Language::Fr => french,
        Language::En => english,
    }
}

fn camera_name(mode: CameraMode, language: Language) -> &'static str {
    let (french, english) = match mode {
        CameraMode::Behind => ("Derrière", "Behind"),
        CameraMode::CloseUp => ("De près", "Close up"),
        CameraMode::Far => ("De loin", "Far"),
        CameraMode::ThreeQuarter => ("Trois quarts", "3/4 view"),
        CameraMode::Above => ("Vue du dessus", "From above"),
        CameraMode::Driver => ("Yeux du pilote", "Driver’s eyes"),
    };
    in_language(language, french, english)
}

pub(crate) fn quality_name(quality: Quality, language: Language) -> &'static str {
    let (french, english) = match quality {
        Quality::Low => ("Basse", "Low"),
        Quality::Medium => ("Moyenne", "Medium"),
        Quality::High => ("Haute", "High"),
    };
    in_language(language, french, english)
}

/// The choices for a detail of the models. Without one, the quality decides.
const ASKED: [Option<bool>; 3] = [None, Some(true), Some(false)];

/// The words for one of [`ASKED`]. Without a choice, they also say what the player gets.
fn asked_or_auto(asked: Option<bool>, shows: bool, language: Language) -> &'static str {
    let (french, english) = match (asked, shows) {
        (Some(true), _) => ("Oui", "On"),
        (Some(false), _) => ("Non", "Off"),
        (None, true) => ("Auto (oui)", "Auto (on)"),
        (None, false) => ("Auto (non)", "Auto (off)"),
    };
    in_language(language, french, english)
}

/// With a space that does not break, as French asks for.
fn percent_of(share: f32) -> String {
    format!("{:.0}\u{a0}%", share * 100.0)
}

/// Everything that the page changes.
#[derive(SystemParam)]
struct Choices<'w> {
    camera: ResMut<'w, CameraMode>,
    quality: QualityPicker<'w>,
    /// Only on a device that has both a window and a full screen.
    fullscreen: Option<ResMut<'w, Fullscreen>>,
    look: LookChoice<'w>,
    halves: ResMut<'w, Halves>,
    language: ResMut<'w, Spoken>,
    dashboard: ResMut<'w, Dashboard>,
    volumes: ResMut<'w, Volumes>,
    detail: ResMut<'w, ModelDetail>,
}

impl Choices<'_> {
    fn value(&self, row: Row) -> String {
        let language = self.language.0;
        let name = |french, english| in_language(language, french, english).into();
        match row {
            Row::Camera => camera_name(*self.camera, language).into(),
            Row::Picture => quality_name(self.quality.now(), language).into(),
            Row::Fullscreen if self.fullscreen.as_ref().is_some_and(|full| full.0) => {
                name("Oui", "On")
            }
            Row::Fullscreen => name("Non", "Off"),
            Row::LookSpeed => percent_of(self.look.now().speed),
            Row::LookUp if self.look.now().invert_vertical => name("Inversé", "Inverted"),
            Row::LookUp => name("Normal", "Normal"),
            Row::Thumbs if self.halves.swapped => name("Échangés", "Swapped"),
            Row::Thumbs => name("Normaux", "Normal"),
            Row::Language => name("Français", "English"),
            Row::Dashboard(item) => self.dashboard.value(item, language),
            Row::Volume(group) => percent_of(self.volumes.of(group)),
            Row::Relief => {
                let shows = self.detail.has_relief(self.quality.level());
                asked_or_auto(self.detail.relief, shows, language).into()
            }
            Row::Round => {
                let shows = self.detail.is_round(self.quality.level());
                asked_or_auto(self.detail.round, shows, language).into()
            }
        }
    }

    /// Goes to the next value of `row`, or to the one before it.
    fn change(&mut self, row: Row, forward: bool) {
        match row {
            Row::Camera => *self.camera = beside(&CameraMode::ALL, *self.camera, forward),
            Row::Picture => {
                let next = beside(&Quality::ALL, self.quality.now(), forward);
                self.quality.choose(next);
            }
            Row::Fullscreen => {
                if let Some(fullscreen) = &mut self.fullscreen {
                    fullscreen.0 = !fullscreen.0;
                }
            }
            Row::LookSpeed => {
                let next = self.look.now().beside(forward);
                self.look.choose(next);
            }
            Row::LookUp => {
                let now = self.look.now();
                let inverted = LookSettings { invert_vertical: !now.invert_vertical, ..now };
                self.look.choose(inverted);
            }
            Row::Thumbs => self.halves.swapped = !self.halves.swapped,
            Row::Language => self.language.0 = beside(&Language::ALL, self.language.0, forward),
            Row::Dashboard(item) => self.dashboard.change(item, forward),
            Row::Volume(group) => self.volumes.turn(group, forward),
            Row::Relief => self.detail.relief = beside(&ASKED, self.detail.relief, forward),
            Row::Round => self.detail.round = beside(&ASKED, self.detail.round, forward),
        }
    }
}

/// What a press on this part of the screen does.
#[derive(Component, Debug, Clone, Copy, PartialEq)]
pub enum Press {
    /// Opens the page.
    Open,
    /// Makes the small map large.
    OpenMap,
    /// Shows this part of the settings.
    Turn(Tab),
    /// Stops the ride to take pictures.
    OpenPhoto,
    /// Takes a picture.
    Shoot,
    /// Hides the buttons of the picture mode, or shows them again.
    HideButtons,
    /// Switches the headlamp on or off.
    Lamp,
    /// Gets off the bike, or back on.
    ChangeSeat,
    /// Mends a small part of the bike.
    Mend,
    /// Goes back to the ride.
    Close,
    /// Goes to the next value of a row, or to the one before it.
    Change {
        /// The place of the row on the page, from 0 at the top.
        row: usize,
        /// Whether it goes to the next value.
        forward: bool,
    },
    /// Picks a tier on the first start.
    Pick(Quality),
    /// Changes the language on the first start.
    OtherLanguage,
    /// Chooses something at the counter.
    Choose(Goods),
    /// Pays for it.
    Pay(Pays),
}

/// The whole page.
#[derive(Component)]
struct Panel;
/// The button at the top right that opens the page.
#[derive(Component)]
struct Opener;
/// The line of one setting.
#[derive(Component)]
struct Line(usize);

/// The words that a text of the page shows.
#[derive(Component, Debug, Clone, Copy)]
enum Words {
    Tab(Tab),
    Play,
    Label(Row),
    Value(Row),
}

/// Reads the input for the page. The bike reads it afterwards, so that a press on a button never
/// makes it ride.
#[derive(SystemSet, Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) struct PageInput;

/// Shows the settings page and the button that opens it, and changes the settings.
pub struct SettingsPagePlugin;

impl Plugin for SettingsPagePlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Page>()
            .init_resource::<Dashboard>()
            .init_resource::<ModelDetail>()
            .add_message::<PhotoAsk>()
            .init_resource::<OnButtons>()
            .add_message::<Flip>()
            .init_resource::<Chosen>()
            .add_systems(Startup, build_page)
            .add_systems(PreUpdate, drive.in_set(PageInput).after(InputSystems))
            .add_systems(Update, (fit, (show, write, mark).run_if(page_shown)));
    }
}

fn page_shown(page: Res<Page>) -> bool {
    page.is_open() || page.is_changed()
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

fn build_page(mut commands: Commands, assets: Res<AssetServer>) {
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
    let bar = || {
        let node = Node { width: px(20), height: px(3), ..default() };
        (node, BackgroundColor(CREAM))
    };
    commands.spawn((
        Opener,
        Press::Open,
        OVER_THE_MAP,
        Name::new("Settings button"),
        Node {
            position_type: PositionType::Absolute,
            top: px(SIDE),
            width: px(THUMB),
            height: px(THUMB),
            flex_direction: FlexDirection::Column,
            row_gap: px(5),
            border_radius: BorderRadius::all(px(8)),
            ..centered.clone()
        },
        BackgroundColor(CHARCOAL.with_alpha(0.7)),
        children![bar(), bar(), bar()],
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
fn page_width(screen: f32, whole: bool) -> (f32, f32, f32) {
    if whole {
        let beside = side(screen).max((screen - WIDEST) / 2.0);
        (screen, beside, beside)
    } else {
        ((side(screen) + WIDTH + PADDING).min(screen), side(screen), PADDING)
    }
}

/// How many rows the dashboard of a computer has, the longest part of the settings.
const MOST_ROWS: f32 = 7.0;

/// Whether a screen this high has room for every row.
fn fits_every_row(height: f32) -> bool {
    height >= HEADER + 2.0 * PADDING + LOWEST_ROW * MOST_ROWS
}

type OnlyLines = (Without<Panel>, Without<Opener>);

/// Fits the page and the button to the screen: a rail, or the whole of it.
fn fit(
    window: Single<Ref<Window>, With<PrimaryWindow>>,
    mut page: ResMut<Page>,
    fullscreen: Option<Res<Fullscreen>>,
    hands: (Option<Res<Device>>, Option<Res<Learned>>),
    mut panel: Single<&mut Node, With<Panel>>,
    mut opener: Single<&mut Node, (With<Opener>, Without<Panel>)>,
    mut lines: Query<(&Line, &mut Node), OnlyLines>,
) {
    if !window.is_changed() && !page.is_changed() {
        return;
    }
    let whole = fullscreen.as_ref().is_some_and(|wanted| wanted.0);
    let every_row = fits_every_row(window.height());
    let mut next = *page;
    next.fullscreen = fullscreen.is_some() && every_row;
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
    next.wide = width / window.width().max(1.0);
    page.set_if_neq(next);
    panel.width = px(width);
    panel.height = px(window.height());
    panel.padding =
        UiRect { left: px(left), right: px(right), top: px(PADDING), bottom: px(PADDING) };
    // The rows of a screen that is higher than they need stay together, in its middle.
    panel.justify_content = if whole { JustifyContent::Center } else { JustifyContent::Start };
    opener.right = px(side(window.width()));
}

/// Something the player asks the page.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Ask {
    Press(Press),
    /// Goes this many rows down.
    Down(usize),
    /// Changes the row that is chosen.
    Turn {
        forward: bool,
    },
    NextCamera,
    OtherTab {
        forward: bool,
    },
    /// Goes to the other way to pay.
    OtherPay,
    /// Pays the way that has the light edge.
    Pay,
    /// The driver stopped at the counter.
    Counter,
}

/// What the keyboard and the gamepads ask.
fn ask_of_buttons(page: &Page, keys: &ButtonInput<KeyCode>, pads: &[&Gamepad]) -> Option<Ask> {
    use GamepadButton::{
        DPadDown, DPadLeft, DPadRight, DPadUp, East, LeftTrigger, North, RightTrigger, Select,
        South, Start, West,
    };
    use KeyCode::{
        ArrowDown, ArrowLeft, ArrowRight, ArrowUp, Enter, Escape, KeyA, KeyB, KeyD, KeyE, KeyF,
        KeyL, KeyM, KeyP, KeyR, KeyS, KeyW, Space, Tab as TabKey,
    };

    let asks = |pressed: &[KeyCode], buttons: &[GamepadButton]| {
        keys.any_just_pressed(pressed.iter().copied())
            || pads.iter().any(|pad| pad.any_just_pressed(buttons.iter().copied()))
    };
    let turn = || {
        if asks(&[ArrowRight, KeyD], &[DPadRight]) {
            Some(Ask::Turn { forward: true })
        } else {
            asks(&[ArrowLeft, KeyA], &[DPadLeft]).then_some(Ask::Turn { forward: false })
        }
    };
    let closes = |pressed, buttons| asks(pressed, buttons).then_some(Ask::Press(Press::Close));
    match page.shows {
        Shows::FirstStart if asks(&[Escape, KeyP], &[Select]) => Some(Ask::Press(Press::Open)),
        Shows::FirstStart => closes(&[Enter, Space], &[Start, South]).or_else(turn),
        Shows::Photo if asks(&[Enter], &[South]) => Some(Ask::Press(Press::Shoot)),
        Shows::Photo if asks(&[KeyB], &[West]) => Some(Ask::Press(Press::HideButtons)),
        Shows::Photo => closes(&[Escape, KeyF], &[East, Start]),
        Shows::Counter if asks(&[ArrowDown, KeyS, ArrowUp, KeyW], &[DPadDown, DPadUp]) => {
            Some(Ask::OtherPay)
        }
        Shows::Counter if asks(&[Enter], &[South]) => Some(Ask::Pay),
        Shows::Counter => closes(&[Escape, KeyP], &[Start, East]).or_else(turn),
        _ if asks(&[CAMERA_KEY], &[Select]) => Some(Ask::NextCamera),
        Shows::Ride if asks(&[KeyM], &[DPadUp]) => Some(Ask::Press(Press::OpenMap)),
        Shows::Ride if asks(&[KeyF], &[DPadDown]) => Some(Ask::Press(Press::OpenPhoto)),
        Shows::Ride if asks(&[KeyL], &[DPadLeft]) => Some(Ask::Press(Press::Lamp)),
        Shows::Ride if asks(&[KeyE], &[North]) => Some(Ask::Press(Press::ChangeSeat)),
        Shows::Ride if asks(&[KeyR], &[West]) => Some(Ask::Press(Press::Mend)),
        Shows::Ride => asks(&[Escape, KeyP], &[Start]).then_some(Ask::Press(Press::Open)),
        Shows::Map if asks(&[KeyP], &[Start]) => Some(Ask::Press(Press::Open)),
        Shows::Map => closes(&[Escape, KeyM, Enter], &[East, DPadUp]),
        Shows::Settings if asks(&[ArrowDown, KeyS], &[DPadDown]) => Some(Ask::Down(1)),
        Shows::Settings if asks(&[ArrowUp, KeyW], &[DPadUp]) => Some(Ask::Down(Row::ALL.len() - 1)),
        Shows::Settings if asks(&[TabKey], &[RightTrigger]) => {
            Some(Ask::OtherTab { forward: true })
        }
        Shows::Settings if asks(&[], &[LeftTrigger]) => Some(Ask::OtherTab { forward: false }),
        Shows::Settings => closes(&[Escape, KeyP, Enter], &[Start, East]).or_else(turn),
    }
}

/// The parts of the screen that the player can press.
pub(crate) type Pressable<'a> =
    (&'a Press, &'a ComputedNode, &'a UiGlobalTransform, &'a InheritedVisibility);

/// What the player presses at this place of the window, in logical pixels.
pub(crate) fn pressed_at(
    page: &Page,
    parts: &Query<Pressable>,
    window: &Window,
    at: Vec2,
) -> Option<Press> {
    let at = at * window.scale_factor();
    parts
        .iter()
        // The large map lies under its own buttons.
        .filter(|(press, ..)| **press != Press::OpenMap || !page.stops_the_ride())
        .find(|(_, node, place, visible)| visible.get() && node.contains_point(**place, at))
        .map(|(press, ..)| *press)
}

/// Reads the fingers, the mouse, the keyboard and the gamepads, and does what they ask.
#[allow(clippy::too_many_arguments, reason = "each device has its own resource")]
fn drive(
    (keys, buttons, touches): (
        Res<ButtonInput<KeyCode>>,
        Res<ButtonInput<MouseButton>>,
        Res<Touches>,
    ),
    gamepads: Query<&Gamepad>,
    window: Single<(&Window, &mut CursorOptions), With<PrimaryWindow>>,
    parts: Query<Pressable>,
    mut page: ResMut<Page>,
    mut choices: Choices,
    (mut clock, mut flips, mut on_buttons): (
        ResMut<Time<Virtual>>,
        MessageWriter<Flip>,
        ResMut<OnButtons>,
    ),
    (album, mut photo): (Option<Res<Album>>, MessageWriter<PhotoAsk>),
    (mut seats, mut mends, mut steps): (
        MessageWriter<ChangeSeat>,
        MessageWriter<Mend>,
        ResMut<Steps>,
    ),
    (mut stops, mut till): (MessageReader<AtTheCounter>, Till),
    (mut controls, mut look, mut captured): (ResMut<Controls>, ResMut<LookInput>, ResMut<Captured>),
) {
    let (window, mut cursor) = window.into_inner();
    let resting = touches.iter().next().is_none() && !buttons.pressed(MouseButton::Left);
    if page.held && resting {
        page.held = false;
    }

    let pads: Vec<_> = gamepads.iter().collect();
    let clicked = buttons.just_pressed(MouseButton::Left).then(|| window.cursor_position());
    let part_at = |at: Vec2| pressed_at(&page, &parts, window, at);
    on_buttons.fingers.retain(|finger| touches.get_pressed(*finger).is_some());
    let on_the_lamp = touches
        .iter_just_pressed()
        .filter(|touch| part_at(touch.position()) == Some(Press::Lamp))
        .map(|touch| touch.id());
    on_buttons.fingers.extend(on_the_lamp);
    on_buttons.mouse = clicked.flatten().and_then(part_at) == Some(Press::Lamp);
    let pointers = touches.iter_just_pressed().map(|touch| touch.position());
    let pressed = pointers.chain(clicked.flatten()).filter_map(|at| part_at(at).map(Ask::Press));
    // Only the desktop game has an album, and so the picture mode.
    let offers = |ask: &Ask| album.is_some() || *ask != Ask::Press(Press::OpenPhoto);
    let asks: Vec<_> = stops
        .read()
        .map(|_| Ask::Counter)
        .chain(pressed)
        .chain(ask_of_buttons(&page, &keys, &pads))
        .filter(offers)
        .collect();
    for ask in asks {
        match ask {
            // The settings do not stop the ride, so the bike can come to rest at the shop behind them.
            Ask::Counter if page.is_open() => page.counter_waits = true,
            Ask::Counter | Ask::Press(Press::Open | Press::OpenMap | Press::OpenPhoto)
                if page.can_show(ask) =>
            {
                page.shows = match ask {
                    Ask::Counter => Shows::Counter,
                    Ask::Press(Press::OpenMap) => Shows::Map,
                    Ask::Press(Press::OpenPhoto) => Shows::Photo,
                    _ => Shows::Settings,
                };
                if page.shows_counter() {
                    till.open();
                }
                // The page takes the hands off the bike and frees the mouse.
                *controls = Controls::default();
                steps.0 = Push::default();
                *look = LookInput::default();
                captured.0 = false;
                cursor.grab_mode = CursorGrabMode::None;
                cursor.visible = true;
            }
            Ask::Press(Press::Lamp) if !page.covers_the_ride() => {
                flips.write(Flip);
            }
            Ask::Press(press @ (Press::ChangeSeat | Press::Mend)) if !page.covers_the_ride() => {
                if press == Press::Mend {
                    mends.write(Mend);
                } else {
                    seats.write(ChangeSeat);
                }
                // The finger on the button neither rides nor walks.
                page.held = !resting;
                *controls = Controls::default();
                steps.0 = Push::default();
            }
            Ask::Press(Press::Close) if page.covers_the_ride() => {
                if page.shows_first_start() {
                    // The first start asks only once, also a player who keeps the suggested tier.
                    let kept = choices.quality.now();
                    choices.quality.choose(kept);
                }
                page.close();
                if take(&mut page.counter_waits) {
                    page.shows = Shows::Counter;
                    till.open();
                }
                page.held = !resting;
            }
            Ask::Press(Press::Turn(tab)) if page.is_open() => page.turn_to(tab),
            Ask::OtherTab { forward } => {
                let other = beside(&Tab::ALL, page.tab, forward);
                page.turn_to(other);
            }
            Ask::Press(Press::Change { row, forward }) if page.is_open() => {
                page.chosen = row;
                choices.change(Row::ALL[row], forward);
            }
            Ask::Press(Press::Shoot) if page.takes_pictures() => {
                photo.write(PhotoAsk::Shoot);
            }
            Ask::Press(Press::HideButtons) if page.takes_pictures() => {
                photo.write(PhotoAsk::HideButtons);
            }
            Ask::Press(Press::Pick(quality)) if page.shows_first_start() => {
                choices.quality.choose(quality);
            }
            Ask::Press(Press::OtherLanguage) if page.shows_first_start() => {
                choices.change(Row::Language, true);
            }
            Ask::Press(Press::Choose(goods)) if page.shows_counter() => till.choose(goods),
            Ask::Press(Press::Pay(pays)) if page.shows_counter() => till.pay(pays),
            Ask::Turn { forward } if page.shows_counter() => till.turn(forward),
            Ask::OtherPay => till.pay_the_other_way(),
            Ask::Pay => till.pay_as_marked(),
            Ask::Turn { forward } if page.shows_first_start() => {
                choices.change(Row::Picture, forward)
            }
            Ask::Down(rows) => page.chosen = page.below(rows),
            Ask::Turn { forward } => choices.change(Row::ALL[page.chosen], forward),
            Ask::NextCamera => *choices.camera = choices.camera.next(),
            Ask::Press(_) | Ask::Counter => {}
        }
        if page.stops_the_ride() {
            clock.pause();
        } else {
            clock.unpause();
        }
    }
}

/// Shows the page, or the button that opens it. The first start has its own.
fn show(
    page: Res<Page>,
    mut panel: Single<&mut Visibility, With<Panel>>,
    mut opener: Single<&mut Visibility, (With<Opener>, Without<Panel>)>,
) {
    let seen = |yes| if yes { Visibility::Inherited } else { Visibility::Hidden };
    panel.set_if_neq(seen(page.is_open()));
    opener.set_if_neq(seen(!page.is_open() && !page.takes_pictures() && !page.covers_everything()));
}

/// Writes the words in the language of the player, with the value of each setting.
fn write(page: Res<Page>, choices: Choices, mut texts: Query<(&Words, &mut Text)>) {
    let language = choices.language.0;
    for (words, mut text) in &mut texts {
        let now = match *words {
            Words::Tab(tab) => tab.name(language, page.narrow).into(),
            Words::Play if page.asks_first() => in_language(language, "Retour", "Back").into(),
            Words::Play => in_language(language, "Jouer", "Play").into(),
            Words::Label(row) => row.label(language).into(),
            Words::Value(row) => choices.value(row),
        };
        if text.0 != now {
            text.0 = now;
        }
    }
}

/// Marks the row that the arrows change, and the part of the settings that shows.
fn mark(
    page: Res<Page>,
    mut lines: Query<(&Line, &mut BackgroundColor)>,
    mut tabs: Query<(&Press, &mut BorderColor)>,
) {
    for (press, mut line) in &mut tabs {
        if let Press::Turn(tab) = press {
            let color = if *tab == page.tab { RIPE_PLANTAIN } else { Color::NONE };
            line.set_if_neq(BorderColor::all(color));
        }
    }
    for (line, mut color) in &mut lines {
        let marked = if line.0 == page.chosen { CREAM.with_alpha(0.05) } else { Color::NONE };
        color.set_if_neq(BackgroundColor(marked));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// From the smallest phone to the largest one, held sideways, one held upright, a computer.
    const SCREENS: [Vec2; 5] = [
        Vec2::new(568.0, 320.0),
        Vec2::new(844.0, 390.0),
        Vec2::new(956.0, 440.0),
        Vec2::new(360.0, 740.0),
        Vec2::new(1920.0, 1080.0),
    ];

    #[test]
    fn each_row_is_high_enough_for_a_thumb_and_the_page_fits_the_screen() {
        for screen in SCREENS {
            for whole in [false, true] {
                let (width, left, right) = page_width(screen.x, whole);
                assert!(width <= screen.x, "{width} on {screen}");
                let row = width - left - right;
                assert!(row >= 336.0, "rows {row} wide on {screen}");
            }
            let fullscreen = fits_every_row(screen.y);
            for tab in Tab::ALL {
                let page = Page { tab, fullscreen, places_the_map: fullscreen, ..default() };
                let rows = Row::ALL.into_iter().filter(|row| page.has(*row)).count();
                let row = (screen.y - HEADER - 2.0 * PADDING) / rows as f32;
                assert!(row >= 43.0, "rows of {row} on {screen}");
            }
        }
    }

    #[test]
    fn a_phone_held_sideways_still_shows_the_bike_beside_the_page() {
        for screen in SCREENS.into_iter().filter(|screen| screen.x > screen.y) {
            let wide = page_width(screen.x, false).0 / screen.x;
            assert!(
                Page { shows: Shows::Settings, wide, ..default() }.covers() > 0.0,
                "{wide} of {screen}"
            );
        }
    }

    #[test]
    fn a_page_that_is_closed_covers_nothing() {
        assert_eq!(Page { wide: 0.5, ..default() }.covers(), 0.0);
    }

    #[test]
    fn every_row_has_a_name_in_both_languages() {
        for language in Language::ALL {
            let names: std::collections::BTreeSet<_> =
                Row::ALL.map(|row| row.label(language)).into();
            assert_eq!(names.len(), Row::ALL.len());
            let cameras: std::collections::BTreeSet<_> =
                CameraMode::ALL.map(|mode| camera_name(mode, language)).into();
            assert_eq!(cameras.len(), CameraMode::ALL.len());
        }
    }
}
