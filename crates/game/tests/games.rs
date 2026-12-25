//! Goes on with a saved game, and begins a new one, without a window.

use std::{
    collections::HashMap,
    sync::{Arc, Mutex, PoisonError},
    time::Duration,
};

use benskin::{
    SimulationPlugin,
    adapters::MemoryStore,
    bike::{Bike, Fitted},
    games::{Games, GamesPlugin, Kept},
    ground::Shape,
    hud::HudPlugin,
    look::LookPlugin,
    mini_map::{Found, MiniMapPlugin},
    parts::Damage,
    ports::TextStore,
    purse::Purse,
    quality::QualityPlugin,
    rivals::{Contested, KeepRespectPlugin, Respected},
    savings::SavingsPlugin,
    settings::SettingsPlugin,
    settings_page::{GameAsk, Page, Press, SettingsPagePlugin, TitlePlugin},
    theft::Lent,
    view::ViewPlugin,
    weather::{Day, DaysBefore},
    yards::{Yards, YardsMemoryPlugin, YardsPlugin},
};
use benskin_sim::{
    colleagues::Opinion,
    parts::{Broken, Part},
    relief::Relief,
    shop::{Item, Kit},
    theft::loan::Loan,
};
use bevy::{
    a11y::AccessibilityPlugin,
    camera::CameraPlugin,
    gizmos::GizmoAsset,
    input::{
        ButtonState, InputPlugin,
        keyboard::{Key, KeyboardInput, NativeKey},
        touch::{TouchInput, TouchPhase},
    },
    mesh::MeshPlugin,
    prelude::*,
    text::TextPlugin,
    time::TimeUpdateStrategy,
    ui::{UiGlobalTransform, UiPlugin},
    window::{PrimaryWindow, WindowResolution},
};

/// The savings of a player whose wheel is bent.
const BENT: &str = "cash 8250\nmobile 300\ndays 12\nsecond 940\nhas umbrella\nbroken wheel\nlent bike\nwaits padlock\n";

/// A device that keeps its texts between two starts.
#[derive(Clone, Default)]
struct Device(Arc<Mutex<HashMap<String, MemoryStore>>>);

impl Device {
    fn text(&self, name: &str) -> MemoryStore {
        self.0
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .entry(name.into())
            .or_default()
            .clone()
    }

    fn with(texts: &[(&str, &str)]) -> Self {
        let device = Self::default();
        for (name, text) in texts {
            assert!(device.text(name).save(text).is_ok());
        }
        // This player chose a tier long ago.
        assert!(device.text("quality").save("low").is_ok());
        device
    }

    fn start(&self) -> App {
        self.start_on(Vec2::new(844.0, 390.0))
    }

    fn start_on(&self, screen: Vec2) -> App {
        let games = Games::new(|name| self.text(name));
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, TransformPlugin, InputPlugin))
            .add_plugins((AssetPlugin::default(), ImagePlugin::default(), CameraPlugin))
            .add_plugins(MeshPlugin)
            .init_asset::<Shader>()
            .init_asset::<StandardMaterial>()
            .init_asset::<GizmoAsset>()
            .init_asset::<TextureAtlasLayout>()
            .add_plugins((AccessibilityPlugin, TextPlugin, UiPlugin))
            .add_plugins((
                (SimulationPlugin, ViewPlugin, HudPlugin, YardsPlugin),
                LookPlugin::new(self.text("look")),
                QualityPlugin::new(self.text("quality")),
                SettingsPlugin::new(self.text("settings")),
                SettingsPagePlugin,
                TitlePlugin,
                (
                    SavingsPlugin::new(games.store(Kept::Savings)),
                    KeepRespectPlugin::new(games.store(Kept::Riders)),
                ),
                YardsMemoryPlugin::new(games.store(Kept::Yards)),
                MiniMapPlugin::new(games.store(Kept::Map)),
                GamesPlugin(games),
            ))
            .add_message::<Contested>()
            .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(16)))
            .insert_resource(Shape(Relief::flat()));
        let resolution = WindowResolution::new(screen.x as u32, screen.y as u32);
        app.world_mut().spawn((PrimaryWindow, Window { resolution, ..default() }));
        app.finish();
        app.cleanup();
        frames(&mut app, 5);
        app
    }

    fn saved(&self, name: &str) -> String {
        self.text(name).load().unwrap_or_default()
    }
}

fn frames(app: &mut App, count: u32) {
    (0..count).for_each(|_| app.update());
}

fn window(app: &mut App) -> Entity {
    let world = app.world_mut();
    world
        .query_filtered::<Entity, With<PrimaryWindow>>()
        .single(world)
        .unwrap_or(Entity::PLACEHOLDER)
}

