//! Reads the page of the evening and the bill of the morning, and pays for a repair between them,
//! without a window.

use std::time::Duration;

use avian3d::prelude::Position;
use benskin::{
    SimulationPlugin,
    adapters::MemoryStore,
    bar::BarAsk,
    bar_view::BarViewPlugin,
    bike::Bike,
    ground::Shape,
    hud::HudPlugin,
    look::LookPlugin,
    on_foot::{ChangeSeat, HEIGHT, OnFoot},
    parts::Damage,
    ports::TextStore,
    purse::Purse,
    quality::QualityPlugin,
    savings::SavingsPlugin,
    settings::{SettingsPlugin, Spoken},
    settings_page::{BarPagePlugin, NightPagePlugin, Page, SettingsPagePlugin},
    theft::{
        TheftPlugin,
        night::{Morning, NightPlugin},
    },
    town::Built,
    view::ViewPlugin,
    weather::Day,
};
use benskin_sim::{
    map::BuildingKind, night::Bill, parts::Broken, relief::Relief, story::Language,
    tariffs::Tariffs, wallet::Wallet,
};
use bevy::{
    a11y::AccessibilityPlugin,
    camera::CameraPlugin,
    gizmos::GizmoAsset,
    input::{
        ButtonState, InputPlugin,
        keyboard::{Key, KeyboardInput, NativeKey},
        mouse::MouseButtonInput,
    },
    mesh::MeshPlugin,
    prelude::*,
    text::TextPlugin,
    time::TimeUpdateStrategy,
    ui::UiPlugin,
    window::{CursorGrabMode, CursorOptions, PrimaryWindow},
};

#[derive(Resource, Default)]
struct Bills(Vec<Bill>);

fn keep(mut mornings: MessageReader<Morning>, mut bills: ResMut<Bills>) {
    bills.0.extend(mornings.read().map(|morning| morning.bill));
}

/// The bike rests in the street, with a broken wheel and a broken engine.
fn start(money: Wallet) -> App {
    start_with(money, |_| {})
}

/// The same, with more of the game.
fn start_with(money: Wallet, add_more: impl FnOnce(&mut App)) -> App {
    let savings = MemoryStore::default();
    let Wallet { cash, mobile } = money;
    let text = format!("cash {cash}\nmobile {mobile}\nslept 0 0 0\nbroken wheel\nbroken engine\n");
    assert!(savings.save(&text).is_ok());
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, TransformPlugin, InputPlugin))
        .add_plugins((AssetPlugin::default(), ImagePlugin::default(), CameraPlugin, MeshPlugin))
        .init_asset::<StandardMaterial>()
        .init_asset::<GizmoAsset>()
        .init_asset::<TextureAtlasLayout>()
        .add_plugins((AccessibilityPlugin, TextPlugin, UiPlugin))
        .add_plugins((SimulationPlugin, ViewPlugin, HudPlugin, SettingsPagePlugin))
        .add_plugins((
            LookPlugin::new(MemoryStore::default()),
            QualityPlugin::new(MemoryStore::default()),
            SettingsPlugin::new(MemoryStore::default()),
            SavingsPlugin::new(savings),
        ))
        .add_plugins((TheftPlugin, NightPlugin, NightPagePlugin))
        .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_micros(15_625)))
        .insert_resource(Shape(Relief::flat()))
        .init_resource::<Bills>()
        .add_systems(Last, keep);
    add_more(&mut app);
    app.world_mut().spawn((PrimaryWindow, Window::default()));
    app.finish();
    app.cleanup();
    (0..60).for_each(|_| app.update());
    app.insert_resource(Spoken(Language::En));
    app
}

/// Presses and releases a key, and gives the page some frames.
fn tap(app: &mut App, key_code: KeyCode) {
    let world = app.world_mut();
    let mut windows = world.query_filtered::<Entity, With<PrimaryWindow>>();
    let window = windows.single(world).unwrap_or(Entity::PLACEHOLDER);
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
    (0..5).for_each(|_| app.update());
}

fn broken(app: &mut App) -> Broken {
    let world = app.world_mut();
    let mut bikes = world.query_filtered::<&Damage, With<Bike>>();
    bikes.single(world).map_or(Broken::ALL, |damage| damage.0)
}

fn shows(app: &mut App, words: &str) -> bool {
    let world = app.world_mut();
    let mut texts = world.query::<(&Text, &InheritedVisibility)>();
    texts
        .iter(world)
        .any(|(text, seen)| seen.get() && text.0.replace('\u{a0}', " ").contains(words))
}

fn wallet(app: &App) -> Wallet {
    app.world().resource::<Purse>().wallet()
}

#[test]
fn a_key_repairs_the_bike_once_before_the_night_and_the_morning_shows_it() {
    let tariffs = Tariffs::shipped().unwrap();
    let price = tariffs.repairs.wheel + tariffs.repairs.engine;
    let mut app = start(Wallet { cash: price + 200, mobile: -7_650 });
    tap(&mut app, KeyCode::KeyB);
    assert!(shows(&mut app, "End the day here?"));
    assert!(shows(&mut app, "stays broken"));
    tap(&mut app, KeyCode::KeyR);
    tap(&mut app, KeyCode::KeyR);
    assert!(broken(&mut app).is_empty());
    assert_eq!(wallet(&app), Wallet { cash: 200, mobile: -7_650 });
    assert!(!shows(&mut app, "stays broken"));
    // Who rides on after the repair still finds it on the bill, and only once.
    tap(&mut app, KeyCode::Escape);
    assert!(!shows(&mut app, "End the day here?"));
    tap(&mut app, KeyCode::KeyB);
    tap(&mut app, KeyCode::Enter);
    assert!(shows(&mut app, "Day 2"));
    assert!(
        shows(&mut app, "Owner ") && shows(&mut app, "Repairs ") && shows(&mut app, "You owe ")
    );
    let bills = &app.world().resource::<Bills>().0;
    assert_eq!(
        bills.iter().map(|bill| (bill.repairs, bill.total())).collect::<Vec<_>>(),
        [(price, price + 200 - 7_650 - wallet(&app).total())]
    );
    // The next night does not list it again.
    for key in [KeyCode::Enter, KeyCode::KeyB, KeyCode::Enter] {
        tap(&mut app, key);
    }
    let bills = &app.world().resource::<Bills>().0;
    assert_eq!(bills.iter().map(|bill| bill.repairs).collect::<Vec<_>>(), [price, 0]);
}

