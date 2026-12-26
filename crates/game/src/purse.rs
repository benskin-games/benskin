//! The money of the player: cash that a thief could take, and mobile money that is safe. Their
//! rule is in `benskin_sim::wallet`.

use std::mem::take;

use avian3d::prelude::*;
use benskin_sim::{map, tariffs::Tariffs, wallet::Wallet};
use bevy::prelude::*;

use crate::{
    busy::Paid,
    client::{Client, RideLost},
    ground::{Shape, Town},
    on_foot::OnFoot,
    runaway::{self, ChaseOver, Prices},
    seeds::Seeds,
    theft::night::Night,
    tired::WokeUp,
    travel::{MapStage, OnEachMap},
    weather::{self, Day, DaysBefore},
};

/// Size of the kiosk, in metres.
pub const KIOSK_SIZE: Vec3 = Vec3::new(2.4, 2.4, 1.8);
/// Where the kiosk is on the ground, in metres.
pub const KIOSK: Vec2 = Vec2::new(map::KIOSK.0, map::KIOSK.1);
/// The driver on foot reaches a counter from this far around the middle of its building, in metres.
const COUNTER: f32 = 3.2;
/// A driver slower than this has stopped, in metres per second.
const STOPPED: f32 = 0.5;
/// How long he stands there before he is served, in seconds.
const AT_THE_COUNTER: f32 = 1.0;

/// How long the driver on foot has stood at a counter, in seconds.
#[derive(Default)]
pub(crate) struct Stop(f32);

impl Stop {
    /// Whether the driver is served now, at a counter around this place on the ground. Nobody is
    /// served on the bike, and one stop is served once.
    pub(crate) fn is_served(
        &mut self,
        walker: Option<(&Transform, &LinearVelocity)>,
        counter: Vec2,
        seconds: f32,
    ) -> bool {
        let stands = walker.is_some_and(|(place, velocity)| {
            let there = place.translation.xz().distance(counter) < COUNTER;
            there && velocity.length() < STOPPED
        });
        if !stands {
            self.0 = 0.0;
            return false;
        }
        let before = self.0;
        self.0 += seconds;
        before < AT_THE_COUNTER && self.0 >= AT_THE_COUNTER
    }
}

/// The money of the player, and how it changed.
#[derive(Resource, Debug, Clone, Copy, Default, PartialEq)]
pub struct Purse {
    wallet: Wallet,
    /// What the last change added or took, in FCFA.
    change: i64,
    /// How many times it changed.
    changes: u32,
}

impl Purse {
    /// A purse that already holds this money.
    #[must_use]
    pub fn with(wallet: Wallet) -> Self {
        Self { wallet, ..Self::default() }
    }

    /// The money now.
    #[must_use]
    pub fn wallet(&self) -> Wallet {
        self.wallet
    }

    /// What the last change added, or took when it is negative, in FCFA.
    #[must_use]
    pub fn last_change(&self) -> i64 {
        self.change
    }

    /// How many times the money changed since the game started.
    #[must_use]
    pub fn changes(&self) -> u32 {
        self.changes
    }

    /// Changes the money. A change that leaves everything as it was does not count.
    pub fn update(&mut self, change: impl FnOnce(&mut Wallet)) {
        let before = self.wallet;
        change(&mut self.wallet);
        if self.wallet != before {
            self.change = self.wallet.total() - before.total();
            self.changes += 1;
        }
    }
}

/// The mobile money counter beside the street. Its operator is fictional.
#[derive(Component)]
pub struct Kiosk;

/// The day is over, and the owner of the bike took their fee.
#[derive(Message, Debug, Clone, Copy, PartialEq, Eq)]
pub struct Evening {
    /// In FCFA.
    pub fee: i64,
    /// Whether the driver slept. Only sleep makes him rested and sober: who works all night pays the
    /// owner in the morning all the same.
    pub slept: bool,
}

/// Counts the money, and lets the player deposit it.
pub struct PursePlugin;

impl Plugin for PursePlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Purse>()
            .add_message::<Evening>()
            .on_each_map(MapStage::Now, || build_the_kiosk.in_set(crate::Builds::Kiosk))
            .add_systems(
                FixedUpdate,
                (pay_for_a_lost_ride, take_the_fare_back, deposit, end_the_day)
                    .chain()
                    .after(runaway::run),
            );
    }
}