fn tap(app: &mut App, key_code: KeyCode) {
    let window = window(app);
    for state in [ButtonState::Pressed, ButtonState::Released] {
        app.world_mut().write_message(KeyboardInput {
            key_code,
            logical_key: Key::Unidentified(NativeKey::Unidentified),
            state,
            text: None,
            repeat: false,
            window,
        });
        app.update();
    }
    frames(app, 2);
}

/// Touches a button that shows, and lifts the finger.
fn press(app: &mut App, wanted: Press) {
    let window = window(app);
    let world = app.world_mut();
    let mut buttons = world.query::<(&Press, &UiGlobalTransform, &InheritedVisibility)>();
    let mut shown = buttons.iter(world).filter(|(press, _, seen)| **press == wanted && seen.get());
    let position = shown.next().map(|(_, place, _)| place.translation);
    assert!(position.is_some(), "{wanted:?} does not show");
    let position = position.unwrap_or_default();
    for phase in [TouchPhase::Started, TouchPhase::Ended] {
        let touch = TouchInput { phase, position, window, force: None, id: 1 };
        app.world_mut().write_message(touch);
        app.update();
    }
    frames(app, 2);
}

fn asks(app: &App) -> bool {
    let waits = app.world().resource::<Time<Virtual>>().is_paused();
    let asks = app.world().resource::<Page>().shows_title();
    assert_eq!(waits, asks, "the ride waits for an answer, and only then");
    asks
}

fn bike(app: &mut App) -> (Kit, Broken) {
    let world = app.world_mut();
    let mut bikes = world.query_filtered::<(&Fitted, &Damage), With<Bike>>();
    bikes.single(world).map(|(fitted, damage)| (fitted.0, damage.0)).unwrap_or_default()
}

/// Whether the player rides the old bike of the owner.
fn is_lent(app: &mut App) -> bool {
    let world = app.world_mut();
    let mut bikes = world.query_filtered::<&Lent, With<Bike>>();
    bikes.single(world).is_ok_and(|lent| lent.0 != Loan::default())
}

fn cash(app: &App) -> i64 {
    app.world().resource::<Purse>().wallet().cash
}

fn words(app: &mut App) -> Vec<String> {
    let world = app.world_mut();
    let mut texts = world.query::<(&Text, &InheritedVisibility)>();
    texts.iter(world).filter(|(_, seen)| seen.get()).map(|(text, _)| text.0.clone()).collect()
}

#[test]
fn a_new_player_rides_at_once() {
    assert!(!asks(&Device::with(&[]).start()));
    // The first start asks for a tier, and one question is enough.
    let device = Device::with(&[("savings", BENT)]);
    device.text("quality").save("").unwrap();
    assert!(!device.start().world().resource::<Page>().shows_title());
}

#[test]
fn the_player_goes_on_with_the_game_from_before() {
    let device = Device::with(&[("savings", BENT)]);
    let mut app = device.start();
    assert!(asks(&app));
    let shown = words(&mut app);
    for wanted in ["Jour 13", "8\u{a0}550\u{a0}FCFA", "1 pièce cassée", "Vide", "Continuer"] {
        assert!(shown.iter().any(|text| text == wanted), "{wanted} is not in {shown:?}");
    }
    tap(&mut app, KeyCode::Enter);
    assert!(!asks(&app));
    assert_eq!(cash(&app), 8_250);
    assert_eq!(bike(&mut app).1, Broken::default().with(Part::Wheel));
    assert!(!words(&mut app).contains(&"Continuer".into()), "the screen is still there");
}

#[test]
fn a_new_game_has_a_whole_bike_and_leaves_the_other_game_alone() {
    let [x, z] = [0; 2];
    let device = Device::with(&[("savings", BENT), ("yards", &format!("yard {x} {z} 1 1 1 1\n"))]);
    let mut app = device.start();
    press(&mut app, Press::Game(GameAsk::New));
    assert!(!asks(&app));
    assert_eq!(bike(&mut app), (Kit::default(), Broken::default()));
    assert!(!is_lent(&mut app));
    assert_eq!((cash(&app), app.world().resource::<DaysBefore>().0), (0, 0));
    assert!(app.world().resource::<Day>().second() < 5, "the new game starts in the morning");

    let map = device.saved("map");
    app.world_mut().resource_mut::<Purse>().update(|wallet| wallet.cash += 500);
    frames(&mut app, 200);
    assert_eq!(device.saved("savings"), BENT);
    assert!(device.saved("savings-2").starts_with("cash 500\n"));
    app.world_mut().resource_mut::<Found>().0.visit((40.0, 8.0));
    frames(&mut app, 2);
    assert_eq!(device.saved("map"), map);
    assert_ne!(device.saved("map-2"), map);

    // The next start marks the game played last, and the other one is still there.
    let mut app = device.start();
    assert!(asks(&app));
    tap(&mut app, KeyCode::ArrowLeft);
    tap(&mut app, KeyCode::Enter);
    assert_eq!(cash(&app), 8_250);
    assert!(bike(&mut app).0.has(Item::Umbrella) && bike(&mut app).1.has(Part::Wheel));
    assert!(is_lent(&mut app));
    let day = app.world().resource::<Day>().second();
    assert!((940..950).contains(&day), "{day}");
}

