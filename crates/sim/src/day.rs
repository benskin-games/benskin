//! A full working day, played by a rider with a fixed way of deciding.

use fastrand::Rng;

mod night;
mod parking;

pub use night::Sleeps;
use parking::{Away, Parking};
pub use parking::{Habit, Parks};

use crate::{
    Outcome,
    bandit::Payment,
    checkpoint::{self, Fault, Officer},
    colleagues::Respect,
    comfort::Comfort,
    drench::refuses,
    fallen_pole::Down,
    pair,
    parts::{Broken, Part},
    passenger::{self, RunawayResponse},
    shop::{self, Item, Kit},
    shortcut::Temper,
    tariffs::Tariffs,
    theft::loan::Loan,
    wallet::{Pays, Wallet},
    weather::{Sky, Weather},
};

mod average;
mod drinks;
mod looks;
mod moving;
mod others;
mod poles;
mod rider;
mod second;
mod shortcuts;
mod strangers;
mod ways;

pub use average::{average_net, average_net_in, average_net_in_a_row, play_in_a_row};
pub use drinks::Drinks;
use looks::Looks;
pub use looks::{Care, Washes};
pub use moving::Moves;
pub use others::Manners;
use others::{Others, Search};
pub use poles::FallenPole;
pub use rider::Rider;
pub use second::SecondClient;
pub use shortcuts::Shortcuts;
pub use strangers::Trust;
use strangers::{Meeting, STRANGER_SEED};
use ways::Wish;