fn build_the_kiosk(mut commands: Commands, shape: Res<Shape>, town: Res<Town>) {
    let Some((x, z)) = town.0.kiosk else { return };
    commands.spawn((
        Name::new("Kiosk"),
        Kiosk,
        RigidBody::Static,
        Collider::cuboid(KIOSK_SIZE.x, KIOSK_SIZE.y, KIOSK_SIZE.z),
        Transform::from_xyz(x, shape.0.height(x, z) + KIOSK_SIZE.y / 2.0, z),
        Visibility::default(),
    ));
}

/// The fuel is burnt, and nobody pays.
fn pay_for_a_lost_ride(
    mut lost: MessageReader<RideLost>,
    prices: Res<Prices>,
    mut purse: ResMut<Purse>,
) {
    for _ in lost.read() {
        purse.update(|wallet| wallet.pay(prices.0.costs.fuel_per_ride));
    }
}

fn take_the_fare_back(
    mut over: MessageReader<ChaseOver>,
    prices: Res<Prices>,
    mut purse: ResMut<Purse>,
) {
    for ChaseOver { outcome, .. } in over.read() {
        purse.update(|wallet| {
            wallet.cash += outcome.recovered - outcome.tip_lost;
            wallet.pay(prices.0.costs.fuel_per_ride);
        });
    }
}

/// A client on board waits, as in the shop. One stop makes one deposit.
fn deposit(
    (time, town): (Res<Time>, Res<Town>),
    prices: Res<Prices>,
    walker: Option<Single<(&Transform, &LinearVelocity), With<OnFoot>>>,
    mut purse: ResMut<Purse>,
    mut clients: Query<&mut Client>,
    mut stop: Local<Stop>,
    mut handed: MessageWriter<Paid>,
) {
    let Some(kiosk) = town.0.kiosk else { return };
    if stop.is_served(walker.map(|walker| *walker), kiosk.into(), time.delta_secs()) {
        let mut visit = None;
        purse.update(|wallet| visit = wallet.deposit(&prices.0));
        if let Some(visit) = visit {
            handed.write(Paid);
            clients.iter_mut().for_each(|mut client| client.comfort_mut().wait(visit.delay));
            info!("the cash is on the phone now, for a fee of {} FCFA", visit.paid);
        }
    }
}

/// The next morning comes at once, with its own weather, and a broken bike stays broken. The day ends
/// when the driver [sleeps](Night). Who rides through the whole night pays the owner in the morning
/// too. Where nobody can sleep, the day ends when its time is over.
pub(crate) fn end_the_day(
    (prices, seeds): (Res<Prices>, Res<Seeds>),
    night: Option<ResMut<Night>>,
    mut day: ResMut<Day>,
    mut purse: ResMut<Purse>,
    mut evening: MessageWriter<Evening>,
    (mut days, woke_up): (ResMut<DaysBefore>, Option<ResMut<WokeUp>>),
) {
    let tariffs: &Tariffs = &prices.0;
    let rested = match night {
        Some(mut night) => take(&mut night.sleeps),
        None => day.second() >= tariffs.time.day,
    };
    if !rested && !day.is_the_next_morning() {
        return;
    }
    if !rested && let Some(mut woke_up) = woke_up {
        woke_up.0 = woke_up.now(&day);
    }
    let mut fee = 0;
    purse.update(|wallet| fee = wallet.end_the_day(tariffs));
    evening.write(Evening { fee, slept: rested });
    info!("the day is over, and the owner takes {fee} FCFA");
    days.0 = days.0.saturating_add(1);
    *day = weather::morning_after(days.0, &seeds, tariffs);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_change_that_changes_nothing_does_not_count() {
        let mut purse = Purse::default();
        purse.update(|_| {});
        assert_eq!(purse, Purse::default());
        purse.update(|wallet| wallet.cash += 300);
        purse.update(|wallet| wallet.pay(50));
        assert_eq!((purse.last_change(), purse.changes()), (-50, 2));
    }
}
