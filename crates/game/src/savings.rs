//! Keeps the money, the things on the bike, its broken parts and the hour of the day between two
//! starts of the game.
//!
//! The hour is there so that a new start does not skip the evening and the fee of the owner.

use std::sync::Arc;

use benskin_sim::{
    drink::Drunk,
    fatigue::Fatigue,
    parts::{Broken, Part},
    region::Region,
    shop::{Item, Kit},
    theft::loan::Loan,
    wallet::Wallet,
    weather::with_the_night,
};
use bevy::prelude::*;

use crate::{
    bike::{self, Bike, Fitted},
    client::{self, Client},
    drunk::HowDrunk,
    games::OpenGame,
    ground::{Shape, Town},
    parts::Damage,
    ports::TextStore,
    purse::Purse,
    rides,
    runaway::Prices,
    seeds::{ReadSeeds, Seeds},
    theft::{
        Lent, StolenBike,
        night::{Place, Slept},
    },
    tired::WokeUp,
    travel::{self, GoThere, nights},
    weather::{self, Day, DaysBefore, FirstHour},
};

/// No honest player owns or owes more, in FCFA. A damaged text cannot give more either.
const MOST_MONEY: i64 = 1_000_000_000;
/// No place is farther from the middle of the map, in centimetres.
const FARTHEST: u32 = 1_000_000;

/// What the store holds.
#[derive(Resource, Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(crate) struct Savings {
    wallet: Wallet,
    kit: Kit,
    broken: Broken,
    /// Whether the bike is the old one of the owner.
    loan: Loan,
    /// How many days ended before this one.
    days: u32,
    /// How long this day has lasted, in seconds.
    second: u32,
    /// How tired the driver was this morning.
    tired: Fatigue,
    /// The map where the player is.
    region: Region,
    /// Where the bike slept the last time.
    slept: Option<Place>,
    /// How drunk the driver is, in hundredths of a beer.
    drunk: u32,
}

pub(crate) fn item_name(item: Item) -> &'static str {
    match item {
        Item::Umbrella => "umbrella",
        Item::Padlock => "padlock",
        Item::Finish => "finish",
    }
}

pub(crate) fn part_name(part: Part) -> &'static str {
    match part {
        Part::Headlamp => "headlamp",
        Part::Wheel => "wheel",
        Part::Mudguard => "mudguard",
        Part::Seat => "seat",
        Part::Mirror => "mirror",
        Part::Engine => "engine",
        Part::Chain => "chain",
        Part::Brakes => "brakes",
        Part::Shocks => "shocks",
        Part::TailLamp => "tail_lamp",
    }
}

impl Savings {
    /// One line for each amount, each thing on the bike and each broken part.
    fn to_text(self) -> String {
        let Wallet { cash, mobile } = self.wallet;
        let mut text =
            format!("cash {cash}\nmobile {mobile}\ndays {}\nsecond {}\n", self.days, self.second);
        if self.region != Region::default() {
            text += &format!("map {}\n", self.region.key());
        }
        for item in Item::ALL.into_iter().filter(|&item| self.kit.has(item)) {
            text += &format!("has {}\n", item_name(item));
        }
        for part in self.broken.parts() {
            text += &format!("broken {}\n", part_name(part));
        }
        if let Loan::OldBike { waits } = self.loan {
            text += "lent bike\n";
            for item in Item::ALL.into_iter().filter(|&item| waits.has(item)) {
                text += &format!("waits {}\n", item_name(item));
            }
        }
        if self.tired > Fatigue::default() {
            text += &format!("tired {}\n", self.tired.minutes());
        }
        if let Some(Place { x, z, turn, region }) = self.slept {
            text += &format!("slept {x} {z} {turn}");
            if region != Region::default() {
                text += &format!(" {}", region.key());
            }
            text.push('\n');
        }
        if self.drunk > 0 {
            text += &format!("drunk {}\n", self.drunk);
        }
        text
    }

