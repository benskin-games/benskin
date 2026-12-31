//! The people who saw the player knock someone over. They come to the bike and want money, and the police
//! look for whoever rides away. The rule is in `benskin_sim::witnesses`, the prices in `data/tariffs.toml`.

use std::sync::Arc;

use avian3d::prelude::LinearVelocity;
use benskin_sim::{
    crash::Obstacle,
    wallet::Pays,
    witnesses::{Answer, Change, Witnesses as Rule, resolve},
};
use bevy::prelude::*;

use crate::{
    bike::Bike,
    busy::Paid,
    fallen_poles::Hands,
    floored::{self, KnockedOver},
    games::OpenGame,
    on_foot::OnFoot,
    ports::TextStore,
    purse::Purse,
    runaway::Prices,
    travel::{GoThere, MapStage, OnEachMap},
};

/// What people saw of the player.
#[derive(Resource, Debug, Clone, Copy, Default, PartialEq)]
pub struct Witnesses(pub Rule);

impl Witnesses {
    /// Whether the player can give them the money now: at rest, with enough of it.
    pub(crate) fn offer(&self, hands: &Hands, purse: &Purse, prices: &Prices) -> bool {
        self.0.wait_for_money()
            && purse.wallet().holds(Pays::Both) >= prices.0.hits.crowd
            && hands.rests_at().is_some()
    }
}

/// The player pays the people around the bike.
#[derive(Message, Debug, Clone, Copy, PartialEq, Eq)]
pub struct PayWitnesses;

/// People come to the bike, which stands here.
#[derive(Message, Debug, Clone, Copy, PartialEq)]
pub struct Gather(pub Vec3);

/// Lets people ask the player for money after a hit.
pub(crate) struct WitnessesPlugin;

impl Plugin for WitnessesPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Witnesses>()
            .add_message::<KnockedOver>()
            .add_message::<PayWitnesses>()
            .add_message::<Gather>()
            .on_each_map(MapStage::Before, || leave_the_map)
            .add_systems(OpenGame, forget.before(GoThere))
            .add_systems(FixedUpdate, (see, pay.pipe(let_go), wait).chain().after(floored::shake));
    }
}

/// Another game has other witnesses.
fn forget(mut witnesses: ResMut<Witnesses>) {
    *witnesses = default();
}

fn leave_the_map(mut witnesses: ResMut<Witnesses>) {
    if witnesses.0.wait_for_money() {
        witnesses.0.flee();
    }
}

/// They only care about people, and only about the bike of the player.
fn see(
    mut falls: MessageReader<KnockedOver>,
    bike: Single<(Entity, &Transform), With<Bike>>,
    mut witnesses: ResMut<Witnesses>,
) {
    let (bike, place) = *bike;
    for _ in falls.read().filter(|it| it.bike == bike && it.what == Obstacle::Person) {
        witnesses.0.see_a_hit(place.translation.xz().into());
    }
}

/// Takes the money, once for each time that they come.
fn pay(
    mut asked: MessageReader<PayWitnesses>,
    hands: Hands,
    prices: Res<Prices>,
    mut purse: ResMut<Purse>,
    witnesses: Res<Witnesses>,
    mut handed: MessageWriter<Paid>,
) -> bool {
    if asked.read().count() == 0 || !witnesses.offer(&hands, &purse, &prices) {
        return false;
    }
    let price = resolve(Answer::Pay, &prices.0).paid;
    let mut is_paid = false;
    purse.update(|wallet| is_paid = wallet.spend(price, Pays::Both));
    if is_paid {
        handed.write(Paid);
        info!("the people around the bike take {price} FCFA");
    }
    is_paid
}

fn let_go(In(is_paid): In<bool>, mut witnesses: ResMut<Witnesses>) {
    if is_paid {
        witnesses.0.take_the_money();
    }
}

/// The driver on foot can leave them too, without the bike.
fn wait(
    time: Res<Time>,
    bike: Single<(&Transform, &LinearVelocity), With<Bike>>,
    walker: Option<Single<&Transform, With<OnFoot>>>,
    mut witnesses: ResMut<Witnesses>,
    mut gather: MessageWriter<Gather>,
) {
    if !witnesses.0.wait_for_money() {
        return;
    }
    let (bike, velocity) = *bike;
    let (at, speed) = match walker {
        Some(walker) => (walker.translation, 0.0),
        None => (bike.translation, velocity.length()),
    };
    match witnesses.0.wait(at.xz().into(), speed, time.delta_secs()) {
        Some(Change::Gather) => _ = gather.write(Gather(at)),
        Some(Change::Fled) => info!("the police look for the player"),
        None => {}
    }
}

#[derive(Resource)]
struct Store(Arc<dyn TextStore>);

/// Keeps it between two starts, so that nobody leaves the game to get away.
pub struct KeepWitnessesPlugin {
    store: Arc<dyn TextStore>,
}

impl KeepWitnessesPlugin {
    /// The plugin that keeps it in `store`.
    pub fn new(store: impl TextStore) -> Self {
        Self { store: Arc::new(store) }
    }
}

impl Plugin for KeepWitnessesPlugin {
    fn build(&self, app: &mut App) {
        let saved = self.store.load().unwrap_or_default();
        app.insert_resource(Witnesses(Rule::from_text(&saved)))
            .insert_resource(Store(Arc::clone(&self.store)))
            .add_systems(OpenGame, read_again.after(GoThere))
            .add_systems(Last, save.run_if(resource_changed::<Witnesses>));
    }
}

fn read_again(mut witnesses: ResMut<Witnesses>, store: Res<Store>) {
    *witnesses = Witnesses(Rule::from_text(&store.0.load().unwrap_or_default()));
}

fn save(witnesses: Res<Witnesses>, store: Res<Store>, mut last: Local<Option<&'static str>>) {
    let text = witnesses.0.to_text();
    // Who only opened the game has nothing new to keep.
    if last.replace(text).is_none_or(|last| last == text) {
        return;
    }
    if let Err(error) = store.0.save(text) {
        warn!("whether the police look for the player is not saved: {error}");
    }
}
