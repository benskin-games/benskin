//! A full working day, played by a rider with a fixed way of deciding.

use fastrand::Rng;

use crate::{
    Outcome,
    checkpoint::{self, Fault, Officer, Response},
    colleagues::Respect,
    comfort::Comfort,
    crash::{Crash, Obstacle},
    pair,
    parts::{Broken, Part},
    passenger::{self, BanditResponse, RunawayResponse},
    riding::TOP_SPEED,
    shop::{self, Item, Kit},
    shortcut::Temper,
    tariffs::Tariffs,
    wallet::{Pays, Wallet},
    weather::{Sky, Weather},
};

mod average;
mod others;
mod second;
mod shortcuts;

pub use average::{average_net, average_net_in, average_net_in_a_row};
pub use others::Manners;
use others::{Others, Search};
pub use second::SecondClient;
pub use shortcuts::Shortcuts;

/// Quality of the average road, from bad to good.
const USUAL_ROAD: f32 = 0.5;
const BANDIT_CHANCE: f32 = 0.07;
const SECOND_CLIENT_CHANCE: f32 = 0.35;
const CATCH_CHANCE: f32 = 0.6;
/// How often a colleague helps to catch a client who fled.
const CATCH_CHANCE_TOGETHER: f32 = 0.85;
const CLUE_READING_CHANCE: f32 = 0.8;
/// The same at a check that nobody warned about: there is less time to look at the officers.
const CLUE_READING_CHANCE_IN_A_HURRY: f32 = 0.6;
const ROUGH_ROAD_CHANCE: f32 = 0.25;
const ROUGH_ROAD_CHANCE_IN_THE_RAIN: f32 = 0.35;
const CARELESS_CHANCE: f32 = 0.3;
const BUMPS_ON_A_ROUGH_ROAD: u32 = 6;
const RIDES_BETWEEN_DEPOSITS: u32 = 4;
/// Keeps the sky apart from what happens on the road, which has the same seed.
const SKY_SEED: u64 = 0x5EED_0F5C_1E5A_11AD;
/// Keeps refusals apart too, so shelter never changes what happens on the road.
const REFUSAL_SEED: u64 = 0x0DD5_EED0_FC11_E575;
/// Keeps broken parts apart as well.
const PARTS_SEED: u64 = 0xB0C4_E17A_5EED_0069;
/// And the yards of strangers.
const YARDS_SEED: u64 = 0x5AFE_C0DE_4A2D_0199;
/// Keeps second clients apart as well.
const PAIR_SEED: u64 = 0x2C11_E475_5EED_0198;
/// Chance that the driver crashes on a ride, into any obstacle, at half of the top speed or more.
const CRASH_CHANCE: f32 = 0.02;
/// Share of the day after which it is dark: about 18:30, on a day from 7:00 to 22:00.
const NIGHTFALL: f32 = 0.77;

/// How a simulated rider decides.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Rider {
    /// Stops at every checkpoint.
    AlwaysStops,
    /// Bargains at every checkpoint.
    AlwaysNegotiates,
    /// Flees every checkpoint.
    AlwaysFlees,
    /// Reads the clues, and is wrong one time in five.
    ReadsClues,
    /// Turns off before every checkpoint, onto a bad road around it. Stops for a second officer.
    AlwaysTurnsOff,
    /// Turns off as well, and reads the clues of a second officer.
    TurnsOffThenReads,
}

impl Rider {
    /// Every way of deciding.
    pub const ALL: [Self; 6] = [
        Self::AlwaysStops,
        Self::AlwaysNegotiates,
        Self::AlwaysFlees,
        Self::ReadsClues,
        Self::AlwaysTurnsOff,
        Self::TurnsOffThenReads,
    ];

    fn turns_off(self) -> bool {
        matches!(self, Self::AlwaysTurnsOff | Self::TurnsOffThenReads)
    }

