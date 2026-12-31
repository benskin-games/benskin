//! The games that the player keeps on this device. Each one has its own money, bike, owners of yards,
//! map and riders. The settings belong to the player, so every game shares them.
//!
//! A plugin that keeps something for one game takes its store from [`Games::store`], and reads it
//! again in the schedule [`OpenGame`].

use std::{
    io,
    sync::{
        Arc,
        atomic::{AtomicUsize, Ordering},
    },
};

use bevy::{ecs::schedule::ScheduleLabel, prelude::*};

use crate::ports::TextStore;

/// How many games the player can keep.
pub const GAMES: usize = 3;

/// A text that belongs to one game.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kept {
    /// [The money, the bike and the day](crate::savings). A game exists once it has this text.
    Savings,
    /// [How the owners of the yards feel](crate::yards).
    Yards,
    /// What the player found on the map.
    Map,
    /// [What the other riders think](crate::rivals).
    Riders,
    /// [The poles that lie across a street](crate::fallen_poles).
    Poles,
    /// [What the rivers remember](crate::minister).
    Rivers,
    /// [Whether the police look for the player](crate::witnesses).
    Witnesses,
    /// [What decides everything that is left to chance](crate::seeds).
    Seed,
}

impl Kept {
    const ALL: [Self; 8] = [
        Self::Savings,
        Self::Yards,
        Self::Map,
        Self::Riders,
        Self::Poles,
        Self::Rivers,
        Self::Witnesses,
        Self::Seed,
    ];

    /// The name of the text in this game. Players have these texts: another name would lose them. The
    /// first game has the names from before there were several.
    fn name(self, game: usize) -> String {
        let name = match self {
            Self::Savings => "savings",
            Self::Yards => "yards",
            Self::Map => "map",
            Self::Riders => "riders",
            Self::Poles => "poles",
            Self::Rivers => "rivers",
            Self::Witnesses => "witnesses",
            Self::Seed => "seed",
        };
        if game == 0 { name.into() } else { format!("{name}-{}", game + 1) }
    }
}

type Store = Arc<dyn TextStore>;

struct Shelf {
    texts: [[Store; Kept::ALL.len()]; GAMES],
    /// Which game the player played last.
    last: Store,
    current: AtomicUsize,
}

/// Every game of the player, and the one that they play now.
#[derive(Resource, Clone)]
pub struct Games(Arc<Shelf>);

impl Games {
    /// The games whose texts `open` finds by their name. The current one is the one played last.
    pub fn new<S: TextStore>(open: impl Fn(&str) -> S) -> Self {
        let open = |name: &str| -> Store { Arc::new(open(name)) };
        let last = open("games");
        let current = last.load().and_then(|text| {
            let number: usize = text.trim().strip_prefix("last ")?.parse().ok()?;
            number.checked_sub(1).filter(|game| *game < GAMES)
        });
        let texts = std::array::from_fn(|game| Kept::ALL.map(|kept| open(&kept.name(game))));
        Self(Arc::new(Shelf { texts, last, current: AtomicUsize::new(current.unwrap_or(0)) }))
    }

    /// The game that the player plays now, from 0.
    #[must_use]
    pub fn current(&self) -> usize {
        self.0.current.load(Ordering::Relaxed)
    }

    /// The store of this text in the game that the player plays, also after they open another one.
    #[must_use]
    pub fn store(&self, kept: Kept) -> impl TextStore + use<> {
        CurrentStore { games: self.clone(), kept }
    }

    /// The savings of this game, or `None` when there is no such game.
    #[must_use]
    pub fn savings(&self, game: usize) -> Option<String> {
        let text = self.0.texts.get(game)?[Kept::Savings as usize].load()?;
        (!text.trim().is_empty()).then_some(text)
    }

    /// The first place that has no game.
    #[must_use]
    pub fn free(&self) -> Option<usize> {
        (0..GAMES).find(|game| self.savings(*game).is_none())
    }

    /// Takes every text of this game away. The savings go last: until then, the game is still there.
    fn erase(&self, game: usize) -> io::Result<()> {
        let Some(texts) = self.0.texts.get(game) else { return Ok(()) };
        // A new player has no text yet, and gets none.
        let mut written = texts.iter().rev().filter(|text| text.load().is_some());
        written.try_for_each(|text| text.save(""))
    }

    fn choose(&self, game: usize) {
        self.0.current.store(game, Ordering::Relaxed);
        if let Err(error) = self.0.last.save(&format!("last {}", game + 1)) {
            warn!("the game played last is not saved: {error}");
        }
    }
}

/// One text of the current game.
struct CurrentStore {
    games: Games,
    kept: Kept,
}

impl CurrentStore {
    fn text(&self) -> &Store {
        &self.games.0.texts[self.games.current()][self.kept as usize]
    }
}

impl TextStore for CurrentStore {
    fn load(&self) -> Option<String> {
        self.text().load()
    }

    fn save(&self, text: &str) -> io::Result<()> {
        self.text().save(text)
    }
}

/// Reads everything that belongs to one game again. It runs at once, so that nothing of the game
/// before is ever written into the one that opens.
#[derive(ScheduleLabel, Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct OpenGame;

/// Lets the player keep several games.
pub struct GamesPlugin(pub Games);

impl Plugin for GamesPlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(self.0.clone()).init_schedule(OpenGame);
    }
}

/// Opens this game, as the player left it.
pub fn open(world: &mut World, game: usize) {
    world.resource::<Games>().choose(game);
    world.run_schedule(OpenGame);
}

/// Begins a new game in this place. A game that was there is lost.
///
/// # Errors
///
/// The device refuses to write. Then the player stays in the game that they had.
pub fn begin(world: &mut World, game: usize) -> io::Result<()> {
    world.resource::<Games>().erase(game)?;
    open(world, game);
    Ok(())
}

#[cfg(test)]
mod tests;