    /// Reads the lines it knows. A line that is missing or unreadable changes nothing, so that an
    /// older or newer version of the game can read the same text.
    pub(crate) fn from_text(text: &str) -> Self {
        let money = |value: &str| {
            value.parse::<i64>().map_or(0, |amount| amount.clamp(-MOST_MONEY, MOST_MONEY))
        };
        let item = |value: &str| Item::ALL.into_iter().find(|&item| item_name(item) == value);
        let (mut saved, mut waits, mut is_old) = (Self::default(), Kit::default(), false);
        for (what, value) in text.lines().filter_map(|line| line.trim().split_once(' ')) {
            match what {
                "cash" => saved.wallet.cash = money(value),
                "mobile" => saved.wallet.mobile = money(value),
                "days" => saved.days = value.parse().unwrap_or_default(),
                "second" => saved.second = value.parse().unwrap_or_default(),
                "map" => saved.region = Region::from_key(value).unwrap_or_default(),
                "has" => saved.kit = item(value).map_or(saved.kit, |item| saved.kit.with(item)),
                "tired" => saved.tired = Fatigue::of_minutes(value.parse().unwrap_or_default()),
                "slept" => saved.slept = place(value),
                "drunk" => saved.drunk = value.parse().unwrap_or_default(),
                "lent" => is_old = value == "bike",
                "waits" => waits = item(value).map_or(waits, |item| waits.with(item)),
                "broken" => {
                    let part = Part::ALL.into_iter().find(|&part| part_name(part) == value);
                    saved.broken = part.map_or(saved.broken, |part| saved.broken.with(part));
                }
                _ => {}
            }
        }
        if is_old {
            saved.loan = Loan::OldBike { waits };
        }
        saved
    }

    /// The map where this game goes on: where the bike slept, or else where the player was.
    fn goes_on_in(self) -> Region {
        self.slept.map_or(self.region, |place| place.region)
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

    /// The same without what changes all the time. Of the alcohol it keeps steps of a quarter of a beer:
    /// no sip is lost, and the game does not save at each moment while he gets sober.
    fn without_the_hour(self) -> Self {
        Self { second: 0, drunk: self.drunk.div_ceil(25), ..self }
    }
}

/// A place on the ground, or nothing for one that no map has. Without a map it is in the large town.
fn place(text: &str) -> Option<Place> {
    let mut words = text.split(' ');
    let mut number = || words.next()?.parse::<i32>().ok();
    let (x, z, turn) = (number()?, number()?, number()?);
    let region = words.next().map_or(Some(Region::default()), Region::from_key)?;
    let is_near = |centimetres: i32| centimetres.unsigned_abs() < FARTHEST;
    (is_near(x) && is_near(z)).then_some(Place { x, z, turn: turn % 360, region })
}

#[derive(Resource)]
struct Store(Arc<dyn TextStore>);

/// Brings back what the player had at the last start, and saves each change. It comes after
/// [`SeedsPlugin`](crate::seeds::SeedsPlugin): the town of a game depends on its seed.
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
        nights::go_on(app, saved.goes_on_in(), saved.days);
        app.insert_resource(saved)
            .init_resource::<HowDrunk>()
            .insert_resource(Purse::with(saved.wallet))
            .insert_resource(DaysBefore(saved.days))
            .insert_resource(WokeUp(saved.tired))
            .insert_resource(Store(Arc::clone(&self.store)))
            // The day and the bike are there by then.
            .add_systems(PostStartup, (bring_back, wake_up.after(rides::send_the_first_client)))
            .add_systems(
                OpenGame,
                (
                    (read_again, go_there.in_set(GoThere), bring_back, wake_up).chain(),
                    (client::seat_first_client, rides::send_the_first_client)
                        .chain()
                        .run_if(is_first_ride),
                )
                    .chain()
                    .after(ReadSeeds),
            )
            .add_systems(Last, save);
    }
}

/// Reads the savings of the game that opens. A new game has none, and gets them now, so that the
/// player finds it at the next start.
fn read_again(
    store: Res<Store>,
    mut saved: ResMut<Savings>,
    mut purse: ResMut<Purse>,
    (mut days, mut woke_up): (ResMut<DaysBefore>, ResMut<WokeUp>),
) {
    let text = store.0.load().unwrap_or_default();
    *saved = Savings::from_text(&text);
    *purse = Purse::with(saved.wallet);
    days.0 = saved.days;
    woke_up.0 = saved.tired;
    if text.trim().is_empty()
        && let Err(error) = store.0.save(&saved.to_text())
    {
        warn!("the new game is not saved: {error}");
    }
}

fn go_there(world: &mut World) {
    let region = world.resource::<Savings>().goes_on_in();
    travel::open_on(world, region);
}

