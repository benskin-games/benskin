//! A bike that the driver leaves can be stolen. The rule is in `benskin_sim::theft`.
//!
//! A thief first hangs around the bike, then works on it with a noise. The driver runs back, or pays
//! someone who works there to look after it. If the thief rides off, `getaway.rs` takes over.
//!
//! It is not in `SimulationPlugin`: without this plugin, nobody steals anything.

mod getaway;
pub mod night;
mod stand;
mod thief;

use benskin_sim::{
    shop::Item,
    theft::{self, Event, Parked, Spot, loan::Loan, place::Places},
    wallet::Pays,
};
use bevy::{ecs::system::SystemParam, prelude::*};

pub(crate) use self::stand::BIKES;
pub use self::{getaway::StolenBike, stand::BikeStand, thief::Thief};
use crate::{
    bike::{self, Bike, Fitted},
    bike_motion::OnStand,
    busy::{Busy, Paid, Work},
    client::Client,
    ground::Town,
    headlamp::is_dark,
    on_foot::{self, OnFoot},
    purse::Purse,
    runaway::Prices,
    seeds::{Behaviour, Seeds, dice_at},
    travel::{MakesAhead, MapStage, OnEachMap, ThisMap},
    weather::{Day, DaysBefore},
};

/// Which bike the player rides: their own, or the old one that the owner lends.
#[derive(Component, Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Lent(pub Loan);

/// The bike waits for its driver.
#[derive(Component, Debug, Clone, PartialEq)]
pub struct Waits {
    rule: Parked,
    spot: Option<Spot>,
    /// From 0 to 1: a low one brings a colleague along when the driver needs one.
    colleague: f32,
}

impl Waits {
    /// A bike that the driver just left. The two chances go from 0 to 1. A low `thief` brings the thief
    /// soon, and a low `colleague` brings a colleague when the driver needs one.
    #[must_use]
    pub fn new(padlock: bool, thief: f32, colleague: f32) -> Self {
        Self { rule: Parked::new(padlock, thief), spot: None, colleague }
    }

    /// Whether the player can pay someone to look after the bike now.
    #[must_use]
    pub fn can_be_guarded(&self) -> bool {
        self.spot.is_some_and(|spot| self.rule.can_be_guarded(spot))
    }

    /// Whether someone works on the bike now, with a noise.
    #[must_use]
    pub fn is_worked_on(&self) -> bool {
        matches!(self.rule.thief(), theft::Thief::Works(_))
    }
}

/// The player pays someone to look after the bike.
#[derive(Message, Debug, Clone, Copy, PartialEq, Eq)]
pub struct Guard;

/// What just happened to the bike of the player.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum What {
    /// Someone hangs around it.
    SomeoneCame,
    /// A noise comes from it.
    Noise,
    /// The thief left with empty hands.
    GaveUp,
    /// The thief rides off on it.
    RodeOff,
    /// The driver has it back.
    CameBack,
    /// It is gone, and the owner lends an old one.
    Gone,
}

/// News of the player's bike.
#[derive(Message, Debug, Clone, Copy, PartialEq)]
pub struct News {
    /// What happened.
    pub what: What,
    /// Where the bike was.
    pub at: Vec3,
}

/// What a thief knows about the map.
#[derive(Resource, Debug, Default)]
pub struct KnownPlaces(pub Places);

/// Lets thieves steal the bike of a driver on foot.
pub struct TheftPlugin;

impl Plugin for TheftPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<KnownPlaces>()
            .makes_ahead::<Places>()
            .init_resource::<Seeds>()
            .init_resource::<Town>()
            .add_message::<Guard>()
            .add_message::<News>()
            .add_message::<Paid>()
            .on_each_map(MapStage::After, || (learn_the_places, stand::spawn).chain())
            .add_systems(
                FixedUpdate,
                (
                    forget_the_wait,
                    leave,
                    guard,
                    wait,
                    (thief::come, thief::walk),
                    (getaway::start, getaway::ride),
                )
                    .chain()
                    .after(on_foot::walk)
                    .before(bike::drive),
            );
    }
}

fn learn_the_places(map: ThisMap, mut places: ResMut<KnownPlaces>) {
    places.0 = map.part();
}

type Left = (With<Bike>, With<OnStand>, Without<OnFoot>);
type RiddenAgain = (With<Waits>, Without<OnStand>);