    /// The answer to an officer whom they meet.
    fn at_checkpoint(self, officer: Officer, warned: bool, rng: &mut Rng) -> Response {
        let reads = if warned { CLUE_READING_CHANCE } else { CLUE_READING_CHANCE_IN_A_HURRY };
        match self {
            Self::AlwaysStops | Self::AlwaysTurnsOff => Response::Stop,
            Self::AlwaysNegotiates => Response::Negotiate,
            Self::AlwaysFlees => Response::Flee,
            Self::ReadsClues | Self::TurnsOffThenReads if rng.f32() >= reads => Response::Stop,
            Self::ReadsClues | Self::TurnsOffThenReads => match officer {
                Officer::Honest => Response::Stop,
                Officer::Corrupt => Response::Negotiate,
                Officer::Impostor => Response::Flee,
            },
        }
    }
}

/// A simulated rider, with the bike, the money and the plans they start the day with.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Driver {
    /// How they decide.
    pub rider: Rider,
    /// What is already on the bike.
    pub kit: Kit,
    /// The money left from the day before.
    pub wallet: Wallet,
    /// What they buy as soon as they have the money.
    pub buys: Option<Item>,
    /// The parts that are broken in the morning.
    pub broken: Broken,
    /// Whether they repair the bike as soon as they have the money. The others wait for the
    /// evening.
    pub repairs_at_once: bool,
    /// Whether they ride in the rain without switching the headlamp on.
    pub forgets_the_light: bool,
    /// How they treat the other riders.
    pub manners: Manners,
    /// What the other riders think of them in the morning.
    pub respect: Respect,
    /// When they ride through a stranger's yard.
    pub shortcuts: Shortcuts,
    /// How the owners of those yards feel about them.
    pub owners: [Temper; shortcuts::OWNERS],
    /// Whether they take a second client along.
    pub second: SecondClient,
}

impl From<Rider> for Driver {
    /// A bare bike, no money, and no purchase.
    fn from(rider: Rider) -> Self {
        Self {
            rider,
            kit: Kit::default(),
            wallet: Wallet::default(),
            buys: None,
            broken: Broken::default(),
            repairs_at_once: false,
            forgets_the_light: false,
            manners: Manners::default(),
            respect: Respect::default(),
            shortcuts: Shortcuts::Never,
            owners: Default::default(),
            second: SecondClient::Never,
        }
    }
}

/// How a day ended.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DayReport {
    /// Rides finished before nightfall.
    pub rides: u32,
    /// What the day added to the wallet, or took from it, in FCFA. Fuel, fines, repairs,
    /// purchases and the owner's fee are paid.
    pub net: i64,
    /// What is on the bike in the evening.
    pub kit: Kit,
    /// The money in the evening. It is a debt when the driver could not pay everything.
    pub wallet: Wallet,
    /// What the other riders think of the driver in the evening.
    pub respect: Respect,
    /// How the owners of the yards feel the next morning.
    pub owners: [Temper; shortcuts::OWNERS],
}

fn random_officer(rng: &mut Rng) -> Officer {
    Officer::picked(f32::from(rng.u8(0..10)) / 10.0)
}

/// A client on arrival, on a bike with this many clients. Drivers here differ by how they decide,
/// not by how they ride.
fn on_arrival(
    rng: &mut Rng,
    weather: Weather,
    sheltered: bool,
    broken: Broken,
    turned_off: bool,
    is_dark: bool,
    clients: usize,
) -> Comfort {
    let chance = match weather {
        _ if turned_off => 1.0,
        Weather::Rain => ROUGH_ROAD_CHANCE_IN_THE_RAIN,
        Weather::Dry | Weather::StrongSun => ROUGH_ROAD_CHANCE,
    };
    let rough = rng.f32() < chance * broken.holes_hit(is_dark);
    let careless = rng.f32() < CARELESS_CHANCE;
    let mut client = Comfort::with_patience(
        weather.patience(sheltered) * broken.patience() * pair::patience(clients),
    );
    for _ in 0..BUMPS_ON_A_ROUGH_ROAD {
        let hardest = if rough && careless { 4.0 } else { 1.5 };
        client.jolt(pair::felt(rng.f32() * hardest, clients));
    }
    client
}

