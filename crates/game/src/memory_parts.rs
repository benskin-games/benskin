//! Says how much memory the textures, the models and the sounds take, and how large the window is, when
//! `just memory` asks.
//!
//! The command runs beside the game, so the two talk through two small texts in the settings folder.
//! The command writes a new number in one, and the game answers in the other. Without a question, the
//! game only reads the first text once a second.

use std::{fmt::Write, sync::Arc, time::Duration};

use bevy::{prelude::*, time::Real, window::PrimaryWindow};

use crate::ports::TextStore;

mod drawing;
mod ram;

use drawing::{Counter, Drawing};
use ram::Ram;

/// How often the game looks for a question.
const LOOK_EVERY: Duration = Duration::from_secs(1);

/// Answers `just memory`.
pub struct MemoryPartsPlugin(Texts);

/// Where the two texts are.
#[derive(Resource, Clone)]
struct Texts {
    asked: Arc<dyn TextStore>,
    answer: Arc<dyn TextStore>,
}

impl MemoryPartsPlugin {
    /// The plugin that finds its two texts with `open`, which takes their names.
    /// `scripts/memory-parts.mjs` has the same names.
    pub fn new<Store: TextStore>(open: impl Fn(&str) -> Store) -> Self {
        Self(Texts {
            asked: Arc::new(open("memory-asked")),
            answer: Arc::new(open("memory-parts")),
        })
    }
}

impl Plugin for MemoryPartsPlugin {
    fn build(&self, app: &mut App) {
        let counter = Counter::default();
        drawing::count_in(app, &counter);
        app.insert_resource(self.0.clone()).insert_resource(counter).add_systems(Last, answer);
    }
}

/// Which question the game answered last, and the one it counts for now.
#[derive(Default)]
struct Questions {
    last: Option<String>,
    counting: bool,
}

fn answer(
    texts: Res<Texts>,
    counter: Res<Counter>,
    ram: Ram,
    window: Option<Single<&Window, With<PrimaryWindow>>>,
    time: Res<Time<Real>>,
    mut wait: Local<Duration>,
    mut questions: Local<Questions>,
) {
    if questions.counting {
        // The chip answers a frame or two later.
        let Some(drawing) = counter.answer() else { return };
        questions.counting = false;
        let question = questions.last.as_deref().unwrap_or_default();
        let window = window.map(|window| window.physical_size());
        if let Err(error) = texts.answer.save(&written(question, &ram, drawing, window)) {
            warn!("cannot say what takes the memory: {error}");
        }
    }
    *wait = wait.saturating_sub(time.delta());
    if !wait.is_zero() {
        return;
    }
    *wait = LOOK_EVERY;
    let asked =
        texts.asked.load().map(|text| text.trim().to_owned()).filter(|text| !text.is_empty());
    if asked.is_some() && asked != questions.last {
        questions.last = asked;
        questions.counting = true;
        counter.ask();
    }
}

/// The answer: the question, then a name and a number on each line, in bytes for memory and in pixels for
/// the window. The last line says that the text is whole, because the command may read it while the game
/// writes.
fn written(question: &str, ram: &Ram, drawing: Option<Drawing>, window: Option<UVec2>) -> String {
    let mut text = format!("asked {question}\n");
    let mut line = |name: &str, number: u64| {
        // Nothing can go wrong in a text.
        let _ = writeln!(text, "{name} {number}");
    };
    line("ram-textures", ram.textures());
    line("ram-models", ram.models());
    line("ram-sounds", ram.sounds());
    if let Some(drawing) = drawing {
        line("graphics-textures", drawing.textures);
        line("graphics-models", drawing.models);
        if let Some(whole) = drawing.whole {
            line("graphics-used", whole.used);
            line("graphics-reserved", whole.reserved);
        }
    }
    if let Some(window) = window {
        line("window-width", window.x.into());
        line("window-height", window.y.into());
    }
    text.push_str("end\n");
    text
}

#[cfg(test)]
mod tests;
