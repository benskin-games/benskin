//! The player pays someone beside the road to wash the bike and the shoes of everyone on it, on foot
//! or on the bike at rest. Where they stand is in `benskin_sim::wash`, and the price is in
//! `data/tariffs.toml`.

use benskin_sim::{
    clutter::Clutter,
    wallet::Pays,
    wash::{Answer, NEAR, resolve},
};
use bevy::{ecs::system::SystemParam, prelude::*};

use crate::{
    bike::Bike,
    busy::Paid,
    client::Client,
    fallen_poles::{FallenPoles, Hands},
    games::OpenGame,
    knock,
    purse::Purse,
    runaway::Prices,
    soiled::{DriverShoes, Soiled},
    town::Beside,
};

/// How fast the washer walks to the bike, in metres per second.
pub(crate) const COMES_AT: f32 = 1.44;
/// Once the bike moved this far, the wash is over, in metres.
const LEFT: f32 = 0.5;

/// The player pays for a clean bike.
#[derive(Message, Debug, Clone, Copy, PartialEq, Eq)]
pub struct Wash;

/// A wash that is paid.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Job {
    /// The drum of the one who washes.
    pub(crate) drum: Entity,
    /// Where the bike stands.
    pub(crate) bike: Vec3,
    /// Seconds until the first water, and then until everything is clean.
    comes: f32,
    lasts: f32,
}

/// The wash that goes on now.
#[derive(Resource, Debug, Default)]
pub struct Washing(pub(crate) Option<Job>);

impl Washing {
    /// Whether a wash is paid and not over yet.
    pub(crate) fn is_on(&self) -> bool {
        self.0.is_some()
    }

    /// Whether water runs over the bike now.
    pub(crate) fn runs(&self) -> bool {
        self.0.is_some_and(|job| job.comes <= 0.0)
    }
}

/// Lets the player pay for a clean bike.
pub(crate) struct WashingPlugin;

impl Plugin for WashingPlugin {
    fn build(&self, app: &mut App) {
        app.add_message::<Wash>()
            .init_resource::<Washing>()
            .add_systems(OpenGame, stop)
            // One press pays once: the crew of a pole takes its money after this.
            .add_systems(FixedUpdate, (pay, wash).chain().before(knock::hit));
    }
}

/// The game that opens has no part in a wash of the one before.
fn stop(mut washing: ResMut<Washing>) {
    washing.0 = None;
}

type OfTheClients<'w, 's, T> = Query<'w, 's, T, (With<Client>, Without<Bike>)>;

/// The washers beside the road, and what is dirty.
#[derive(SystemParam)]
pub(crate) struct Washers<'w, 's> {
    drums: Query<'w, 's, (Entity, &'static Transform, &'static Beside)>,
    bike: Option<Single<'w, 's, (&'static Transform, &'static Soiled), With<Bike>>>,
    clients: OfTheClients<'w, 's, &'static Soiled>,
    driver: Res<'w, DriverShoes>,
    washing: Res<'w, Washing>,
    poles: Res<'w, FallenPoles>,
}

impl Washers<'_, '_> {
    /// Whose work the player can pay for now: near enough to them, with mud and with the money. A
    /// fallen pole goes first: the same key pays for it.
    pub(crate) fn offer(&self, hands: &Hands, purse: &Purse, prices: &Prices) -> Option<Job> {
        if self.washing.0.is_some() || purse.wallet().holds(Pays::Both) < prices.0.wash.bike {
            return None;
        }
        let (bike, mud) = **self.bike.as_ref()?;
        let mut shoes = self.clients.iter().map(|it| it.0).chain([self.driver.0]);
        if !mud.0.is_seen() && !shoes.any(|it| it.is_seen()) {
            return None;
        }
        let player = hands.free_at()?;
        let at = bike.translation.xz();
        let far = |place: &Transform| place.translation.xz().distance(at);
        let drums = self.drums.iter().filter(|(_, _, kind)| kind.0 == Clutter::Wash);
        let near = drums.map(|(drum, place, _)| (drum, far(place), place));
        let (drum, away, place) = near.min_by(|one, other| one.1.total_cmp(&other.1))?;
        let is_there = away < NEAR && place.translation.xz().distance(player) < NEAR;
        if !is_there || hands.offer(&self.poles, purse, prices).is_some() {
            return None;
        }
        let lasts = prices.0.time.wash as f32;
        Some(Job { drum, bike: bike.translation, comes: away / COMES_AT, lasts })
    }
}

/// Takes the money, once for each wash.
fn pay(
    mut asked: MessageReader<Wash>,
    (hands, washers): (Hands, Washers),
    prices: Res<Prices>,
    mut purse: ResMut<Purse>,
    mut handed: MessageWriter<Paid>,
    mut commands: Commands,
    mut clients: Query<&mut Client>,
) {
    if asked.read().count() == 0 {
        return;
    }
    let Some(job) = washers.offer(&hands, &purse, &prices) else { return };
    let outcome = resolve(Answer::Pay, &prices.0);
    let mut is_paid = false;
    purse.update(|wallet| is_paid = wallet.spend(outcome.paid, Pays::Both));
    if !is_paid {
        return;
    }
    handed.write(Paid);
    info!("someone washes the bike for {} FCFA", outcome.paid);
    clients.iter_mut().for_each(|mut client| client.comfort_mut().wait(outcome.delay));
    commands.insert_resource(Washing(Some(job)));
}

/// The mud goes little by little. Who rides off keeps the rest of it.
fn wash(
    time: Res<Time>,
    mut washing: ResMut<Washing>,
    bike: Single<(&Transform, &mut Soiled), With<Bike>>,
    mut clients: OfTheClients<&mut Soiled>,
    mut driver: ResMut<DriverShoes>,
) {
    let Some(mut job) = washing.0 else { return };
    let (place, mut bike) = bike.into_inner();
    if place.translation.distance(job.bike) > LEFT {
        washing.0 = None;
        return;
    }
    let seconds = time.delta_secs();
    if job.comes > 0.0 {
        job.comes -= seconds;
        washing.0 = Some(job);
        return;
    }
    let left = (job.lasts - seconds).max(0.0);
    let share = if job.lasts > 0.0 { left / job.lasts } else { 0.0 };
    let shoes = clients.iter_mut().map(|client| &mut client.into_inner().0);
    shoes.chain([&mut bike.0, &mut driver.0]).for_each(|dirt| dirt.keep(share));
    washing.0 = (left > 0.0).then_some(Job { lasts: left, ..job });
}