/// Quality of the average road, from bad to good.
const USUAL_ROAD: f32 = 0.5;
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
/// Keeps second clients apart as well.
const PAIR_SEED: u64 = 0x2C11_E475_5EED_0198;
/// Chance that the driver crashes on a usual ride, into any obstacle, at half of the top speed or more.
const CRASH_CHANCE: f32 = 0.02;
/// Share of the day after which it is dark: about 18:30, on a day from 7:00 to 22:00.
const NIGHTFALL: f32 = 0.77;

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
    /// evening. Nobody repairs on credit.
    pub repairs_at_once: bool,
    /// How they look after the parked bike.
    pub habit: Habit,
    /// Where the bike sleeps. Without an answer, the night is left out.
    pub sleeps: Option<Sleeps>,
    /// Which bike they start the day with.
    pub loan: Loan,
    /// Whether they ride in the rain without switching the headlamp on.
    pub forgets_the_light: bool,
    /// How they treat the other riders.
    pub manners: Manners,
    /// What the other riders think of them in the morning.
    pub respect: Respect,
    /// What they do with a stranger who wants a ride.
    pub trust: Trust,
    /// When they ride through a stranger's yard.
    pub shortcuts: Shortcuts,
    /// How the owners of those yards feel about them.
    pub owners: [Temper; shortcuts::OWNERS],
    /// Whether they take a second client along.
    pub second: SecondClient,
    /// How often they stop at a bar.
    pub drinks: Drinks,
    /// What they do with someone who moves house.
    pub moves: Moves,
    /// How clean the bike is, and for whom.
    pub care: Care,
    /// What they do about a fallen pole.
    pub pole: FallenPole,
    /// The pole that closes a street in the morning.
    pub closed: Option<Down>,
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
    /// The parts that are still broken, because the money was not enough.
    pub broken: Broken,
    /// The money in the evening. It is a debt when the driver could not pay everything.
    pub wallet: Wallet,
    /// Which bike the driver has in the evening.
    pub loan: Loan,
    /// How many bikes were stolen from the driver.
    pub stolen: u32,
    /// What the other riders think of the driver in the evening.
    pub respect: Respect,
    /// How the owners of the yards feel the next morning.
    pub owners: [Temper; shortcuts::OWNERS],
    /// The pole that still closes a street the next morning.
    pub closed: Option<Down>,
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
        client.jolt(broken.felt(pair::felt(rng.f32() * hardest, clients)));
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
        rider,
        mut kit,
        mut wallet,
        buys,
        mut broken,
        repairs_at_once,
        mut owners,
        mut closed,
        ..
    } = driver;
    let morning = wallet.total();
    let mut rng = Rng::with_seed(seed);
    let mut refusals = Rng::with_seed(seed ^ REFUSAL_SEED);
    let mut parts = Rng::with_seed(seed ^ PARTS_SEED);
    let mut parking = Parking::new(driver.habit, driver.loan, seed);
    let mut others = Others::new(driver.manners, driver.respect, seed);
    let mut strangers = Rng::with_seed(seed ^ STRANGER_SEED);
    let mut yards = Rng::with_seed(seed ^ shortcuts::YARDS_SEED);
    let mut waves = Rng::with_seed(seed ^ PAIR_SEED);
    let mut movers = moving::dice(seed);
    let mut wishes = ways::dice(seed);
    let mut poles = Rng::with_seed(seed ^ poles::POLES_SEED);
    let mut looks = Looks::new(driver.care, seed);
    let mut elapsed = 0;
    let mut rides = 0;
    let mut bar = drinks::Bar::default();

    let works = tariffs.time.day - driver.sleeps.map_or(0, |sleeps| sleeps.way(tariffs));
    loop {
        let weather = sky.at(elapsed);
        let sheltered = kit.shelters_from(weather);
        let wish = Wish::rolled(&mut wishes);
        let ride = ((weather.ride_time(&tariffs.time) as f32 + wish.way.seconds)
            / (broken.pace() * parking.loan.top_speed())) as u32;
        if elapsed + ride > works {
            break;
        }
        if refuses(weather, sky.rainfall(elapsed), sheltered, refusals.f32()) {
            elapsed += tariffs.time.refusal;
            continue;
        }
        let pays_for = |way| Wish { way, ..wish }.fare(tariffs, weather, elapsed);
        if let Some(moved) = driver.moves.next(&mut movers, tariffs, pays_for) {
            wallet.cash += moved.earned;
            elapsed += moved.seconds + ride / 2;
            rides += 1;
            continue;
        }
        let stranger = Meeting::rolled(&mut strangers);
        if let Some(refusal) = stranger.and_then(|it| it.refused(driver.trust, tariffs)) {
            apply(refusal, &mut wallet, &mut elapsed);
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
        let starts = elapsed;
        let pays = |wish: &Wish| wish.fare(tariffs, weather, starts);
        let (fare, exposure) = (pays(&wish), wish.exposure(tariffs));
        let now = (ways::hour(starts, tariffs), weather);
        let fare = looks.pays(fare, now, tariffs, (&mut wallet, &mut elapsed));
        elapsed += ride + others.stop_for_one_in_trouble(&tariffs.time);
        rides += 1;
        let drunk = bar.drunk_at(starts);
        wallet.pay(tariffs.costs.fuel_per_ride);

        let way = &driver.shortcuts;
        let ridden =
            way.ride(&mut owners, &mut yards, exposure, tariffs, &mut wallet, &mut elapsed);
        elapsed -= ridden.saved;
        driver.pole.ride(&mut closed, &mut poles, tariffs, &mut wallet, &mut elapsed);

        // A stranger rides alone.
        let pair = driver.second.next(&mut waves, (&wish, exposure), pays, &tariffs.time);
        let pair = pair.filter(|_| stranger.is_none());
        let clients = 1 + usize::from(pair.is_some());
        let mut turned_off = false;
        let has_light = !driver.forgets_the_light && !broken.has(Part::Headlamp);
        let lacks_light = checkpoint::lacks_light(weather, has_light);
        let chance =
            broken.checkpoint_chance(checkpoint::chance_on(USUAL_ROAD) * exposure, is_dark);
        let chance = drunk.check_chance(checkpoint::chance_for(chance, lacks_light));
        if rng.f32() < chance && !ridden.avoids_check {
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
                let fault = Fault::found(papers_valid, clients, lacks_light, drunk);
                let escaped = checkpoint::gets_away(rng.f32(), drunk);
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
        let mut payment = Payment::ByMood;
        if let Some(meeting) = stranger {
            let (outcome, paid) = meeting.ends(driver.trust, tariffs);
            apply(outcome, &mut wallet, &mut elapsed);
            payment = paid;
        }
        if payment == Payment::Nothing {
            // A bandit, or someone who was left on the way.
        } else if payment == Payment::FareOnly {
            wallet.cash += fare.price;
        } else if passenger::plans_to_flee(rng.f32()) {
            let other_client = rng.f32() < SECOND_CLIENT_CHANCE || pair.is_some();
            let response =
                if other_client { RunawayResponse::LetGo } else { RunawayResponse::Chase };
            let catches = if others.help() { CATCH_CHANCE_TOGETHER } else { CATCH_CHANCE };
            let caught = rng.f32() < catches;
            let outcome =
                passenger::resolve_runaway(response, caught, other_client, fare.price, tariffs);
            wallet.cash += outcome.recovered - outcome.tip_lost;
            elapsed += outcome.delay;
        } else {
            let mut first = sits(&mut rng);
            if let Some((pair, second)) = &mut second {
                pair.ride(&mut first, second);
            }
            wallet.cash += first.mood().payment(fare);
            looks.ends(first.mood(), weather);
        }
        if let Some((pair, second)) = second {
            elapsed += pair.delay();
            wallet.pay(tariffs.costs.fuel_per_ride);
            if !passenger::plans_to_flee(waves.f32()) {
                wallet.cash += second.mood().payment(pair.fare());
            }
        }

        if parts.f32() < drunk.crash_chance(CRASH_CHANCE * exposure * broken.holes_hit(is_dark)) {
            let crash = poles::crash(&mut parts, clients);
            broken = broken.and(crash.breaks(parts.f32(), std::array::from_fn(|_| parts.f32())));
            if poles::knocks_over(crash, &mut poles) {
                closed = Some(Down::default());
            }
        }
        if repairs_at_once && let Some(visit) = broken.repair(Pays::Both, &mut wallet, tariffs) {
            elapsed += visit.delay;
            let away = Away { seconds: visit.delay, is_dark };
            elapsed += parking.leave(away, &mut kit, &mut broken, &mut wallet, tariffs);
        }
        elapsed += bar.visit(driver.drinks, rides, elapsed, &mut wallet, tariffs);
        if rides % RIDES_BETWEEN_DEPOSITS == 0
            && let Some(visit) = wallet.deposit(tariffs)
        {
            elapsed += visit.delay;
            let away = Away { seconds: visit.delay, is_dark };
            elapsed += parking.leave(away, &mut kit, &mut broken, &mut wallet, tariffs);
        }

        if let Some(item) = buys
            && let Ok(visit) = shop::buy(item, Pays::Both, &mut kit, &mut wallet, tariffs)
        {
            elapsed += visit.delay;
            let away = Away { seconds: visit.delay, is_dark };
            elapsed += parking.leave(away, &mut kit, &mut broken, &mut wallet, tariffs);
        }
    }

    broken.repair(Pays::Both, &mut wallet, tariffs);
    wallet.end_the_day(tariffs);
    parking.buy_back_in_the_evening(&mut kit, &mut wallet, tariffs);
    if let Some(sleeps) = driver.sleeps {
        parking.sleep(sleeps, seed, (&mut kit, &mut broken), &mut wallet, tariffs);
    }
    let Parking { loan, stolen, .. } = parking;
    owners.iter_mut().for_each(Temper::sleep);
    let (respect, net) = (others.respect, wallet.total() - morning);
    let closed = closed.and_then(Down::sleep);
    DayReport { rides, net, kit, broken, wallet, respect, loan, stolen, owners, closed }
}

#[cfg(test)]
mod tests;