/// Lets the hours pass at once, up to this one. 26 is 2:00.
fn wait_until(app: &mut App, hour: f32) {
    let mut day = app.world_mut().resource_mut::<Day>();
    *day = day.clone().at_hour(hour);
    (0..5).for_each(|_| app.update());
}

#[test]
fn a_repair_before_a_night_of_work_is_not_on_the_bill_of_the_next_day() {
    let mut app = start(Wallet { cash: 90_000, mobile: 0 });
    for key in [KeyCode::KeyB, KeyCode::KeyR, KeyCode::Escape] {
        tap(&mut app, key);
    }
    assert!(broken(&mut app).is_empty());
    wait_until(&mut app, 26.0);
    assert!(shows(&mut app, "Work all night"), "the page opens once by itself");
    tap(&mut app, KeyCode::Escape);
    wait_until(&mut app, 31.0);
    assert!(app.world().resource::<Bills>().0.is_empty(), "he did not sleep");
    for key in [KeyCode::KeyB, KeyCode::Enter] {
        tap(&mut app, key);
    }
    let bills = &app.world().resource::<Bills>().0;
    assert_eq!(bills.iter().map(|bill| bill.repairs).collect::<Vec<_>>(), [0]);
}

#[test]
fn a_driver_without_money_cannot_repair_on_credit() {
    let poor = Wallet { cash: 100, mobile: -7_650 };
    let mut app = start(poor);
    let before = broken(&mut app);
    assert!(!before.is_empty());
    tap(&mut app, KeyCode::KeyB);
    tap(&mut app, KeyCode::KeyR);
    assert_eq!((broken(&mut app), wallet(&app)), (before, poor));
}

/// Clicks on the street, as a player does who wants to look around.
fn click_on_the_street(app: &mut App) {
    let world = app.world_mut();
    let mut windows = world.query_filtered::<(Entity, &mut Window), With<PrimaryWindow>>();
    let Ok((window, mut size)) = windows.single_mut(world) else { unreachable!("no window") };
    size.focused = true;
    for state in [ButtonState::Pressed, ButtonState::Released] {
        app.world_mut().write_message(MouseButtonInput {
            button: MouseButton::Left,
            state,
            window,
        });
        app.update();
    }
}

/// Whether the player sees the pointer and can move it to a button.
fn has_a_pointer(app: &mut App) -> bool {
    let world = app.world_mut();
    let mut cursors = world.query_filtered::<&CursorOptions, With<PrimaryWindow>>();
    cursors
        .single(world)
        .is_ok_and(|cursor| cursor.visible && cursor.grab_mode == CursorGrabMode::None)
}

#[test]
fn the_pointer_shows_on_the_page_of_the_night_and_hides_when_the_ride_goes_on() {
    let mut app = start(Wallet { cash: 90_000, mobile: 0 });
    click_on_the_street(&mut app);
    assert!(!has_a_pointer(&mut app));
    tap(&mut app, KeyCode::KeyB);
    assert!(shows(&mut app, "End the day here?") && has_a_pointer(&mut app));
    tap(&mut app, KeyCode::Escape);
    assert!(!has_a_pointer(&mut app), "he rides on");
    wait_until(&mut app, 26.0);
    assert!(shows(&mut app, "Work all night") && has_a_pointer(&mut app));
    tap(&mut app, KeyCode::Enter);
    assert!(shows(&mut app, "Day 2") && has_a_pointer(&mut app));
    tap(&mut app, KeyCode::Enter);
    assert!(!has_a_pointer(&mut app), "the next day began");
}

#[test]
fn the_pointer_shows_in_a_bar() {
    let mut app = start_with(Wallet { cash: 5_000, mobile: 0 }, |app| {
        app.add_plugins((BarViewPlugin, BarPagePlugin));
    });
    click_on_the_street(&mut app);
    app.world_mut().write_message(ChangeSeat);
    // He gets off the bike first.
    (0..200).for_each(|_| app.update());
    let world = app.world_mut();
    let mut buildings = world.query::<(&Built, &Transform)>();
    let bar = buildings.iter(world).find(|(built, _)| built.0 == BuildingKind::Bar);
    let bar = *bar.unwrap().1;
    let mut walkers = world.query_filtered::<&mut Position, With<OnFoot>>();
    walkers.single_mut(world).unwrap().0 = bar.transform_point(Vec3::new(0.0, HEIGHT / 2.0, 6.0));
    (0..5).for_each(|_| app.update());
    assert!(!has_a_pointer(&mut app));
    app.world_mut().write_message(BarAsk::Enter);
    (0..5).for_each(|_| app.update());
    assert!(app.world().resource::<Page>().shows_bar() && has_a_pointer(&mut app));
}
