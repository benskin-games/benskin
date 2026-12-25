//! Keeps the money, the things on the bike, its broken parts and the hour of the day between two
//! starts of the game.
//!
//! The hour is there so that a new start does not skip the evening and the fee of the owner.

use std::sync::Arc;

use benskin_sim::{
    parts::{Broken, Part},
    shop::{Item, Kit},
    wallet::Wallet,
};
use bevy::prelude::*;

use crate::{
    bike::{Bike, Fitted},
    games::OpenGame,
    parts::Damage,
    ports::TextStore,
    purse::Purse,
    runaway::Prices,
    weather::{self, Day, DaysBefore, FirstHour},
};

/// No honest player owns or owes more, in FCFA. A damaged text cannot give more either.
const MOST_MONEY: i64 = 1_000_000_000;

/// What the store holds.
#[derive(Resource, Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(crate) struct Savings {
    wallet: Wallet,
    kit: Kit,
    broken: Broken,
    /// How many days ended before this one.
    days: u32,
    /// How long this day has lasted, in seconds.
    second: u32,
}

fn item_name(item: Item) -> &'static str {
    match item {
        Item::Umbrella => "umbrella",
        Item::Padlock => "padlock",
        Item::Finish => "finish",
    }
}

fn part_name(part: Part) -> &'static str {
    match part {
        Part::Headlamp => "headlamp",
        Part::Wheel => "wheel",
        Part::Mudguard => "mudguard",
        Part::Seat => "seat",
        Part::Mirror => "mirror",
    }
}

impl Savings {
    /// One line for each amount, each thing on the bike and each broken part.
    fn to_text(self) -> String {
        let Wallet { cash, mobile } = self.wallet;
        let mut text =
            format!("cash {cash}\nmobile {mobile}\ndays {}\nsecond {}\n", self.days, self.second);
        for item in Item::ALL.into_iter().filter(|&item| self.kit.has(item)) {
            text += &format!("has {}\n", item_name(item));
        }
        for part in self.broken.parts() {
            text += &format!("broken {}\n", part_name(part));
        }
        text
    }

    /// Reads the lines it knows. A line that is missing or unreadable changes nothing, so that an
    /// older or newer version of the game can read the same text.
    pub(crate) fn from_text(text: &str) -> Self {
        let money = |value: &str| {
            value.parse::<i64>().map_or(0, |amount| amount.clamp(-MOST_MONEY, MOST_MONEY))
        };
        let mut saved = Self::default();
        for (what, value) in text.lines().filter_map(|line| line.trim().split_once(' ')) {
            match what {
                "cash" => saved.wallet.cash = money(value),
                "mobile" => saved.wallet.mobile = money(value),
                "days" => saved.days = value.parse().unwrap_or_default(),
                "second" => saved.second = value.parse().unwrap_or_default(),
                "has" => {
                    let item = Item::ALL.into_iter().find(|&item| item_name(item) == value);
                    saved.kit = item.map_or(saved.kit, |item| saved.kit.with(item));
                }
                "broken" => {
                    let part = Part::ALL.into_iter().find(|&part| part_name(part) == value);
                    saved.broken = part.map_or(saved.broken, |part| saved.broken.with(part));
                }
                _ => {}
            }
        }
        saved
    }

    /// The number of the day, from 1.
    pub(crate) fn day(self) -> u32 {
        self.days.saturating_add(1)
    }

    /// The cash and the mobile money together, in FCFA. A debt is negative.
    pub(crate) fn money(self) -> i64 {
        self.wallet.total()
    }

    /// How many parts of the bike are broken.
    pub(crate) fn broken_parts(self) -> usize {
        self.broken.parts().count()
    }

    /// The same without the hour, which changes all the time.
    fn without_the_hour(self) -> Self {
        Self { second: 0, ..self }
    }
}

#[derive(Resource)]
struct Store(Arc<dyn TextStore>);

/// Brings back what the player had at the last start, and saves each change.
pub struct SavingsPlugin {
    store: Arc<dyn TextStore>,
}

