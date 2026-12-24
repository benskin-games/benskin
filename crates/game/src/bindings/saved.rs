//! Keeps the player's controls between two starts, as one line for each action.

use std::sync::Arc;

use bevy::prelude::*;

use super::{Action, Bindings, Column, Input, PadPart, keys::from_saved};
use crate::{adapters, ports::TextStore};

/// An empty box in the saved text.
const EMPTY: &str = "-";
/// The line of what a key types begins with this.
const TYPES: &str = "types";

impl Bindings {
    pub(super) fn to_text(&self) -> String {
        let name = |input| match input {
            Some(Input::Key(key)) => format!("{key:?}"),
            Some(Input::Pad(part)) => part.saved_name(),
            None => EMPTY.into(),
        };
        let lines = Action::ALL.map(|action| {
            let boxes = Column::ALL.map(|column| name(self.at(action, column)));
            format!("{} {}\n", action.saved_name(), boxes.join(" "))
        });
        let typed = self.typed.iter().map(|(key, sign)| format!("{TYPES} {key:?} {sign}\n"));
        lines.into_iter().chain(typed).collect()
    }

    /// Reads the saved text. `None` when a box cannot be read, or when two actions share something.
    ///
    /// It passes over an action that it does not know, from a newer version. An action without a
    /// line, from an older version, keeps its first keys unless the player gave them to another.
    pub(super) fn from_text(text: &str) -> Option<Self> {
        let first = Self::default();
        let mut read = first.clone();
        read.keys = default();
        read.pads = default();
        let mut found = Vec::new();
        for line in text.lines().filter(|line| !line.trim().is_empty()) {
            let words: Vec<_> = line.split_whitespace().collect();
            if let [TYPES, key, sign] = words[..] {
                let mut signs = sign.chars();
                if let (Some(key), Some(sign), None) = (from_saved(key), signs.next(), signs.next())
                {
                    read.learn(key, sign);
                }
                continue;
            }
            let [action, key, other, pad] = words[..] else { return None };
            let known = Action::ALL.into_iter().find(|known| known.saved_name() == action);
            let Some(action) = known else { continue };
            for (column, name) in Column::ALL.into_iter().zip([key, other, pad]) {
                if name == EMPTY {
                    continue;
                }
                let input = match column {
                    Column::Pad => {
                        PadPart::from_saved(name).filter(|part| action.takes(*part)).map(Input::Pad)
                    }
                    _ => from_saved(name).map(Input::Key),
                }?;
                if read.holder(input).is_some() {
                    return None;
                }
                read.set(action, column, Some(input));
            }
            found.push(action);
        }
        if found.is_empty() {
            return None;
        }
        for action in Action::ALL.into_iter().filter(|action| !found.contains(action)) {
            for column in Column::ALL {
                let input = first.at(action, column);
                let free = input.filter(|input| read.holder(*input).is_none());
                read.set(action, column, free);
            }
        }
        Some(read)
    }
}

/// The store that this build uses.
#[must_use]
pub fn platform_store() -> impl TextStore {
    adapters::platform_store("controls")
}

#[derive(Resource)]
struct Store(Arc<dyn TextStore>);

/// Loads the player's controls, and saves each change.
pub struct BindingsPlugin {
    store: Arc<dyn TextStore>,
}

impl BindingsPlugin {
    /// The plugin that keeps the controls in `store`.
    pub fn new(store: impl TextStore) -> Self {
        Self { store: Arc::new(store) }
    }
}

impl Plugin for BindingsPlugin {
    fn build(&self, app: &mut App) {
        let saved = self.store.load().and_then(|text| Bindings::from_text(&text));
        app.insert_resource(saved.unwrap_or_default())
            .insert_resource(Store(Arc::clone(&self.store)))
            .add_systems(Last, save.run_if(resource_changed::<Bindings>));
    }
}

fn save(bindings: Res<Bindings>, store: Res<Store>, mut before: Local<Option<Bindings>>) {
    let known = before.replace(bindings.clone());
    if known.is_none_or(|known| known == *bindings) {
        return;
    }
    if let Err(error) = store.0.save(&bindings.to_text()) {
        warn!("the controls are not saved: {error}");
    }
}
