//! Which texts belong to which game.

use std::{collections::HashMap, sync::Mutex};

use super::*;
use crate::adapters::MemoryStore;

/// A device that keeps its texts between two starts.
#[derive(Default)]
struct Device(Mutex<HashMap<String, MemoryStore>>);

impl Device {
    fn text(&self, name: &str) -> MemoryStore {
        self.0.lock().unwrap().entry(name.into()).or_default().clone()
    }

    fn start(&self) -> Games {
        Games::new(|name| self.text(name))
    }
}

#[test]
fn the_game_from_before_is_the_first_one() {
    // Players have these texts. Another name would lose their money without a word.
    let device = Device::default();
    for kept in ["savings", "yards", "map", "riders"] {
        device.text(kept).save(kept).unwrap();
    }
    let games = device.start();
    assert_eq!((games.current(), games.free()), (0, Some(1)));
    for (kept, name) in Kept::ALL.into_iter().zip(["savings", "yards", "map", "riders"]) {
        assert_eq!(games.store(kept).load().as_deref(), Some(name));
        assert_eq!(kept.name(2), format!("{name}-3"));
    }
}

#[test]
fn each_game_keeps_its_own_texts() {
    let device = Device::default();
    let games = device.start();
    let money = games.store(Kept::Savings);
    money.save("cash 1").unwrap();
    games.choose(1);
    assert_eq!(money.load(), None);
    money.save("cash 2").unwrap();
    assert_eq!(games.savings(0).as_deref(), Some("cash 1"));
    assert_eq!(games.savings(1).as_deref(), Some("cash 2"));
    assert_eq!(device.start().current(), 1, "the next start opens the game played last");
}

#[test]
fn a_damaged_last_game_is_the_first_one() {
    for text in ["", "last", "last 0", "last 4", "last -1", "2"] {
        let device = Device::default();
        device.text("games").save(text).unwrap();
        assert_eq!(device.start().current(), 0, "{text}");
    }
}

#[test]
fn an_erased_game_leaves_a_free_place_and_the_others_alone() {
    let games = Device::default().start();
    for game in 0..GAMES {
        games.choose(game);
        for kept in Kept::ALL {
            games.store(kept).save("cash 5").unwrap();
        }
    }
    assert_eq!(games.free(), None);
    games.erase(1).unwrap();
    assert_eq!(games.free(), Some(1));
    assert!(games.savings(0).is_some() && games.savings(2).is_some());
    games.choose(1);
    assert!(Kept::ALL.iter().all(|kept| games.store(*kept).load().as_deref() == Some("")));
}