impl SavingsPlugin {
    /// The plugin that keeps the savings in `store`.
    pub fn new(store: impl TextStore) -> Self {
        Self { store: Arc::new(store) }
    }
}

impl Plugin for SavingsPlugin {
    fn build(&self, app: &mut App) {
        let saved = self.store.load().map(|text| Savings::from_text(&text)).unwrap_or_default();
        app.insert_resource(saved)
            .insert_resource(Purse::with(saved.wallet))
            .insert_resource(DaysBefore(saved.days))
            .insert_resource(Store(Arc::clone(&self.store)))
            // The day and the bike are there by then.
            .add_systems(PostStartup, bring_back)
            .add_systems(OpenGame, (read_again, bring_back).chain())
            .add_systems(Last, save);
    }
}

/// Reads the savings of the game that opens. A new game has none, and gets them now, so that the
/// player finds it at the next start.
fn read_again(
    store: Res<Store>,
    mut saved: ResMut<Savings>,
    mut purse: ResMut<Purse>,
    mut days: ResMut<DaysBefore>,
) {
    let text = store.0.load().unwrap_or_default();
    *saved = Savings::from_text(&text);
    *purse = Purse::with(saved.wallet);
    days.0 = saved.days;
    if text.trim().is_empty()
        && let Err(error) = store.0.save(&saved.to_text())
    {
        warn!("the new game is not saved: {error}");
    }
}

fn bring_back(
    saved: Res<Savings>,
    prices: Res<Prices>,
    asked_hour: Option<Res<FirstHour>>,
    mut day: ResMut<Day>,
    bike: Single<(&mut Fitted, &mut Damage), With<Bike>>,
) {
    let (mut fitted, mut damage) = bike.into_inner();
    fitted.0 = saved.kit;
    damage.0 = saved.broken;
    if asked_hour.is_none() {
        *day = weather::morning_after(saved.days, &prices.0);
        day.lose(saved.second.min(prices.0.time.day));
    }
}

fn save(
    (purse, days, day): (Res<Purse>, Res<DaysBefore>, Res<Day>),
    bike: Single<(&Fitted, &Damage), With<Bike>>,
    store: Res<Store>,
    mut known: ResMut<Savings>,
) {
    let (fitted, damage) = *bike;
    let now = Savings {
        wallet: purse.wallet(),
        kit: fitted.0,
        broken: damage.0,
        days: days.0,
        second: day.second(),
    };
    if now.without_the_hour() == known.without_the_hour() {
        return;
    }
    *known = now;
    if let Err(error) = store.0.save(&now.to_text()) {
        warn!("the money is not saved: {error}");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn everything_comes_back_from_the_text() {
        let saved = Savings {
            wallet: Wallet { cash: 8_250, mobile: -1_200 },
            kit: Kit::default().with(Item::Umbrella).with(Item::Finish),
            broken: Broken::default().with(Part::Seat).with(Part::Mirror),
            days: 12,
            second: 940,
        };
        assert_eq!(Savings::from_text(&saved.to_text()), saved);
        let full = Savings {
            kit: Item::ALL.into_iter().fold(Kit::default(), Kit::with),
            broken: Broken::ALL,
            ..saved
        };
        assert_eq!(Savings::from_text(&full.to_text()), full);
    }

    #[test]
    fn a_damaged_text_keeps_the_lines_that_it_can_read() {
        let text = "cash 300\nmobile lots\nhas rocket\nhas umbrella\n\nbroken\ndays -4\nnoise 7\n";
        let expected = Savings {
            wallet: Wallet { cash: 300, mobile: 0 },
            kit: Kit::default().with(Item::Umbrella),
            ..Savings::default()
        };
        assert_eq!(Savings::from_text(text), expected);
    }

    #[test]
    fn an_impossible_amount_never_overflows() {
        let text = format!("cash {}\nmobile {}\n", i64::MAX, i64::MAX);
        assert_eq!(Savings::from_text(&text).wallet.total(), 2 * MOST_MONEY);
    }
}
