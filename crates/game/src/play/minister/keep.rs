//! Keeps what the rivers remember between two starts of the game.

use std::sync::Arc;

use benskin_sim::riverside::Bond;
use bevy::prelude::*;

use super::Rivers;
use crate::{games::OpenGame, ports::TextStore};

#[derive(Resource)]
struct Store(Arc<dyn TextStore>);

/// Keeps what the rivers remember of the player.
pub struct KeepRiversPlugin {
    store: Arc<dyn TextStore>,
}

impl KeepRiversPlugin {
    /// The plugin that keeps it in `store`.
    pub fn new(store: impl TextStore) -> Self {
        Self { store: Arc::new(store) }
    }
}

impl Plugin for KeepRiversPlugin {
    fn build(&self, app: &mut App) {
        let saved = self.store.load().map(|text| Bond::from_text(&text)).unwrap_or_default();
        app.insert_resource(Rivers::with(saved))
            .insert_resource(Store(Arc::clone(&self.store)))
            .add_systems(OpenGame, read_again)
            .add_systems(Last, save.run_if(resource_changed::<Rivers>));
    }
}

/// In another game, the rivers know another driver.
fn read_again(mut rivers: ResMut<Rivers>, store: Res<Store>) {
    *rivers = Rivers::with(Bond::from_text(&store.0.load().unwrap_or_default()));
}

fn save(rivers: Res<Rivers>, store: Res<Store>, mut last: Local<Option<Bond>>) {
    let known = last.replace(rivers.bond);
    // Who only opened the game has nothing new to keep.
    if known.is_none_or(|known| known == rivers.bond) {
        return;
    }
    if let Err(error) = store.0.save(&rivers.bond.to_text()) {
        warn!("what the rivers remember is not saved: {error}");
    }
}
