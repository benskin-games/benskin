//! What the player sees over the street during a ride, and how: the small map, the money, the state of the
//! bike, the hints for the thumbs and the faces above the clients. The settings page changes it.

use benskin_sim::story::Language;
use bevy::prelude::*;

use crate::{settings::beside, settings_page::in_language};

/// The small map or the bike that does not show, in the saved settings.
const HIDDEN: &str = "hidden";

/// How large a part of the dashboard is, in percent of its ordinary size.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Size(u16);

impl Default for Size {
    fn default() -> Self {
        Self(100)
    }
}

impl Size {
    pub(crate) const LARGEST: Self = Self(200);
    const SMALLEST: Self = Self(75);
    const STEP: u16 = 25;

    /// This size, or the nearest one that the game allows.
    #[must_use]
    pub fn new(percent: u16) -> Self {
        Self(percent.clamp(Self::SMALLEST.0, Self::LARGEST.0))
    }

    /// One step larger or smaller. It stops at both ends.
    fn beside(self, larger: bool) -> Self {
        Self::new(if larger { self.0 + Self::STEP } else { self.0.saturating_sub(Self::STEP) })
    }

    /// 1 for the ordinary size.
    pub(crate) fn share(self) -> f32 {
        f32::from(self.0) / 100.0
    }
}

/// Where the small map is on a computer. The thumbs need the lower corners of a touchscreen, so
/// there it always stays at the top left.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum MapPlace {
    /// Out of the way of the road ahead.
    #[default]
    BottomLeft,
    /// Out of the way too, on the other side.
    BottomRight,
    /// As on a touchscreen.
    TopLeft,
}

/// Where the money is.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum MoneyPlace {
    /// In the middle of the top.
    #[default]
    Top,
    /// At the top left, under a map that is there too.
    TopLeft,
    /// In the middle of the bottom, between the thumbs.
    Bottom,
}

/// When the money shows.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum MoneyShows {
    /// For a moment when it changes, and while the bike has stopped.
    #[default]
    Changes,
    /// During the whole ride.
    Always,
    /// Not at all.
    Never,
}

/// A choice with a name in the saved settings, and one for the player in French and English.
trait Named: Copy + PartialEq + 'static {
    const ALL: &'static [(Self, &'static str, &'static str, &'static str)];

    fn names(self) -> (&'static str, &'static str, &'static str) {
        let found = Self::ALL.iter().find(|(value, ..)| *value == self);
        found.map_or(("", "", ""), |&(_, saved, french, english)| (saved, french, english))
    }

    fn read(name: &str) -> Option<Self> {
        Self::ALL.iter().find(|(_, saved, ..)| *saved == name).map(|(value, ..)| *value)
    }

    fn next(self, forward: bool) -> Self {
        let all: Vec<Self> = Self::ALL.iter().map(|(value, ..)| *value).collect();
        beside(&all, self, forward)
    }
}

impl Named for MapPlace {
    const ALL: &'static [(Self, &'static str, &'static str, &'static str)] = &[
        (Self::BottomLeft, "bottom-left", "Bas gauche", "Bottom left"),
        (Self::BottomRight, "bottom-right", "Bas droite", "Bottom right"),
        (Self::TopLeft, "top-left", "Haut gauche", "Top left"),
    ];
}

impl Named for MoneyPlace {
    const ALL: &'static [(Self, &'static str, &'static str, &'static str)] = &[
        (Self::Top, "top", "Haut", "Top"),
        (Self::TopLeft, "top-left", "Haut gauche", "Top left"),
        (Self::Bottom, "bottom", "Bas", "Bottom"),
    ];
}

impl Named for MoneyShows {
    const ALL: &'static [(Self, &'static str, &'static str, &'static str)] = &[
        (Self::Changes, "changes", "Par moments", "At times"),
        (Self::Always, "always", "Toujours", "Always"),
        (Self::Never, "never", "Jamais", "Never"),
    ];
}

impl Named for bool {
    const ALL: &'static [(Self, &'static str, &'static str, &'static str)] =
        &[(true, "true", "Oui", "Yes"), (false, "false", "Non", "No")];
}