#[test]
fn what_the_player_found_and_what_others_think_belong_to_one_game() {
    let first = Device::with(&[("savings", BENT)]);
    let mut app = first.start();
    let name = {
        let (x, z) = app.world().resource::<Yards>().0[0].place.from;
        format!("yard {} {} 1 1 0 0\n", x.round(), z.round())
    };
    app.world_mut().resource_mut::<Found>().0.visit((40.0, 8.0));
    frames(&mut app, 2);
    let map = first.saved("map");
    assert!(!map.is_empty());

    let device = Device::with(&[
        ("savings", BENT),
        ("yards", &name),
        ("map", &map),
        ("riders", "respect -100\n"),
    ]);
    let mut app = device.start();
    let known = |app: &App| {
        let angry = app.world().resource::<Yards>().0.iter();
        let angry = angry.filter(|yard| yard.temper != default()).count();
        let opinion = app.world().resource::<Respected>().opinion();
        (angry, app.world().resource::<Found>().0.visited().len(), opinion)
    };
    assert_eq!(known(&app), (1, 1, Opinion::Rival));
    press(&mut app, Press::Game(GameAsk::New));
    assert_eq!(known(&app), (0, 0, Opinion::Stranger));
    frames(&mut app, 200);
    assert_eq!(device.saved("yards"), name);
}

#[test]
fn a_full_shelf_asks_before_a_game_goes_away() {
    let device = Device::with(&[
        ("savings", BENT),
        ("savings-2", "cash 2\n"),
        ("savings-3", "cash 3\n"),
        ("yards-2", "yard 0 0 1 1 1 1\n"),
        ("games", "last 2"),
    ]);
    let mut app = device.start();
    tap(&mut app, KeyCode::KeyN);
    assert!(asks(&app) && words(&mut app).contains(&"Effacer la partie 2\u{a0}?".into()));
    tap(&mut app, KeyCode::Enter);
    assert!(asks(&app) && device.saved("savings-2") == "cash 2\n", "the player keeps it");
    tap(&mut app, KeyCode::KeyN);
    tap(&mut app, KeyCode::KeyN);
    assert!(!asks(&app));
    assert_eq!(cash(&app), 0);
    assert_eq!(
        (device.saved("savings").as_str(), device.saved("savings-3").as_str()),
        (BENT, "cash 3\n")
    );
    assert!(
        device.saved("savings-2").starts_with("cash 0\n") && device.saved("yards-2").is_empty()
    );
}

#[test]
fn the_settings_open_over_the_choice_and_go_back_to_it() {
    let mut app = Device::with(&[("savings", BENT)]).start();
    tap(&mut app, KeyCode::Escape);
    assert!(app.world().resource::<Page>().is_open());
    assert!(app.world().resource::<Time<Virtual>>().is_paused());
    // The key that closes the settings does not also answer the choice.
    tap(&mut app, KeyCode::Enter);
    assert!(asks(&app));
}

#[test]
fn every_button_fits_on_the_smallest_phone() {
    let screen = Vec2::new(568.0, 320.0);
    let mut app = Device::with(&[("savings", BENT)]).start_on(screen);
    let world = app.world_mut();
    let mut buttons =
        world.query::<(&Press, &UiGlobalTransform, &ComputedNode, &InheritedVisibility)>();
    let shown = buttons.iter(world).filter(|(.., seen)| seen.get());
    let mut areas: Vec<_> = shown
        .filter(|(press, ..)| matches!(press, Press::Game(_) | Press::Open))
        .map(|(_, place, node, _)| Rect::from_center_size(place.translation, node.size()))
        .collect();
    assert_eq!(areas.len(), 6);
    while let Some(area) = areas.pop() {
        assert!(area.min.min_element() >= 0.0 && area.max.cmple(screen).all(), "{area:?}");
        assert!(area.height() >= 44.0);
        assert!(areas.iter().all(|other| area.intersect(*other).is_empty()), "{area:?}");
    }
}
