//! Which page is open, and which tab and row.

use benskin_sim::story::Language;
use bevy::prelude::*;

use super::{Press, in_language, input::Ask, rows::Row};
use crate::{dashboard::Item, look::Device, sound::Group};

/// The page leaves the bike in the middle when it covers more than this share of the width.
const TOO_WIDE: f32 = 0.8;

/// What lies over the street. All but the settings and the bar stop the ride.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(super) enum Shows {
    #[default]
    Ride,
    Settings,
    /// [What each key does](super::overview).
    Overview,
    /// [The page that changes the keys and the buttons](super::controls). It lies over the settings.
    Controls,
    /// [The large map](crate::mini_map).
    Map,
    /// [The picture mode](crate::photo).
    Photo,
    /// [The choice of the first start](crate::first_start).
    FirstStart,
    /// [The choice of a game](super::title), at a start.
    Title,
    /// [The counter of the repair shop](crate::counter_page).
    Counter,
    /// [The end of the day](super::night), and the next morning.
    Night,
    /// [A visit to a bar](super::bar). The street goes on without the driver.
    Bar,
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
    pub(super) const ALL: [Self; 4] = [Self::Game, Self::Graphics, Self::Dashboard, Self::Sound];

    /// Its name. The long name of the dashboard does not fit in a narrow page.
    pub(super) fn name(self, language: Language, narrow: bool) -> &'static str {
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

/// The device whose controls the player reads.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
#[allow(missing_docs, reason = "each name says it")]
pub enum Sheet {
    #[default]
    Keys,
    Gamepad,
    Thumbs,
}

impl Sheet {
    pub(super) const ALL: [Self; 3] = [Self::Keys, Self::Gamepad, Self::Thumbs];

    pub(super) fn of(device: Device) -> Self {
        match device {
            Device::Keys => Self::Keys,
            Device::Gamepad => Self::Gamepad,
            Device::Touch => Self::Thumbs,
        }
    }
}

/// What the player sees over the street, and what the settings page shows.
#[derive(Resource, Debug, Clone, Copy, Default, PartialEq)]
pub struct Page {
    pub(super) shows: Shows,
    /// The finger or the mouse button that closed the page is still down. It must not ride.
    pub(super) held: bool,
    /// The player has not answered the first start yet: the ride waits, also behind the settings.
    pub(super) first: bool,
    /// The start asks for a game, and not for a tier.
    pub(super) picks_a_game: bool,
    pub(super) tab: Tab,
    /// The bike came to rest at the repair shop while the settings showed.
    pub(super) counter_waits: bool,
    pub(super) chosen: usize,
    pub(super) sheet: Sheet,
    /// The controls opened from the settings, and go back to them.
    pub(super) from_settings: bool,
    /// Whether the small map goes where the player wants: not where the thumbs need the corners.
    pub(super) places_the_map: bool,
    /// Whether the page has the row of the full screen.
    pub(super) fullscreen: bool,
    /// Whether the page has the row of the gears.
    pub(super) gears: bool,
    /// Whether the page has the row of the sharpness of the picture.
    pub(super) sharpness: bool,
    /// Whether the screen is high enough for every row.
    pub(super) high: bool,
    /// Whether the dashboard has room for the names of the towns too.
    pub(super) highest: bool,
    /// Whether the tabs have no room for their long names.
    pub(super) narrow: bool,
    /// Share of the width of the screen that the open page covers.
    pub(super) wide: f32,
}

impl Page {
    /// Whether the player sees the settings, or a page of the controls.
    #[must_use]
    pub fn is_open(&self) -> bool {
        matches!(self.shows, Shows::Settings | Shows::Overview | Shows::Controls)
    }

    /// Whether the player reads which key does what.
    #[must_use]
    pub fn shows_overview(&self) -> bool {
        self.shows == Shows::Overview
    }

