//! Reads the page of the evening and the bill of the morning, and pays for a repair between them,
//! without a window.

use std::time::Duration;

use benskin::{
    SimulationPlugin,
    adapters::MemoryStore,
    bike::Bike,
    ground::Shape,
    hud::HudPlugin,
    look::LookPlugin,
    parts::Damage,
    ports::TextStore,
    purse::Purse,
    quality::QualityPlugin,
    savings::SavingsPlugin,
    settings::{SettingsPlugin, Spoken},
    settings_page::{NightPagePlugin, SettingsPagePlugin},
    theft::{
        TheftPlugin,
        night::{Morning, NightPlugin},
    },
    view::ViewPlugin,
    weather::Day,
};
use benskin_sim::{
    night::Bill, parts::Broken, relief::Relief, story::Language, tariffs::Tariffs, wallet::Wallet,
};
use bevy::{
    a11y::AccessibilityPlugin,
    camera::CameraPlugin,
    gizmos::GizmoAsset,
    input::{
        ButtonState, InputPlugin,
        keyboard::{Key, KeyboardInput, NativeKey},
    },
    mesh::MeshPlugin,
    prelude::*,
    text::TextPlugin,
    time::TimeUpdateStrategy,
    ui::UiPlugin,
    window::PrimaryWindow,
};

#[derive(Resource, Default)]
struct Bills(Vec<Bill>);

fn keep(mut mornings: MessageReader<Morning>, mut bills: ResMut<Bills>) {
    bills.0.extend(mornings.read().map(|morning| morning.bill));
}

/// The bike rests in the street, with a broken wheel and a broken engine.
fn start(money: Wallet) -> App {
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
