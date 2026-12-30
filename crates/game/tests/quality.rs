//! The player's quality tier: kept between starts, changeable with the keys,
//! and turned into renderer settings the player can see.

use benskin::{
    adapters::{FileStore, MemoryStore},
    add_game_plugins,
    ports::TextStore,
    quality::{AwaitingFirstChoice, QualityChoice, QualityPlugin, tier_for_key},
};
use benskin_sim::quality::{Platform, Quality};
use bevy::{
    light::{CascadeShadowConfig, DirectionalLightShadowMap},
    prelude::*,
};

fn app_with(store: impl TextStore) -> App {
    let mut app = App::new();
    app.add_plugins(MinimalPlugins)
        .init_resource::<ButtonInput<KeyCode>>()
        .add_plugins(QualityPlugin::new(store));
    app.update();
    app
}

/// An app with what the quality system touches: a camera, a sun and a shadow map.
fn rendered_app(store: impl TextStore, platform: Platform) -> (App, Entity) {
    let mut app = App::new();
    app.add_plugins(MinimalPlugins)
        .init_resource::<ButtonInput<KeyCode>>()
        .insert_resource(DirectionalLightShadowMap { size: 2048 })
        .add_plugins(QualityPlugin::new(store).on(platform));
    let camera = app.world_mut().spawn(Camera3d::default()).id();
    app.world_mut().spawn(DirectionalLight::default());
    app.update();
    (app, camera)
}

/// Presses `key` once, with nothing left over from an earlier press.
fn tap(app: &mut App, key: KeyCode) {
    let mut keys = app.world_mut().resource_mut::<ButtonInput<KeyCode>>();
    keys.clear();
    keys.release(key);
    keys.press(key);
}

fn chosen(app: &App) -> Quality {
    app.world().resource::<QualityChoice>().tier
}

fn msaa_samples(app: &App, camera: Entity) -> Option<u32> {
    app.world().entity(camera).get::<Msaa>().map(Msaa::samples)
}

fn shadows_enabled(app: &mut App) -> Option<bool> {
    let mut query = app.world_mut().query::<&DirectionalLight>();
    query.single(app.world()).ok().map(|light| light.shadow_maps_enabled)
}

fn shadow_map_size(app: &App) -> usize {
    app.world().resource::<DirectionalLightShadowMap>().size
}

fn cascade_count(app: &mut App) -> Option<usize> {
    let mut query = app.world_mut().query::<&CascadeShadowConfig>();
    query.single(app.world()).ok().map(|config| config.bounds.len())
}

#[test]
fn first_start_keeps_the_default_until_the_player_picks() {
    let app = app_with(MemoryStore::default());
    assert_eq!(chosen(&app), Quality::Medium);
    assert!(app.world().resource::<AwaitingFirstChoice>().0);
}

#[test]
fn a_saved_choice_wins_at_start() {
    let store = MemoryStore::default();
    store.save(Quality::Low.name()).unwrap();
    let app = app_with(store);
    assert_eq!(chosen(&app), Quality::Low);
    assert!(!app.world().resource::<AwaitingFirstChoice>().0);
}

#[test]
fn each_digit_picks_its_tier() {
    for (key, expected) in [
        (KeyCode::Digit1, Quality::Low),
        (KeyCode::Digit2, Quality::Medium),
        (KeyCode::Digit3, Quality::High),
    ] {
        let store = MemoryStore::default();
        let mut app = app_with(store.clone());
        tap(&mut app, key);
        app.update();
        assert_eq!(chosen(&app), expected, "{key:?}");
        assert_eq!(store.load().as_deref(), Some(expected.name()), "{key:?}");
        assert!(!app.world().resource::<AwaitingFirstChoice>().0, "{key:?}");
    }
}

#[test]
fn the_keys_name_their_tier() {
    assert_eq!(tier_for_key(KeyCode::Digit1, Quality::High), Some(Quality::Low));
    assert_eq!(tier_for_key(KeyCode::Digit2, Quality::High), Some(Quality::Medium));
    assert_eq!(tier_for_key(KeyCode::Digit3, Quality::Low), Some(Quality::High));
    assert_eq!(tier_for_key(KeyCode::KeyQ, Quality::Low), None);
}

#[test]
fn f1_goes_to_the_next_tier_and_wraps() {
    assert_eq!(tier_for_key(KeyCode::F1, Quality::Low), Some(Quality::Medium));
    assert_eq!(tier_for_key(KeyCode::F1, Quality::Medium), Some(Quality::High));
    assert_eq!(tier_for_key(KeyCode::F1, Quality::High), Some(Quality::Low));
}

#[test]
fn f1_cycles_through_the_three_tiers() {
    let mut app = app_with(MemoryStore::default());
    for expected in [Quality::High, Quality::Low, Quality::Medium] {
        tap(&mut app, KeyCode::F1);
        app.update();
        assert_eq!(chosen(&app), expected);
    }
}