    /// Whether the player changes the keys and the buttons.
    #[must_use]
    pub fn changes_controls(&self) -> bool {
        self.shows == Shows::Controls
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

    /// Whether the player still picks a tier for the first ride, or a game.
    #[must_use]
    pub fn asks_first(&self) -> bool {
        self.first
    }

    /// Whether the player is at the counter of the repair shop.
    #[must_use]
    pub fn shows_counter(&self) -> bool {
        self.shows == Shows::Counter
    }

    /// Whether the player ends the day, or learns how the night went.
    #[must_use]
    pub fn shows_night(&self) -> bool {
        self.shows == Shows::Night
    }

    /// Whether the driver is in a bar, or on his way in or out.
    #[must_use]
    pub fn shows_bar(&self) -> bool {
        self.shows == Shows::Bar
    }

    /// Whether nothing of the street shows.
    pub(crate) fn covers_everything(&self) -> bool {
        let starts = self.shows_first_start() || self.shows_title();
        starts || self.shows_counter() || self.shows_night() || self.shows_bar()
    }

    /// Whether what the player asks for may come over what they see now.
    pub(super) fn can_show(&self, ask: Ask) -> bool {
        let settings = matches!(ask, Ask::Press(Press::Open));
        let under_the_settings = self.shows_map() || self.shows_first_start() || self.shows_title();
        !self.covers_the_ride() || settings && under_the_settings
    }

    pub(crate) fn ask_first(&mut self) {
        self.shows = Shows::FirstStart;
        self.first = true;
    }

    pub(super) fn ask_for_a_game(&mut self) {
        self.shows = Shows::Title;
        (self.first, self.picks_a_game) = (true, true);
    }

    /// Whether the choice of a game is what the player sees.
    #[must_use]
    pub fn shows_title(&self) -> bool {
        self.shows == Shows::Title
    }

    /// Whether the choice of the first start is what the player sees.
    pub(crate) fn shows_first_start(&self) -> bool {
        self.shows == Shows::FirstStart
    }

    pub(crate) fn covers_the_ride(&self) -> bool {
        self.shows != Shows::Ride
    }

    pub(super) fn stops_the_ride(&self) -> bool {
        self.first
            || self.shows_map()
            || self.takes_pictures()
            || self.shows_counter()
            || self.shows_night()
    }

    /// Goes back to what the player saw before the settings, or to the ride.
    pub(super) fn close(&mut self) {
        if self.changes_controls() {
            self.open_overview(self.sheet);
        } else if self.shows_overview() && self.from_settings {
            self.shows = Shows::Settings;
        } else if self.is_open() && self.first {
            self.shows = if self.picks_a_game { Shows::Title } else { Shows::FirstStart };
        } else {
            self.shows = Shows::Ride;
            self.first = false;
        }
    }

    /// Shows which key does what, over the whole screen.
    pub(super) fn open_overview(&mut self, sheet: Sheet) {
        if !self.changes_controls() {
            self.from_settings = self.is_open();
        }
        (self.shows, self.sheet, self.wide) = (Shows::Overview, sheet, 1.0);
    }

    /// The row that many rows below the chosen one, without those that do not show.
    pub(super) fn below(&self, rows: usize) -> usize {
        let count = Row::ALL.len();
        let mut next = (1..=count).map(|times| (self.chosen + times * rows) % count);
        next.find(|row| self.has(Row::ALL[*row])).unwrap_or(self.chosen)
    }

    /// Whether the open page has this row.
    pub(super) fn has(&self, row: Row) -> bool {
        match row {
            Row::Dashboard(Item::MapPlace) => self.tab == Tab::Dashboard && self.places_the_map,
            // A thumb never needs it beside a keyboard, and the rows have no room for both.
            Row::Dashboard(Item::Hints) => self.tab == Tab::Dashboard && !self.places_the_map,
            Row::Dashboard(Item::Bike) => self.tab == Tab::Dashboard && self.high,
            // On a lower screen, it is with the graphics, which have fewer rows.
            Row::Dashboard(Item::TownName) => {
                self.tab == if self.highest { Tab::Dashboard } else { Tab::Graphics }
            }
            Row::Dashboard(_) => self.tab == Tab::Dashboard,
            Row::Volume(_) | Row::Shakes => self.tab == Tab::Sound,
            Row::Picture | Row::Relief | Row::Round => self.tab == Tab::Graphics,
            Row::Gears => self.tab == Tab::Game && self.gears,
            Row::Sharpness => self.tab == Tab::Graphics && self.sharpness,
            Row::Fullscreen => self.tab == Tab::Graphics && self.fullscreen,
            _ => self.tab == Tab::Game,
        }
    }

    /// Shows this part of the settings, from its first row.
    pub(super) fn turn_to(&mut self, tab: Tab) {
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

    /// Whether the player also sees there where the name of a town shows.
    pub(crate) fn previews_names(&self) -> bool {
        self.previews() && self.highest
    }

    /// The share of the width of the screen that the page takes from the bike.
    pub(crate) fn covers(&self) -> f32 {
        if self.is_open() && self.wide <= TOO_WIDE { self.wide } else { 0.0 }
    }
}
