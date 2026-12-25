//! What the other riders think of the player, and the clients whom both want. The rule is in
//! `benskin_sim::colleagues`.
//!
//! No button answers a rival. A player who stops for a client whom a rider already bargains with
//! steals that client, and one who leaves the client to the rider gives way.

use std::sync::Arc;

use benskin_sim::{
    colleagues::{Deed, Opinion, Respect},
    pair::has_a_free_seat,
};
use bevy::prelude::*;

use crate::{
    bike::Bike,
    client::Client,
    games::OpenGame,
    on_foot::OnFoot,
    ports::TextStore,
    riders::OtherRider,
    seeds::{Behaviour, Dice, Seeds},
};

/// A player this close to a client could have taken them, in metres.
const COULD_HAVE: f32 = 25.0;
/// A rider bargains with a client from this far, in metres.
const BARGAINS_FROM: f32 = 8.0;

/// What the other riders think of the player.
#[derive(Resource, Debug)]
pub struct Respected {
    respect: Respect,
    luck: Dice,
}

impl Default for Respected {
    fn default() -> Self {
        Self::with(Respect::default())
    }
}

impl Respected {
    /// The riders remember this.
    #[must_use]
    pub fn with(respect: Respect) -> Self {
        Self { respect, luck: Dice::default() }
    }

    /// What they call the player.
    #[must_use]
    pub fn opinion(&self) -> Opinion {
        self.respect.opinion()
    }

    /// Whether a rider with this temper, from 0 to 1, cuts in on the player.
    #[must_use]
    pub fn cuts_in(&self, temper: f32) -> bool {
        self.respect.cuts_in(temper)
    }

    /// Whether a rider helps the player now. Whoever needs to know asks once.
    pub(crate) fn helps(&mut self, seeds: &Seeds) -> bool {
        let roll = self.luck.of(seeds.of(Behaviour::Colleagues)).f32();
        self.respect.helps(roll)
    }
}

/// Someone who waved got on a bike.
#[derive(Message, Debug, Clone, Copy, PartialEq)]
pub struct Taken {
    /// Where they waited.
    pub at: Vec3,
    /// Their bike: the player's or that of another rider.
    pub by: Entity,
}

/// The player and a rider wanted the same client.
#[derive(Message, Debug, Clone, Copy, PartialEq, Eq)]
pub struct Contested {
    /// The other one.
    pub rider: Entity,
    /// What the player did.
    pub deed: Deed,
}

/// Lets the other riders judge the player.
pub struct RivalsPlugin;

impl Plugin for RivalsPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Respected>()
            .add_message::<Taken>()
            .add_message::<Contested>()
            .add_systems(FixedPostUpdate, judge);
    }
}

type Riders<'w, 's> = Query<'w, 's, (Entity, &'static OtherRider, &'static Transform)>;

fn judge(
    mut taken: MessageReader<Taken>,
    bike: Single<(Entity, &Transform), With<Bike>>,
    (seated, on_foot): (Query<(), With<Client>>, Query<(), With<OnFoot>>),
    riders: Riders,
    mut bargained: Local<Vec<(Entity, Vec3)>>,
    mut respected: ResMut<Respected>,
    mut contested: MessageWriter<Contested>,
) {
    let (player, place) = *bike;
    for taken in taken.read() {
        let (rider, deed) = if taken.by == player {
            // At this step, the rider may already have seen that the client is gone.
            let away = |bike: &(Entity, Vec3)| bike.1.distance(taken.at);
            let near = bargained.iter().filter(|bike| away(bike) < BARGAINS_FROM);
            let nearest = near.min_by(|one, other| away(one).total_cmp(&away(other)));
            let Some(&(rider, _)) = nearest else { continue };
            (rider, Deed::Stole)
        } else {
            let could_have = has_a_free_seat(seated.iter().count())
                && on_foot.is_empty()
                && place.translation.distance(taken.at) < COULD_HAVE;
            if !could_have {
                continue;
            }
            (taken.by, Deed::GaveWay)
        };
        respected.respect = respected.respect.after(deed);
        contested.write(Contested { rider, deed });
        info!("a client whom two wanted: {deed:?}, now a {:?}", respected.opinion());
    }
    bargained.clear();
    let bargains = riders.iter().filter(|(_, rider, _)| rider.bargains());
    bargained.extend(bargains.map(|(rider, _, place)| (rider, place.translation)));
}

#[derive(Resource)]
struct Store(Arc<dyn TextStore>);

/// Keeps what the riders think between two starts of the game.
pub struct KeepRespectPlugin {
    store: Arc<dyn TextStore>,
}

impl KeepRespectPlugin {
    /// The plugin that keeps it in `store`.
    pub fn new(store: impl TextStore) -> Self {
        Self { store: Arc::new(store) }
    }
}

impl Plugin for KeepRespectPlugin {
    fn build(&self, app: &mut App) {
        let saved = self.store.load().map(|text| Respect::from_text(&text)).unwrap_or_default();
        app.insert_resource(Respected::with(saved))
            .insert_resource(Store(Arc::clone(&self.store)))
            .add_systems(OpenGame, read_again)
            .add_systems(Last, save.run_if(on_message::<Contested>));
    }
}

/// In another game, the riders know another driver.
fn read_again(mut respected: ResMut<Respected>, store: Res<Store>) {
    let text = store.0.load().unwrap_or_default();
    *respected = Respected::with(Respect::from_text(&text));
}

fn save(respected: Res<Respected>, store: Res<Store>) {
    if let Err(error) = store.0.save(&respected.respect.to_text()) {
        warn!("what the riders think is not saved: {error}");
    }
}