#[test]
fn another_key_changes_nothing() {
    let store = MemoryStore::default();
    let mut app = app_with(store.clone());
    tap(&mut app, KeyCode::KeyQ);
    app.update();
    assert_eq!(chosen(&app), Quality::Medium);
    assert_eq!(store.load(), None);
}

#[test]
fn every_tier_of_every_platform_reaches_the_camera_the_light_and_the_shadow_map() {
    // Written out, not read from `settings()`: a wrong table must fail here.
    let plain = (1, false, 1024, 1);
    let (shadows, sharp) = ((2, true, 2048, 2), (4, true, 4096, 4));
    let sharpest = (4, true, 4096, 4);
    let platforms = [
        (Platform::Browser, [plain, shadows, sharp]),
        // On its highest tier, a phone takes the edges and the shadow map of Medium.
        (Platform::Phone, [plain, shadows, shadows]),
        (Platform::BuiltInChip, [plain, shadows, sharpest]),
        (Platform::Computer, [shadows, sharp, sharpest]),
    ];
    for (platform, tiers) in platforms {
        for (quality, (samples, shadows, map, cascades)) in Quality::ALL.into_iter().zip(tiers) {
            let store = MemoryStore::default();
            store.save(quality.name()).unwrap();
            let (mut app, camera) = rendered_app(store, platform);
            let capped = if cfg!(target_arch = "wasm32") { cascades.min(1) } else { cascades };
            let at = format!("{quality:?} on {platform:?}");
            assert_eq!(msaa_samples(&app, camera), Some(samples), "{at}: MSAA");
            assert_eq!(shadows_enabled(&mut app), Some(shadows), "{at}: shadows");
            assert_eq!(shadow_map_size(&app), map, "{at}: shadow map");
            assert_eq!(cascade_count(&mut app), Some(capped), "{at}: cascades");
        }
    }
}

#[test]
fn a_new_player_in_a_browser_or_on_a_phone_starts_on_the_lowest_tier() {
    for platform in [Platform::Browser, Platform::Phone, Platform::BuiltInChip] {
        let (app, _) = rendered_app(MemoryStore::default(), platform);
        assert_eq!(chosen(&app), Quality::Low, "{platform:?}");
    }
}

#[test]
fn a_key_changes_the_tier_the_store_and_the_picture_in_the_same_session() {
    let store = MemoryStore::default();
    store.save(Quality::Medium.name()).unwrap();
    let (mut app, camera) = rendered_app(store.clone(), Platform::Phone);
    assert_eq!(chosen(&app), Quality::Medium);

    tap(&mut app, KeyCode::Digit1);
    app.update();

    assert_eq!(chosen(&app), Quality::Low);
    assert_eq!(store.load().as_deref(), Some("low"));
    assert_eq!(msaa_samples(&app, camera), Some(1));
    assert_eq!(shadows_enabled(&mut app), Some(false));
    assert_eq!(shadow_map_size(&app), 1024);
    assert_eq!(cascade_count(&mut app), Some(1));
}

#[test]
fn the_game_app_installs_the_quality_plugin() {
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, TransformPlugin))
        .init_resource::<Assets<Mesh>>()
        .init_resource::<Assets<StandardMaterial>>();

    add_game_plugins(&mut app, MemoryStore::default());

    assert!(app.is_plugin_added::<QualityPlugin>());
    assert!(app.world().contains_resource::<QualityChoice>());
}

fn temp_path(name: &str) -> std::path::PathBuf {
    std::env::temp_dir().join(format!("benskin-quality-{}-{name}.txt", std::process::id()))
}

#[test]
fn the_file_store_keeps_the_choice_between_runs() {
    let path = temp_path("round-trip");
    let _ = std::fs::remove_file(&path);
    let store = FileStore::new(path.clone());
    assert_eq!(store.load(), None);
    store.save(Quality::High.name()).unwrap();
    assert_eq!(FileStore::new(path.clone()).load().as_deref(), Some("high"));
    std::fs::remove_file(&path).unwrap();
}

#[test]
fn the_file_store_creates_the_folder_it_saves_into() {
    let folder =
        std::env::temp_dir().join(format!("benskin-quality-{}-new-folder", std::process::id()));
    let _ = std::fs::remove_dir_all(&folder);
    let path = folder.join("nested").join("quality.txt");

    let store = FileStore::new(path.clone());
    assert_eq!(store.load(), None);
    store.save(Quality::Low.name()).unwrap();

    assert_eq!(FileStore::new(path).load().as_deref(), Some("low"));
    std::fs::remove_dir_all(&folder).unwrap();
}

#[test]
fn a_corrupt_settings_file_means_no_choice() {
    let path = temp_path("corrupt");
    std::fs::write(&path, "ultra-max!!").unwrap();
    let app = app_with(FileStore::new(path.clone()));
    assert_eq!(chosen(&app), Quality::Medium);
    assert!(app.world().resource::<AwaitingFirstChoice>().0);
    std::fs::remove_file(&path).unwrap();
}