/// Everything that the player can choose about the dashboard.
#[derive(Resource, Debug, Clone, Copy, PartialEq)]
pub struct Dashboard {
    /// Whether the small map shows. The key of the large map works in any case.
    pub map: bool,
    /// How large the small map is.
    pub map_size: Size,
    /// Where the small map is on a computer.
    pub map_place: MapPlace,
    /// Whether the drawing of the bike shows which parts are broken.
    pub bike: bool,
    /// How large that drawing is.
    pub bike_size: Size,
    /// When the money shows.
    pub money: MoneyShows,
    /// How large the money is.
    pub money_size: Size,
    /// Where the money is.
    pub money_place: MoneyPlace,
    /// Whether the hints teach the thumbs.
    pub hints: bool,
    /// Whether a face shows above a client who is not calm.
    pub faces: bool,
}

impl Default for Dashboard {
    fn default() -> Self {
        Self {
            map: true,
            map_size: Size::default(),
            map_place: MapPlace::default(),
            bike: true,
            bike_size: Size::default(),
            money: MoneyShows::default(),
            money_size: Size::default(),
            money_place: MoneyPlace::default(),
            hints: true,
            faces: true,
        }
    }
}

/// One setting of the dashboard, in the order of the settings page.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Item {
    /// Whether the small map shows, and how large it is.
    Map,
    /// Where the small map is. Only a computer has it.
    MapPlace,
    /// Whether the state of the bike shows, and how large it is.
    Bike,
    /// When the money shows.
    Money,
    /// How large the money is.
    MoneySize,
    /// Where the money is.
    MoneyPlace,
    /// Whether the hints show.
    Hints,
    /// Whether the faces show.
    Faces,
}

impl Item {
    /// Every setting.
    pub const ALL: [Self; 8] = [
        Self::Map,
        Self::MapPlace,
        Self::Bike,
        Self::Money,
        Self::MoneySize,
        Self::MoneyPlace,
        Self::Hints,
        Self::Faces,
    ];

    /// The name in the saved settings.
    fn saved(self) -> &'static str {
        match self {
            Self::Map => "map",
            Self::MapPlace => "map-place",
            Self::Bike => "bike",
            Self::Money => "money",
            Self::MoneySize => "money-size",
            Self::MoneyPlace => "money-place",
            Self::Hints => "hints",
            Self::Faces => "faces",
        }
    }

    /// The name for the player.
    #[must_use]
    pub fn label(self, language: Language) -> &'static str {
        let (french, english) = match self {
            Self::Map => ("Carte", "Map"),
            Self::MapPlace => ("Place de la carte", "Map position"),
            Self::Bike => ("État de la moto", "Bike condition"),
            Self::Money => ("Argent", "Money"),
            Self::MoneySize => ("Taille de l’argent", "Money size"),
            Self::MoneyPlace => ("Place de l’argent", "Money position"),
            Self::Hints => ("Aide des pouces", "Thumb hints"),
            Self::Faces => ("Visages", "Faces"),
        };
        in_language(language, french, english)
    }
}

/// One step larger or smaller. Hidden comes before the smallest size.
fn resize(shows: &mut bool, size: &mut Size, larger: bool) {
    if !*shows {
        (*shows, *size) = (larger, Size::SMALLEST);
    } else if !larger && *size == Size::SMALLEST {
        *shows = false;
    } else {
        *size = size.beside(larger);
    }
}

impl Dashboard {
    /// The names of what the player chose: the saved one, the French one and the English one.
    fn names(&self, item: Item) -> (String, String, String) {
        let percent = |size: Size| {
            let shown = format!("{}\u{a0}%", size.0);
            (size.0.to_string(), shown.clone(), shown)
        };
        let (saved, french, english) = match item {
            Item::Map if self.map => return percent(self.map_size),
            Item::Bike if self.bike => return percent(self.bike_size),
            Item::Map | Item::Bike => (HIDDEN, "Cachée", "Hidden"),
            Item::MoneySize => return percent(self.money_size),
            Item::MapPlace => self.map_place.names(),
            Item::Money => self.money.names(),
            Item::MoneyPlace => self.money_place.names(),
            Item::Hints => self.hints.names(),
            Item::Faces => self.faces.names(),
        };
        (saved.into(), french.into(), english.into())
    }

    /// What the player chose, in their language.
    #[must_use]
    pub fn value(&self, item: Item, language: Language) -> String {
        let (_, french, english) = self.names(item);
        match language {
            Language::Fr => french,
            Language::En => english,
        }
    }