fn forget_the_wait(mut commands: Commands, bikes: Query<Entity, RiddenAgain>) {
    for bike in &bikes {
        commands.entity(bike).remove::<Waits>();
    }
}

/// Whether the player can pay someone to look after the bike: beside it, with the money.
pub(crate) fn offers_a_guard(
    waits: &Waits,
    bike: &Transform,
    walker: &Transform,
    (purse, prices): (&Purse, &Prices),
) -> bool {
    let near = bike.translation.xz().distance(walker.translation.xz()) < theft::IN_SIGHT;
    near && waits.can_be_guarded() && purse.wallet().holds(Pays::Both) >= prices.0.theft.guard
}

type FreeHands = (With<OnFoot>, Without<Busy>);

fn guard(
    mut asked: MessageReader<Guard>,
    prices: Res<Prices>,
    mut purse: ResMut<Purse>,
    bike: Option<Single<(&Transform, &mut Waits), Left>>,
    walker: Option<Single<&Transform, FreeHands>>,
    mut handed: MessageWriter<Paid>,
) {
    if asked.read().count() == 0 {
        return;
    }
    let (Some(bike), Some(walker)) = (bike, walker) else { return };
    let (place, mut waits) = bike.into_inner();
    if !offers_a_guard(&waits, place, *walker, (&purse, &prices)) {
        return;
    }
    let price = prices.0.theft.guard;
    let mut is_paid = false;
    purse.update(|wallet| is_paid = wallet.spend(price, Pays::Both));
    if is_paid {
        waits.rule.guard();
        handed.write(Paid);
        info!("someone looks after the bike for {price} FCFA");
    }
}

type Walker = (&'static Transform, Option<&'static Busy>);

/// Who keeps an eye on the bike.
#[derive(SystemParam)]
struct Eyes<'w, 's> {
    walker: Option<Single<'w, 's, Walker, With<OnFoot>>>,
    clients: Query<'w, 's, (), With<Client>>,
}

impl Eyes<'_, '_> {
    /// Whether the driver sees the bike at `bike`, or a client still sits on it.
    fn watch(&self, bike: Vec3) -> bool {
        let driver = self.walker.as_ref().is_some_and(|walker| {
            // His eyes are on the money while he counts it.
            let counts = walker.1.is_some_and(|busy| busy.work == Work::Pays);
            bike.xz().distance(walker.0.translation.xz()) < theft::IN_SIGHT && !counts
        });
        driver || !self.clients.is_empty()
    }
}

type JustLeft = (With<Bike>, With<OnStand>, Without<Waits>);

/// While a colleague helps with the chase, nobody steals the bike of the colleague.
fn leave(
    mut commands: Commands,
    (day, days): (Res<Day>, Option<Res<DaysBefore>>),
    bikes: Query<(Entity, &Fitted), JustLeft>,
    stolen: Query<&StolenBike>,
    seeds: Res<Seeds>,
) {
    if stolen.iter().any(StolenBike::is_chased) {
        return;
    }
    for (bike, fitted) in &bikes {
        let days = days.as_ref().map_or(0, |days| days.0);
        let moment = u64::from(days) << 32 | u64::from(day.second());
        let mut luck = dice_at(seeds.of(Behaviour::Thefts), moment);
        let has_padlock = fitted.0.has(Item::Padlock);
        commands.entity(bike).insert(Waits::new(has_padlock, luck.f32(), luck.f32()));
    }
}

fn wait(
    time: Res<Time>,
    (town, places, day): (Res<Town>, Res<KnownPlaces>, Res<Day>),
    bike: Option<Single<(&Transform, &mut Waits), Left>>,
    eyes: Eyes,
    mut news: MessageWriter<News>,
) {
    let Some(bike) = bike else { return };
    let (place, mut waits) = bike.into_inner();
    let at = place.translation;
    let spot = places.0.spot(&town.0, (at.x, at.z), !is_dark(&day));
    waits.spot = Some(spot);
    let Some(event) = waits.rule.wait(spot, eyes.watch(at), time.delta_secs()) else { return };
    let what = match event {
        Event::SomeoneCame => What::SomeoneCame,
        Event::Noise => What::Noise,
        Event::GaveUp => What::GaveUp,
        Event::RodeOff => What::RodeOff,
    };
    info!("the parked bike: {event:?}");
    news.write(News { what, at });
}