fn bring_back(
    saved: Res<Savings>,
    (prices, seeds): (Res<Prices>, Res<Seeds>),
    asked_hour: Option<Res<FirstHour>>,
    (mut day, mut drunk): (ResMut<Day>, ResMut<HowDrunk>),
    bike: Single<(&mut Fitted, &mut Damage, &mut Lent), With<Bike>>,
) {
    let (mut fitted, mut damage, mut lent) = bike.into_inner();
    fitted.0 = saved.kit;
    damage.0 = saved.broken;
    lent.0 = saved.loan;
    drunk.0 = Drunk::after(saved.drunk as f32 / 100.0);
    if asked_hour.is_none() {
        *day = weather::morning_after(saved.days, &seeds, &prices.0);
        day.lose(saved.second.min(with_the_night(prices.0.time.day)));
    }
}

/// The game goes on where the bike slept, with nobody on it, and a new one where every game begins.
fn wake_up(
    mut commands: Commands,
    clients: Query<Entity, With<Client>>,
    saved: Res<Savings>,
    slept: Option<ResMut<Slept>>,
    (town, shape): (Res<Town>, Res<Shape>),
    mut bike: Single<&mut Transform, With<Bike>>,
) {
    let Some(mut slept) = slept else { return };
    // Another version of the game may have another map.
    let place = saved.slept.filter(|place| {
        place.region == town.0.region && town.0.has_ground(place.at().x, place.at().y)
    });
    slept.0 = place;
    if place.is_some() {
        clients.iter().for_each(|client| commands.entity(client).despawn());
    }
    **bike = place.map_or_else(
        || travel::first_place(&town.0, &shape, None),
        |place| {
            let Vec2 { x, y: z } = place.at();
            let slept = bike::standing(&shape, x, z).with_rotation(place.rotation());
            nights::woken(&town.0, &shape, &slept)
        },
    );
}

/// Whether this game begins where every game begins, with nobody on the bike yet.
fn is_first_ride(slept: Option<Res<Slept>>, clients: Query<(), With<Client>>) -> bool {
    slept.is_none_or(|slept| slept.0.is_none()) && clients.is_empty()
}

type When<'w> = (Res<'w, Purse>, Res<'w, DaysBefore>, Res<'w, Day>);
type Who<'w> = (Res<'w, Town>, Res<'w, HowDrunk>, Res<'w, WokeUp>);

/// During a chase the player rides the bike of a colleague. The game saves nothing until it is clear
/// which bike the player has.
fn save(
    ((purse, days, day), (town, drunk, woke_up)): (When, Who),
    bike: Single<(&Fitted, &Damage, &Lent), With<Bike>>,
    stolen: Query<&StolenBike>,
    slept: Option<Res<Slept>>,
    store: Res<Store>,
    mut known: ResMut<Savings>,
) {
    if stolen.iter().any(StolenBike::is_chased) {
        return;
    }
    let (fitted, damage, lent) = *bike;
    let now = Savings {
        wallet: purse.wallet(),
        kit: fitted.0,
        broken: damage.0,
        loan: lent.0,
        days: days.0,
        second: day.second(),
        tired: woke_up.0,
        region: town.0.region,
        slept: slept.and_then(|slept| slept.0),
        drunk: (drunk.0.beers() * 100.0) as u32,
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
            loan: Loan::None,
            days: 12,
            second: 940,
            tired: Fatigue::of_minutes(870),
            region: Region::MarketTown,
            slept: Some(Place { x: -1_250, z: 30, turn: 91, region: Region::MountainTown }),
            drunk: 250,
        };
        assert_eq!(Savings::from_text(&saved.to_text()), saved);
        let full = Savings {
            kit: Item::ALL.into_iter().fold(Kit::default(), Kit::with),
            broken: Broken::ALL,
            loan: Loan::OldBike { waits: Kit::default().with(Item::Padlock) },
            ..saved
        };
        assert_eq!(Savings::from_text(&full.to_text()), full);
    }

    #[test]
    fn a_damaged_text_keeps_the_lines_that_it_can_read() {
        let text = "cash 300\nmobile lots\nhas rocket\nhas umbrella\n\nbroken\nlent horse\nwaits finish\ndays -4\nslept 5 far 2\nslept 1000000000 0 0\nnoise 7\n";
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
