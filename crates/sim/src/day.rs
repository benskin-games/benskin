//! A full working day, played by a rider with a fixed way of deciding.

use fastrand::Rng;

use crate::{
    Outcome,
    checkpoint::{self, Fault, Officer, Response},
    comfort::{Comfort, Mood},
    crash::{Crash, Obstacle},
    parts::Broken,
    passenger::{self, BanditResponse, RunawayResponse},
    riding::TOP_SPEED,
    shop::{self, Item, Kit},
    tariffs::Tariffs,
    wallet::{Pays, Wallet},
    weather::{Sky, Weather},
};

/// Quality of the average road, from bad to good.
const USUAL_ROAD: f32 = 0.5;
const BANDIT_CHANCE: f32 = 0.07;
const SECOND_CLIENT_CHANCE: f32 = 0.35;
const CATCH_CHANCE: f32 = 0.6;
const CLUE_READING_CHANCE: f32 = 0.8;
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
    fn at_checkpoint(self, officer: Officer, rng: &mut Rng) -> Response {
        match self {
            Self::AlwaysStops | Self::AlwaysTurnsOff => Response::Stop,
            Self::AlwaysNegotiates => Response::Negotiate,
            Self::AlwaysFlees => Response::Flee,
            Self::ReadsClues | Self::TurnsOffThenReads if rng.f32() >= CLUE_READING_CHANCE => {
                Response::Stop
            }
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
}

fn random_officer(rng: &mut Rng) -> Officer {
    Officer::picked(f32::from(rng.u8(0..10)) / 10.0)
}

/// Mood on arrival. Drivers here differ by how they decide, not by how they ride.
fn mood_on_arrival(
    rng: &mut Rng,
    weather: Weather,
    sheltered: bool,
    broken: Broken,
    turned_off: bool,
    is_dark: bool,
) -> Mood {
    let chance = match weather {
        _ if turned_off => 1.0,
        Weather::Rain => ROUGH_ROAD_CHANCE_IN_THE_RAIN,
        Weather::Dry | Weather::StrongSun => ROUGH_ROAD_CHANCE,
    };
    let rough = rng.f32() < chance * broken.holes_hit(is_dark);
    let careless = rng.f32() < CARELESS_CHANCE;
    let mut client = Comfort::with_patience(weather.patience(sheltered) * broken.patience());
    for _ in 0..BUMPS_ON_A_ROUGH_ROAD {
        let hardest = if rough && careless { 4.0 } else { 1.5 };
        client.jolt(rng.f32() * hardest);
    }
    client.mood()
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
    let Driver { rider, mut kit, mut wallet, buys, mut broken, repairs_at_once, .. } = driver;
    let morning = wallet.total();
    let mut rng = Rng::with_seed(seed);
    let mut refusals = Rng::with_seed(seed ^ REFUSAL_SEED);
    let mut parts = Rng::with_seed(seed ^ PARTS_SEED);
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
        let is_dark = elapsed as f32 > NIGHTFALL * tariffs.time.day as f32;
        elapsed += ride;
        rides += 1;
        wallet.pay(tariffs.costs.fuel_per_ride);

        let mut turned_off = false;
        let has_light = !driver.forgets_the_light && !broken.has(Part::Headlamp);
        let lacks_light = checkpoint::lacks_light(weather, has_light);
        let chance = broken.checkpoint_chance(checkpoint::chance_on(USUAL_ROAD));
        if rng.f32() < checkpoint::chance_for(chance, lacks_light) {
            if rider.turns_off() {
                turned_off = true;
                apply(checkpoint::go_around(&tariffs.time), &mut wallet, &mut elapsed);
            }
            if !turned_off || checkpoint::second_waits(rng.f32()) {
                let officer = random_officer(&mut rng);
                let response = rider.at_checkpoint(officer, &mut rng);
                let papers_valid = checkpoint::papers_are_valid(rng.f32());
                let fault = Fault::found(papers_valid, lacks_light);
                let escaped = checkpoint::gets_away(rng.f32());
                let tariffs = &tariffs.checkpoint;
                let outcome = checkpoint::resolve(officer, response, fault, escaped, tariffs);
                apply(outcome, &mut wallet, &mut elapsed);
            }
        }

        if rng.f32() < BANDIT_CHANCE {
            let suspicious = rng.f32() < CLUE_READING_CHANCE;
            let response =
                if suspicious { BanditResponse::Refuse } else { BanditResponse::Continue };
            apply(passenger::resolve_bandit(response, tariffs), &mut wallet, &mut elapsed);
        } else if passenger::plans_to_flee(rng.f32()) {
            let other_client = rng.f32() < SECOND_CLIENT_CHANCE;
            let response =
                if other_client { RunawayResponse::LetGo } else { RunawayResponse::Chase };
            let caught = rng.f32() < CATCH_CHANCE;
            let outcome = passenger::resolve_runaway(response, caught, other_client, tariffs);
            wallet.cash += outcome.recovered - outcome.tip_lost;
            elapsed += outcome.delay;
        } else {
            wallet.cash +=
                mood_on_arrival(&mut rng, weather, sheltered, broken, turned_off, is_dark)
                    .payment(&tariffs.income);
        }

        if parts.f32() < CRASH_CHANCE * broken.holes_hit(is_dark) {
            broken = broken.and(crash(&mut parts));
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
    DayReport { rides, net: wallet.total() - morning, kit, wallet }
}

/// What a crash with a client on board breaks.
fn crash(rng: &mut Rng) -> Broken {
    let obstacle = Obstacle::ALL[rng.usize(..Obstacle::ALL.len())];
    let closing = TOP_SPEED * (0.5 + 0.5 * rng.f32());
    let crash = Crash { obstacle, closing, clients: 1 };
    crash.breaks(rng.f32(), std::array::from_fn(|_| rng.f32()))
}

/// Plays days in a row, with the seeds that follow `first_seed`. What is on the bike and
/// in the wallet in the evening is still there the next morning, a debt included.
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
            report
        })
        .collect()
}

