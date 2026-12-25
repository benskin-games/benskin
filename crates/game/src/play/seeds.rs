//! Where chance comes from. Each game has one seed, and each behaviour takes its own from it: the
//! rule is in `benskin_sim::seeds`.
//!
//! Without [`SeedsPlugin`], every start is the same one: tests and measurements rely on that.

use std::sync::Arc;

pub use benskin_sim::seeds::Behaviour;
use benskin_sim::seeds::Seeds as Rule;
use bevy::prelude::*;
use fastrand::Rng;

use crate::{games::OpenGame, ports::TextStore};

/// The seeds of the game that the player plays.
#[derive(Resource, Debug, Clone, Copy, Default, PartialEq, Eq, Deref)]
pub struct Seeds(pub Rule);

/// Random numbers of one behaviour. They start again when its seed changes, as in another game.
#[derive(Debug, Clone, Default)]
pub(crate) struct Dice(Option<(u64, Rng)>);

impl Dice {
    /// The numbers that come from this seed.
    pub(crate) fn of(&mut self, seed: u64) -> &mut Rng {
        if self.0.as_ref().is_none_or(|(known, _)| *known != seed) {
            self.0 = None;
        }
        &mut self.0.get_or_insert_with(|| (seed, Rng::with_seed(seed))).1
    }
}

/// The dice for this number in a row, such as the number of a ride.
pub(crate) fn dice_at(seed: u64, number: u64) -> Rng {
    Rng::with_seed(seed ^ number.wrapping_mul(0x9E37_79B9_7F4A_7C15))
}

/// Reads the seeds of the game that opens. In [`OpenGame`], whatever needs them comes after this.
#[derive(SystemSet, Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ReadSeeds;

/// Gives each game a seed of its own.
pub struct SeedsPlugin {
    store: Arc<dyn TextStore>,
    fresh: fn() -> u64,
    asked: Option<u64>,
}

impl SeedsPlugin {
    /// Keeps the seed in `store`. A game without one takes it from `fresh`.
    pub fn new(store: impl TextStore, fresh: fn() -> u64) -> Self {
        Self { store: Arc::new(store), fresh, asked: None }
    }

    /// Plays every game with this seed, if there is one, and keeps nothing.
    #[must_use]
    pub fn asked(self, seed: Option<u64>) -> Self {
        Self { asked: seed, ..self }
    }
}

#[derive(Resource)]
struct Source {
    store: Arc<dyn TextStore>,
    fresh: fn() -> u64,
    asked: Option<u64>,
}

impl Source {
    /// The seeds of the game that is open now. The next start finds the ones after them.
    fn read(&self) -> Seeds {
        let seeds = self.asked.map(Rule::of_game).unwrap_or_else(|| {
            let known = self.store.load().and_then(|text| Rule::from_text(&text));
            // The seed 0 belongs to the standard game.
            let seeds = known.unwrap_or_else(|| Rule::of_game((self.fresh)().max(1)));
            if let Err(error) = self.store.save(&seeds.next_start().to_text()) {
                warn!("the seed of the game is not saved: {error}");
            }
            seeds
        });
        info!("the seeds of this game: {seeds:?}");
        Seeds(seeds)
    }
}

impl Plugin for SeedsPlugin {
    fn build(&self, app: &mut App) {
        let source =
            Source { store: Arc::clone(&self.store), fresh: self.fresh, asked: self.asked };
        app.insert_resource(source.read())
            .insert_resource(source)
            .add_systems(OpenGame, read_again.in_set(ReadSeeds));
    }
}

fn read_again(source: Res<Source>, mut seeds: ResMut<Seeds>) {
    *seeds = source.read();
}

/// The seed that the player asked for, if any: `BENSKIN_SEED=7` on a computer, or `?seed=7` at the
/// end of the address in a browser. It gives the same game again.
#[must_use]
pub fn asked_seed() -> Option<u64> {
    let asked = asked()?;
    let seed = asked.trim().parse().ok();
    if seed.is_none() {
        warn!("the seed {asked:?} is not a whole number: the game keeps its own");
    }
    seed
}

#[cfg(target_arch = "wasm32")]
fn asked() -> Option<String> {
    let address = web_sys::window()?.location().search().ok()?;
    let mut pairs = address.trim_start_matches('?').split('&');
    pairs.find_map(|pair| pair.strip_prefix("seed=")).map(String::from)
}

#[cfg(not(target_arch = "wasm32"))]
fn asked() -> Option<String> {
    std::env::var("BENSKIN_SEED").ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_dice_go_on_until_the_seed_changes() {
        let mut dice = Dice::default();
        let first = [dice.of(1).u64(..), dice.of(1).u64(..)];
        let mut alone = Rng::with_seed(1);
        assert_eq!(first, [alone.u64(..), alone.u64(..)]);
        assert_eq!(dice.of(2).u64(..), Rng::with_seed(2).u64(..));
    }
}