fn apply(outcome: Outcome, wallet: &mut Wallet, elapsed: &mut u32) {
    wallet.settle(outcome);
    *elapsed += outcome.delay;
}

/// Plays one day, under the weather of its seed. The same seed always gives the same day.
#[must_use]
pub fn play(driver: impl Into<Driver>, tariffs: &Tariffs, seed: u64) -> DayReport {
    play_under(&Sky::of_day(seed ^ SKY_SEED, tariffs.time.day), driver, tariffs, seed)
}

/// Plays one day under a chosen sky.
#[must_use]
pub fn play_under(sky: &Sky, driver: impl Into<Driver>, tariffs: &Tariffs, seed: u64) -> DayReport {
    let driver = driver.into();
    let Driver {
        rider, mut kit, mut wallet, buys, mut broken, repairs_at_once, mut owners, ..
    } = driver;
    let morning = wallet.total();
    let mut rng = Rng::with_seed(seed);
    let mut refusals = Rng::with_seed(seed ^ REFUSAL_SEED);
    let mut parts = Rng::with_seed(seed ^ PARTS_SEED);
    let mut others = Others::new(driver.manners, driver.respect, seed);
    let mut yards = Rng::with_seed(seed ^ YARDS_SEED);
    let mut waves = Rng::with_seed(seed ^ PAIR_SEED);
    let mut elapsed = 0;
    let mut rides = 0;

    loop {
        let weather = sky.at(elapsed);
        let sheltered = kit.has(Item::Umbrella);
        let ride = (weather.ride_time(&tariffs.time) as f32 / broken.top_speed()) as u32;
        if elapsed + ride > tariffs.time.day {
            break;
        }
        if weather.refuses(sheltered, refusals.f32()) {
            elapsed += tariffs.time.refusal;
            continue;
        }
        let ride = match others.take_the_client() {
            Search::Alone => ride,
            Search::Won => ride - tariffs.time.saved_by_a_crowd.min(ride / 2),
            Search::Lost => {
                elapsed += tariffs.time.next_client;
                continue;
            }
        };
        let is_dark = elapsed as f32 > NIGHTFALL * tariffs.time.day as f32;
        elapsed += ride + others.stop_for_one_in_trouble(&tariffs.time);
        rides += 1;
        wallet.pay(tariffs.costs.fuel_per_ride);

        let way = &driver.shortcuts;
        let ridden = way.ride(&mut owners, &mut yards, tariffs, &mut wallet, &mut elapsed);
        elapsed -= ridden.saved;

        let pair = driver.second.next(&mut waves, tariffs.time.board);
        let clients = 1 + usize::from(pair.is_some());
        let mut turned_off = false;
        let has_light = !driver.forgets_the_light && !broken.has(Part::Headlamp);
        let lacks_light = checkpoint::lacks_light(weather, has_light);
        let chance = broken.checkpoint_chance(checkpoint::chance_on(USUAL_ROAD));
        if rng.f32() < checkpoint::chance_for(chance, lacks_light) && !ridden.avoids_check {
            // Without a warning, it is too late to turn off.
            let warned = others.help();
            if warned && rider.turns_off() {
                turned_off = true;
                apply(checkpoint::go_around(&tariffs.time), &mut wallet, &mut elapsed);
            }
            if !turned_off || checkpoint::second_waits(rng.f32()) {
                let officer = random_officer(&mut rng);
                let response = rider.at_checkpoint(officer, warned && !turned_off, &mut rng);
                let papers_valid = checkpoint::papers_are_valid(rng.f32());
                let fault = Fault::found(papers_valid, clients, lacks_light);
                let escaped = checkpoint::gets_away(rng.f32());
                let tariffs = &tariffs.checkpoint;
                let outcome = checkpoint::resolve(officer, response, fault, escaped, tariffs);
                apply(outcome, &mut wallet, &mut elapsed);
            }
        }

        let sits = |rng: &mut Rng| {
            let rough = turned_off || ridden.shaken;
            on_arrival(rng, weather, sheltered, broken, rough, is_dark, clients)
        };
        let mut second = pair.map(|pair| (pair, sits(&mut waves)));
        if rng.f32() < BANDIT_CHANCE {
            let suspicious = rng.f32() < CLUE_READING_CHANCE;
            let response =
                if suspicious { BanditResponse::Refuse } else { BanditResponse::Continue };
            apply(passenger::resolve_bandit(response, tariffs), &mut wallet, &mut elapsed);
        } else if passenger::plans_to_flee(rng.f32()) {
            let other_client = rng.f32() < SECOND_CLIENT_CHANCE || pair.is_some();
            let response =
                if other_client { RunawayResponse::LetGo } else { RunawayResponse::Chase };
            let catches = if others.help() { CATCH_CHANCE_TOGETHER } else { CATCH_CHANCE };
            let caught = rng.f32() < catches;
            let outcome = passenger::resolve_runaway(response, caught, other_client, tariffs);
            wallet.cash += outcome.recovered - outcome.tip_lost;
            elapsed += outcome.delay;
        } else {
            let mut first = sits(&mut rng);
            if let Some((pair, second)) = &mut second {
                pair.ride(&mut first, second);
            }
            wallet.cash += first.mood().payment(&tariffs.income);
        }
        if let Some((pair, second)) = second {
            elapsed += pair.delay();
            wallet.pay(tariffs.costs.fuel_per_ride);
            if !passenger::plans_to_flee(waves.f32()) {
                wallet.cash += second.mood().payment(&tariffs.income);
            }
        }

        if parts.f32() < CRASH_CHANCE * broken.holes_hit(is_dark) {
            broken = broken.and(crash(&mut parts, clients));
        }
        if repairs_at_once && let Some(visit) = broken.repair(Pays::Both, &mut wallet, tariffs) {
            elapsed += visit.delay;
        }

        if rides % RIDES_BETWEEN_DEPOSITS == 0
            && let Some(visit) = wallet.deposit(tariffs)
        {
            elapsed += visit.delay;
        }

        if let Some(item) = buys
            && let Ok(visit) = shop::buy(item, Pays::Both, &mut kit, &mut wallet, tariffs)
        {
            elapsed += visit.delay;
        }
    }

    broken.repair_overnight(&mut wallet, tariffs);
    wallet.end_the_day(tariffs);
    owners.iter_mut().for_each(Temper::sleep);
    DayReport { rides, net: wallet.total() - morning, kit, wallet, respect: others.respect, owners }
}

/// What a crash with this many clients on board breaks.
fn crash(rng: &mut Rng, clients: usize) -> Broken {
    let obstacle = Obstacle::ALL[rng.usize(..Obstacle::ALL.len())];
    let closing = TOP_SPEED * (0.5 + 0.5 * rng.f32());
    let crash = Crash { obstacle, closing, clients: clients as u8 };
    crash.breaks(rng.f32(), std::array::from_fn(|_| rng.f32()))
}

/// Plays days in a row, with the seeds that follow `first_seed`. What is on the bike and
/// in the wallet in the evening is still there the next morning, a debt included. So is what the
/// other riders think.
#[must_use]
pub fn play_in_a_row(
    driver: impl Into<Driver>,
    tariffs: &Tariffs,
    first_seed: u64,
    days: u32,
) -> Vec<DayReport> {
    let mut driver = driver.into();
    (0..u64::from(days))
        .map(|day| {
            let report = play(driver, tariffs, first_seed + day);
            driver.kit = report.kit;
            driver.wallet = report.wallet;
            driver.respect = report.respect;
            driver.owners = report.owners;
            report
        })
        .collect()
}

#[cfg(test)]
mod tests;