    /// Goes to the next value of a setting, or to the one before it.
    pub fn change(&mut self, item: Item, forward: bool) {
        match item {
            Item::Map => resize(&mut self.map, &mut self.map_size, forward),
            Item::Bike => resize(&mut self.bike, &mut self.bike_size, forward),
            Item::MapPlace => self.map_place = self.map_place.next(forward),
            Item::Money => self.money = self.money.next(forward),
            Item::MoneySize => self.money_size = self.money_size.beside(forward),
            Item::MoneyPlace => self.money_place = self.money_place.next(forward),
            Item::Hints => self.hints = !self.hints,
            Item::Faces => self.faces = !self.faces,
        }
    }

    /// One line for each setting.
    pub(crate) fn to_text(self) -> String {
        Item::ALL.map(|item| format!("{} {}\n", item.saved(), self.names(item).0)).concat()
    }

    /// Reads one line. A value that it does not know keeps the one before.
    pub(crate) fn read(&mut self, name: &str, value: &str) {
        fn set<T>(to: &mut T, read: Option<T>) {
            if let Some(read) = read {
                *to = read;
            }
        }
        let size = || value.parse().ok().map(Size::new);
        match Item::ALL.into_iter().find(|item| item.saved() == name) {
            Some(Item::Map) if value == HIDDEN => {
                (self.map, self.map_size) = (false, Size::SMALLEST);
            }
            Some(Item::Map) => set(&mut self.map_size, size()),
            Some(Item::Bike) if value == HIDDEN => {
                (self.bike, self.bike_size) = (false, Size::SMALLEST);
            }
            Some(Item::Bike) => set(&mut self.bike_size, size()),
            Some(Item::MapPlace) => set(&mut self.map_place, Named::read(value)),
            Some(Item::Money) => set(&mut self.money, Named::read(value)),
            Some(Item::MoneySize) => set(&mut self.money_size, size()),
            Some(Item::MoneyPlace) => set(&mut self.money_place, Named::read(value)),
            Some(Item::Hints) => set(&mut self.hints, Named::read(value)),
            Some(Item::Faces) => set(&mut self.faces, Named::read(value)),
            None => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use super::*;

    fn read(text: &str) -> Dashboard {
        let mut dashboard = Dashboard::default();
        for (name, value) in text.lines().filter_map(|line| line.split_once(' ')) {
            dashboard.read(name, value);
        }
        dashboard
    }

    #[test]
    fn every_setting_changes_and_comes_back_from_its_text() {
        let mut dashboard = Dashboard::default();
        for item in Item::ALL {
            let before = dashboard;
            dashboard.change(item, true);
            assert_ne!(dashboard, before, "{item:?}");
            assert_eq!(read(&dashboard.to_text()), dashboard, "{item:?}");
        }
    }

    #[test]
    fn a_damaged_line_keeps_the_ordinary_value() {
        assert_eq!(read("map maybe\nmoney-size big\nmoney-place moon\nnoise 1\n"), default());
        assert_eq!(read("map 9000\n").map_size, Size::LARGEST);
    }

    #[test]
    fn a_size_stops_at_both_ends_of_its_range() {
        let after = |larger| (0..20).fold(Size::default(), |size, _| size.beside(larger));
        assert_eq!((after(false), after(true)), (Size::SMALLEST, Size::LARGEST));
    }

    #[test]
    fn the_smallest_map_is_one_step_from_a_hidden_one() {
        let mut dashboard = Dashboard::default();
        dashboard.change(Item::Map, false);
        assert!(dashboard.map);
        for _ in 0..2 {
            dashboard.change(Item::Map, false);
            assert!(!dashboard.map);
        }
        assert_eq!(read(&dashboard.to_text()), dashboard);
        dashboard.change(Item::Map, true);
        assert_eq!((dashboard.map, dashboard.map_size), (true, Size::SMALLEST));
        assert!(dashboard.bike, "the map leaves the bike alone");
    }

    #[test]
    fn every_setting_has_its_own_name_and_each_value_has_one() {
        for language in Language::ALL {
            let names: BTreeSet<_> = Item::ALL.map(|item| item.label(language)).into();
            assert_eq!(names.len(), Item::ALL.len());
            for item in Item::ALL {
                let mut dashboard = Dashboard::default();
                for _ in 0..3 {
                    dashboard.change(item, true);
                    assert!(!dashboard.value(item, language).is_empty(), "{item:?}");
                }
            }
        }
    }
}
