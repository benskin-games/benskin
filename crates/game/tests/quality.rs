//! The player's quality tier: kept between starts, changeable with the keys.

use benskin::quality::{
    AwaitingFirstChoice, FileQualityStore, MemoryQualityStore, QualityChoice, QualityPlugin,
    QualityStore,
};
use benskin_sim::quality::Quality;
use bevy::prelude::*;

fn app_with(store: impl QualityStore) -> App {
    let mut app = App::new();
    app.add_plugins(MinimalPlugins)
        .init_resource::<ButtonInput<KeyCode>>()
        .add_plugins(QualityPlugin::new(store));
    app.update();
    app
}

/// Presses `key` once, with nothing left over from an earlier press.
fn tap(app: &mut App, key: KeyCode) {
    let mut keys = app.world_mut().resource_mut::<ButtonInput<KeyCode>>();
    keys.clear();
    keys.release(key);
    keys.press(key);
}

fn chosen(app: &App) -> Quality {
    app.world().resource::<QualityChoice>().0
}

#[test]
fn first_start_keeps_the_default_until_the_player_picks() {
    let app = app_with(MemoryQualityStore::default());
    assert_eq!(chosen(&app), Quality::Medium);
    assert!(app.world().resource::<AwaitingFirstChoice>().0);
}

#[test]
fn a_saved_choice_wins_at_start() {
    let store = MemoryQualityStore::default();
    store.save(Quality::Low).unwrap();
    let app = app_with(store);
    assert_eq!(chosen(&app), Quality::Low);
    assert!(!app.world().resource::<AwaitingFirstChoice>().0);
}

#[test]
fn pressing_three_picks_and_saves_high() {
    let store = MemoryQualityStore::default();
    let mut app = app_with(store.clone());
    tap(&mut app, KeyCode::Digit3);
    app.update();
    assert_eq!(chosen(&app), Quality::High);
    assert_eq!(store.load(), Some(Quality::High));
    assert!(!app.world().resource::<AwaitingFirstChoice>().0);
}

#[test]
fn f1_cycles_through_the_three_tiers() {
    let mut app = app_with(MemoryQualityStore::default());
    for expected in [Quality::High, Quality::Low, Quality::Medium] {
        tap(&mut app, KeyCode::F1);
        app.update();
        assert_eq!(chosen(&app), expected);
    }
}

#[test]
fn another_key_changes_nothing() {
    let store = MemoryQualityStore::default();
    let mut app = app_with(store.clone());
    tap(&mut app, KeyCode::KeyQ);
    app.update();
    assert_eq!(chosen(&app), Quality::Medium);
    assert_eq!(store.load(), None);
}

fn temp_path(name: &str) -> std::path::PathBuf {
    std::env::temp_dir().join(format!("benskin-quality-{}-{name}.txt", std::process::id()))
}

#[test]
fn the_file_store_keeps_the_choice_between_runs() {
    let path = temp_path("round-trip");
    let _ = std::fs::remove_file(&path);
    let store = FileQualityStore::new(path.clone());
    assert_eq!(store.load(), None);
    store.save(Quality::High).unwrap();
    assert_eq!(FileQualityStore::new(path.clone()).load(), Some(Quality::High));
    std::fs::remove_file(&path).unwrap();
}

#[test]
fn a_corrupt_settings_file_means_no_choice() {
    let path = temp_path("corrupt");
    std::fs::write(&path, "ultra-max!!").unwrap();
    assert_eq!(FileQualityStore::new(path.clone()).load(), None);
    std::fs::remove_file(&path).unwrap();
}