/// Average net result over many days, in FCFA.
#[must_use]
pub fn average_net(driver: impl Into<Driver>, tariffs: &Tariffs, days: u32) -> i64 {
    let driver = driver.into();
    average(days, |seed| play(driver, tariffs, seed))
}

/// Average net result over many days of the same weather, in FCFA.
#[must_use]
pub fn average_net_in(
    weather: Weather,
    driver: impl Into<Driver>,
    tariffs: &Tariffs,
    days: u32,
) -> i64 {
    let (sky, driver) = (Sky::always(weather), driver.into());
    average(days, |seed| play_under(&sky, driver, tariffs, seed))
}

fn average(days: u32, play: impl Fn(u64) -> DayReport) -> i64 {
    if days == 0 {
        return 0;
    }
    let total: i64 = (0..days).map(|day| play(u64::from(day)).net).sum();
    total / i64::from(days)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::parts::Part;

    /// Everyone who does the same at each check.
    const REFLEXES: [Rider; 4] =
        [Rider::AlwaysStops, Rider::AlwaysNegotiates, Rider::AlwaysFlees, Rider::AlwaysTurnsOff];

    #[test]
    fn same_seed_gives_the_same_day() {
        let tariffs = Tariffs::shipped().unwrap();
        assert_eq!(play(Rider::ReadsClues, &tariffs, 7), play(Rider::ReadsClues, &tariffs, 7));
    }

    #[test]
    fn no_fixed_reflex_beats_reading_the_clues() {
        let tariffs = Tariffs::shipped().unwrap();
        let reader = average_net(Rider::ReadsClues, &tariffs, 5_000);
        for rider in REFLEXES {
            let net = average_net(rider, &tariffs, 5_000);
            assert!(net < reader, "{rider:?} earns {net}, reading the clues earns {reader}");
        }
    }

    #[test]
    fn no_fixed_reflex_earns_more_than_85_percent_of_reading_the_clues() {
        let tariffs = Tariffs::shipped().unwrap();
        let reader = average_net(Rider::ReadsClues, &tariffs, 5_000);
        assert!(reader > 0, "reading the clues must earn something, earns {reader}");
        for rider in REFLEXES {
            let net = average_net(rider, &tariffs, 5_000);
            assert!(
                net * 100 <= reader * 85,
                "{rider:?} earns {net}, more than 85% of {reader} (reading the clues)"
            );
        }
    }

    /// The second officer on the way around is what keeps this true.
    #[test]
    fn turning_off_every_time_earns_less_than_reading_the_clues_at_the_check() {
        let tariffs = Tariffs::shipped().unwrap();
        let [turns_off, reader] = [Rider::TurnsOffThenReads, Rider::ReadsClues]
            .map(|it| average_net(it, &tariffs, 5_000));
        assert!(0 < turns_off && turns_off < reader, "{turns_off}, reading earns {reader}");
    }

    #[test]
    fn the_way_around_a_check_costs_money_through_its_time_and_its_bad_road() {
        let tariffs = Tariffs::shipped().unwrap();
        let mut free = tariffs.clone();
        free.time.detour = 0;
        let [net, without_time] =
            [&tariffs, &free].map(|it| average_net(Rider::AlwaysTurnsOff, it, 5_000));
        assert!(net < without_time, "{net}, {without_time} with a detour that takes no time");
        let mut rng = Rng::with_seed(7);
        let mut happy = |turned_off| {
            (0..5_000)
                .filter(|_| {
                    let broken = Broken::default();
                    mood_on_arrival(&mut rng, Weather::Dry, false, broken, turned_off, false)
                        == Mood::Calm
                })
                .count()
        };
        let (around, straight) = (happy(true), happy(false));
        assert!(around * 10 < straight * 9, "{around} happy clients, {straight} without a detour");
    }

    /// The net of the clue reader on a day that starts with these parts broken.
    fn net_with(broken: Broken, repairs_at_once: bool) -> i64 {
        let tariffs = Tariffs::shipped().unwrap();
        let driver = Driver { broken, repairs_at_once, ..Rider::ReadsClues.into() };
        average_net(driver, &tariffs, 5_000)
    }

    #[test]
    fn a_broken_bike_does_not_ruin_the_day() {
        for part in Part::ALL {
            for repairs_at_once in [true, false] {
                let net = net_with(Broken::default().with(part), repairs_at_once);
                assert!(net > 0, "{part:?} broken, repairs at once: {repairs_at_once}, net {net}");
            }
        }
    }

    #[test]
    fn two_broken_parts_do_not_ruin_the_day() {
        for first in Part::ALL {
            for second in Part::ALL.into_iter().filter(|&part| part != first) {
                let net = net_with(Broken::default().with(first).with(second), true);
                assert!(net > 0, "{first:?} and {second:?} broken, net {net}");
            }
        }
    }

    #[test]
    fn repairing_at_once_beats_waiting_for_the_evening() {
        let wreck = Broken::default().with(Part::Mudguard).with(Part::Seat).with(Part::Mirror);
        let (at_once, evening) = (net_with(wreck, true), net_with(wreck, false));
        assert!(at_once > evening, "{at_once} at once, {evening} in the evening");
    }

    /// Even a bike with every part broken, and no repair before the evening, keeps earning.
    #[test]
    fn a_bike_with_every_part_broken_still_finishes_most_of_its_rides() {
        let tariffs = Tariffs::shipped().unwrap();
        let rides = |broken| -> u32 {
            let driver = Driver { broken, repairs_at_once: false, ..Rider::ReadsClues.into() };
            (0..500).map(|seed| play(driver, &tariffs, seed).rides).sum()
        };
        let (whole, wreck) = (rides(Broken::default()), rides(Broken::ALL));
        assert!(wreck < whole && wreck * 4 > whole * 3, "{wreck} rides, {whole} on a whole bike");
    }

    #[test]
    fn each_part_that_acts_by_day_costs_more_than_its_repair() {
        let tariffs = Tariffs::shipped().unwrap();
        let whole = net_with(Broken::default(), false);
        for part in [Part::Mudguard, Part::Seat, Part::Mirror] {
            let net = net_with(Broken::default().with(part), false);
            let price = part.price(&tariffs.repairs);
            assert!(net + price < whole, "{part:?}: {net} and {price}, {whole} on a whole bike");
        }
    }

    #[test]
    fn riding_without_a_light_costs_money_in_the_rain_and_never_ruins_the_day() {
        let tariffs = Tariffs::shipped().unwrap();
        let careful = Driver::from(Rider::ReadsClues);
        let careless = Driver { forgets_the_light: true, ..careful };
        let nets =
            |weather| [careful, careless].map(|it| average_net_in(weather, it, &tariffs, DAYS));
        let [lit, unlit] = nets(Weather::Rain);
        assert!(0 < unlit && unlit * 10 < lit * 9, "{lit} with a light, {unlit} without");
        let [lit, unlit] = nets(Weather::Dry);
        assert_eq!(lit, unlit);
    }

    /// Only the last rides of the day are dark, so it costs little, and less than the repair.
    #[test]
    fn a_broken_headlamp_costs_something_at_night_and_does_not_ruin_the_day() {
        let whole = net_with(Broken::default(), false);
        let price = Part::Headlamp.price(&Tariffs::shipped().unwrap().repairs);
        let net = net_with(Broken::default().with(Part::Headlamp), false) + price;
        assert!(net < whole && net > whole / 2, "{net} before the repair, {whole} on a whole bike");
    }

    #[test]
    fn a_careful_rider_can_pay_the_owner() {
        let tariffs = Tariffs::shipped().unwrap();
        let net = average_net(Rider::ReadsClues, &tariffs, 5_000);
        assert!(net > 0, "average net is {net}");
    }

    #[test]
    fn the_reader_bargains_with_a_corrupt_officer() {
        let mut rng = Rng::with_seed(7);
        let draws = 10_000;
        let bargains = (0..draws)
            .filter(|_| {
                Rider::ReadsClues.at_checkpoint(Officer::Corrupt, &mut rng) == Response::Negotiate
            })
            .count();
        assert!(
            bargains * 100 > draws * 40,
            "{bargains} bargains in {draws} draws: the reader should bargain with a corrupt officer"
        );
    }

    #[test]
    fn the_reader_is_wrong_one_time_in_five() {
        // An impostor is fled when the clues are read right, and stopped when they are not.
        let mut rng = Rng::with_seed(7);
        let draws = 10_000;
        let wrong = (0..draws)
            .filter(|_| {
                Rider::ReadsClues.at_checkpoint(Officer::Impostor, &mut rng) == Response::Stop
            })
            .count();
        assert!(
            (1_500..=2_500).contains(&wrong),
            "{wrong} stops at an impostor in {draws} draws, expected about one in five"
        );
    }

    const WEATHERS: [Weather; 3] = [Weather::Dry, Weather::StrongSun, Weather::Rain];
    const DAYS: u32 = 5_000;

    fn with_an_umbrella() -> Driver {
        Driver { kit: Kit::default().with(Item::Umbrella), ..Rider::ReadsClues.into() }
    }

    #[test]
    fn reading_the_clues_wins_in_every_weather() {
        let tariffs = Tariffs::shipped().unwrap();
        for weather in WEATHERS {
            let reader = average_net_in(weather, Rider::ReadsClues, &tariffs, DAYS);
            for rider in [Rider::AlwaysStops, Rider::AlwaysNegotiates, Rider::AlwaysFlees] {
                let net = average_net_in(weather, rider, &tariffs, DAYS);
                assert!(net < reader, "{weather:?}: {rider:?} earns {net}, the reader {reader}");
            }
        }
    }

    #[test]
    fn every_weather_can_be_won_with_and_without_an_umbrella() {
        let tariffs = Tariffs::shipped().unwrap();
        for weather in WEATHERS {
            for driver in [Rider::ReadsClues.into(), with_an_umbrella()] {
                let net = average_net_in(weather, driver, &tariffs, DAYS);
                assert!(net > 0, "{weather:?}: {driver:?} earns {net}");
            }
        }
    }

    #[test]
    fn an_umbrella_earns_more_in_the_sun_and_in_the_rain() {
        let tariffs = Tariffs::shipped().unwrap();
        for weather in [Weather::StrongSun, Weather::Rain] {
            let bare = average_net_in(weather, Rider::ReadsClues, &tariffs, DAYS);
            let sheltered = average_net_in(weather, with_an_umbrella(), &tariffs, DAYS);
            assert!(sheltered > bare, "{weather:?}: {sheltered} with, {bare} without");
        }
    }

    #[test]
    fn a_refusal_takes_time_and_brings_no_ride_unless_there_is_shelter() {
        let mut tariffs = Tariffs::shipped().unwrap();
        tariffs.time.refusal = tariffs.time.day;
        let sky = Sky::always(Weather::StrongSun);
        let lost_days = |driver: Driver| {
            (0..100).filter(|&seed| play_under(&sky, driver, &tariffs, seed).rides == 0).count()
        };
        assert!(lost_days(Rider::ReadsClues.into()) > 0);
        assert_eq!(lost_days(with_an_umbrella()), 0);
    }

    #[test]
    fn shelter_keeps_clients_patient_even_when_a_refusal_takes_no_time() {
        let mut tariffs = Tariffs::shipped().unwrap();
        tariffs.time.refusal = 0;
        for weather in [Weather::StrongSun, Weather::Rain] {
            let bare = average_net_in(weather, Rider::ReadsClues, &tariffs, DAYS);
            let sheltered = average_net_in(weather, with_an_umbrella(), &tariffs, DAYS);
            assert!(sheltered > bare, "{weather:?}: {sheltered} with, {bare} without");
        }
    }

    #[test]
    fn rain_makes_the_road_rougher_even_with_an_umbrella() {
        let mut tariffs = Tariffs::shipped().unwrap();
        tariffs.time.saved_by_rain = 0;
        let dry = average_net_in(Weather::Dry, with_an_umbrella(), &tariffs, DAYS);
        let rain = average_net_in(Weather::Rain, with_an_umbrella(), &tariffs, DAYS);
        assert!(rain < dry, "{rain} in the rain, {dry} on a dry day");
    }

    #[test]
    fn an_umbrella_changes_nothing_on_a_dry_day() {
        let tariffs = Tariffs::shipped().unwrap();
        let sky = Sky::always(Weather::Dry);
        for seed in 0..100 {
            let bare = play_under(&sky, Rider::ReadsClues, &tariffs, seed);
            let sheltered = play_under(&sky, with_an_umbrella(), &tariffs, seed);
            assert_eq!((sheltered.rides, sheltered.net), (bare.rides, bare.net));
        }
    }

    #[test]
    fn no_object_pays_for_itself_on_the_day_it_is_bought() {
        let tariffs = Tariffs::shipped().unwrap();
        let bare = average_net(Rider::ReadsClues, &tariffs, DAYS);
        for item in Item::ALL {
            let buyer = Driver { buys: Some(item), ..Rider::ReadsClues.into() };
            let net = average_net(buyer, &tariffs, DAYS);
            assert!(net <= bare, "{item:?}: the buyer earns {net}, the others {bare}");
        }
    }

    /// A hundred dry days with a padlock at `price`: rides, and evenings with the padlock.
    fn days_with_a_padlock_at(price: i64, buys: Option<Item>) -> (u32, usize) {
        let mut tariffs = Tariffs::shipped().unwrap();
        tariffs.shop.padlock = price;
        let driver = Driver { buys, ..Rider::ReadsClues.into() };
        let sky = Sky::always(Weather::Dry);
        let days: Vec<_> = (0..100).map(|seed| play_under(&sky, driver, &tariffs, seed)).collect();
        let fitted = days.iter().filter(|day| day.kit.has(Item::Padlock)).count();
        (days.iter().map(|day| day.rides).sum(), fitted)
    }

    #[test]
    fn a_purchase_takes_time_and_stays_on_the_bike() {
        let (rides, _) = days_with_a_padlock_at(1, None);
        let (rides_of_buyers, fitted) = days_with_a_padlock_at(1, Some(Item::Padlock));
        assert!(
            rides_of_buyers < rides,
            "{rides_of_buyers} rides with a purchase, {rides} without"
        );
        assert!(fitted > 90, "only {fitted} evenings with the padlock");
    }

    #[test]
    fn an_object_that_is_too_expensive_costs_no_time() {
        let never = days_with_a_padlock_at(i64::MAX, None);
        assert_eq!(days_with_a_padlock_at(i64::MAX, Some(Item::Padlock)), never);
    }

    fn umbrella_buyer() -> Driver {
        Driver { buys: Some(Item::Umbrella), ..Rider::ReadsClues.into() }
    }

    #[test]
    fn a_purchase_is_still_on_the_bike_the_next_day() {
        let tariffs = Tariffs::shipped().unwrap();
        let reports = play_in_a_row(umbrella_buyer(), &tariffs, 0, 60);
        let bought = reports.iter().position(|day| day.kit.has(Item::Umbrella)).unwrap();
        assert!(reports[bought..].iter().all(|day| day.kit.has(Item::Umbrella)));

        let (evening, next, seed) = (reports[bought], reports[bought + 1], bought as u64 + 1);
        let owner = Driver { wallet: evening.wallet, ..with_an_umbrella() };
        assert_eq!(next, play(owner, &tariffs, seed), "paid for it again");
    }

    #[test]
    fn an_umbrella_pays_for_itself_in_two_months_but_not_in_a_week() {
        let tariffs = Tariffs::shipped().unwrap();
        let earned = |driver: Driver, days: u32| -> i64 {
            (0..200)
                .flat_map(|run| play_in_a_row(driver, &tariffs, run * 1_000, days))
                .map(|day| day.net)
                .sum()
        };
        let bare = Driver::from(Rider::ReadsClues);
        assert!(earned(umbrella_buyer(), 7) < earned(bare, 7));
        assert!(earned(umbrella_buyer(), 60) > earned(bare, 60));
    }

    /// Checks each day of a run against the evening before it, and returns the last wallet.
    fn wallet_after_sixty_linked_days(tariffs: &Tariffs) -> Wallet {
        let mut driver = Driver::from(Rider::ReadsClues);
        let reports = play_in_a_row(driver, tariffs, 0, 60);
        assert_eq!(reports.len(), 60);
        for (report, seed) in reports.into_iter().zip(0..) {
            assert_eq!(report, play(driver, tariffs, seed));
            assert_eq!(report.wallet.total(), driver.wallet.total() + report.net);
            driver.wallet = report.wallet;
        }
        driver.wallet
    }

    #[test]
    fn the_money_of_the_evening_is_there_the_next_morning() {
        let tariffs = Tariffs::shipped().unwrap();
        assert!(wallet_after_sixty_linked_days(&tariffs).total() > 0);
    }

    #[test]
    fn a_debt_is_still_there_the_next_morning() {
        let mut tariffs = Tariffs::shipped().unwrap();
        tariffs.costs.owner_fee *= 10;
        assert!(wallet_after_sixty_linked_days(&tariffs).total() < 0);
    }

    #[test]
    fn cash_stays_cash_during_the_night() {
        let mut tariffs = Tariffs::shipped().unwrap();
        tariffs.costs.owner_fee = 0;
        wallet_after_sixty_linked_days(&tariffs);
        let reports = play_in_a_row(Rider::ReadsClues, &tariffs, 0, 60);
        assert!(reports.iter().any(|day| day.wallet.cash > 0));
    }

    #[test]
    fn a_purchase_leaves_the_rest_of_the_savings() {
        let tariffs = Tariffs::shipped().unwrap();
        let savings = 100 * tariffs.shop.padlock;
        let wallet = Wallet { cash: 0, mobile: savings };
        let buyer = Driver { wallet, buys: Some(Item::Padlock), ..Rider::ReadsClues.into() };
        for seed in 0..100 {
            let evening = play(buyer, &tariffs, seed);
            assert!(evening.kit.has(Item::Padlock));
            assert!(evening.wallet.total() > savings / 2, "{evening:?}");
        }
    }

    #[test]
    fn savings_are_not_earned_again_and_only_cash_is_at_risk() {
        let tariffs = Tariffs::shipped().unwrap();
        let with = |cash, mobile| {
            average_net(
                Driver { wallet: Wallet { cash, mobile }, ..Rider::ReadsClues.into() },
                &tariffs,
                DAYS,
            )
        };
        assert_eq!(with(0, 10_000), with(0, 0));
        assert!(with(10_000, 0) < with(0, 10_000));
    }

    #[test]
    fn savings_pay_for_an_object_that_one_day_cannot_pay() {
        let tariffs = Tariffs::shipped().unwrap();
        let saver = Driver { buys: Some(Item::Finish), ..Rider::ReadsClues.into() };
        let runs = 200;
        let bought = |days| {
            (0..runs)
                .filter(|run| {
                    let last = play_in_a_row(saver, &tariffs, run * 1_000, days).pop();
                    last.is_some_and(|day| day.kit.has(Item::Finish))
                })
                .count()
        };
        assert_eq!(bought(1), 0);
        assert!(bought(30) > runs as usize * 9 / 10, "{} of {runs} savers", bought(30));
    }
}
