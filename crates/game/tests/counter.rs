//! Stops at the counter of the repair shop, repairs, buys and comes back the next time, without a
//! window.

use std::time::Duration;

use avian3d::prelude::*;
use benskin::{
    SimulationPlugin,
    adapters::MemoryStore,
    bike::Fitted,
    client::Client,
    counter::Goods,
    counter_page::CounterPagePlugin,
    ground::Shape,
    hud::HudPlugin,
    look::LookPlugin,
    on_foot::{ChangeSeat, HEIGHT, OnFoot},
    parts::{Damage, WORKSHOP},
    ports::TextStore,
    purse::Purse,
    quality::QualityPlugin,
    savings::SavingsPlugin,
    settings::{SettingsPlugin, Spoken},
    settings_page::{Page, Press, SettingsPagePlugin},
    theft::Lent,
    view::ViewPlugin,
    weather::Day,
};
use benskin_sim::{
    parts::{Broken, Part},
    relief::Relief,
    shop::{Item, Kit},
    story::Language,
    tariffs::Tariffs,
    theft::loan::Loan,
    wallet::{Pays, Wallet},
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
    ui::{ComputedNode, UiGlobalTransform, UiPlugin},
    window::{PrimaryWindow, WindowResolution},
};

const PHONE: Vec2 = Vec2::new(844.0, 390.0);
const UMBRELLA: Goods = Goods::Object(Item::Umbrella);
const PADLOCK: Goods = Goods::Object(Item::Padlock);

/// The whole game but its window, on flat ground, with the savings of this store.
fn start(savings: &MemoryStore, screen: Vec2) -> App {
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, TransformPlugin, InputPlugin))
        .add_plugins((AssetPlugin::default(), ImagePlugin::default(), CameraPlugin))
        .add_plugins(MeshPlugin)
        .init_asset::<StandardMaterial>()
        .init_asset::<GizmoAsset>()
        .init_asset::<TextureAtlasLayout>()
        .add_plugins((AccessibilityPlugin, TextPlugin, UiPlugin))
        .add_plugins((
            SimulationPlugin,
            ViewPlugin,
            HudPlugin,
            LookPlugin::new(MemoryStore::default()),
            QualityPlugin::new(MemoryStore::default()),
            SettingsPlugin::new(MemoryStore::default()),
            SettingsPagePlugin,
            CounterPagePlugin,
            SavingsPlugin::new(savings.clone()),
        ))
        .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(16)))
        .insert_resource(Shape(Relief::flat()));
    let resolution = WindowResolution::new(screen.x as u32, screen.y as u32);
    app.world_mut().spawn((PrimaryWindow, Window { resolution, ..default() }));
    app.finish();
    app.cleanup();
    frames(&mut app, 5);
    app
}

/// At the counter, with this money and these broken parts.
fn at_the_counter(wallet: Wallet, broken: Broken) -> App {
    at_the_counter_on(PHONE, wallet, broken)
}

fn at_the_counter_on(screen: Vec2, wallet: Wallet, broken: Broken) -> App {
    let mut app = start(&MemoryStore::default(), screen);
    app.world_mut().resource_mut::<Purse>().update(|purse| *purse = wallet);
    let world = app.world_mut();
    world.query::<&mut Damage>().iter_mut(world).for_each(|mut damage| damage.0 = broken);
    stop_there(&mut app);
    assert!(is_open(&app), "the counter never opened");
    app
}

fn stop_there(app: &mut App) {
    if !is_on_foot(app) {
        // The bike comes to rest first.
        frames(app, 60);
        app.world_mut().write_message(ChangeSeat);
        frames(app, 90);
    }
    let world = app.world_mut();
    let mut drivers = world.query_filtered::<(&mut Position, &mut LinearVelocity), With<OnFoot>>();
    for (mut place, mut velocity) in drivers.iter_mut(world) {
        place.0 = Vec3::new(WORKSHOP.x + 2.5, HEIGHT / 2.0, WORKSHOP.y);
        velocity.0 = Vec3::ZERO;
    }
    frames(app, 160);
}

fn is_on_foot(app: &mut App) -> bool {
    let world = app.world_mut();
    world.query_filtered::<(), With<OnFoot>>().iter(world).count() > 0
}

fn frames(app: &mut App, count: u32) {
    (0..count).for_each(|_| app.update());
}

fn is_open(app: &App) -> bool {
    app.world().resource::<Page>().shows_counter()
}

fn wallet(app: &App) -> Wallet {
    app.world().resource::<Purse>().wallet()
}

fn bike(app: &mut App) -> (Broken, Fitted) {
    let world = app.world_mut();
    let mut bikes = world.query::<(&Damage, &Fitted)>();
    let Ok((damage, fitted)) = bikes.single(world) else { unreachable!("no bike") };
    (damage.0, *fitted)
}

fn window(app: &mut App) -> Entity {
    let world = app.world_mut();
    let mut windows = world.query_filtered::<Entity, With<PrimaryWindow>>();
    windows.single(world).unwrap_or(Entity::PLACEHOLDER)
}

/// Presses and releases a key.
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
}

/// The middle and the size of what does `wanted`, where the player sees it.
fn button(app: &mut App, wanted: Press) -> Option<(Vec2, Vec2)> {
    let world = app.world_mut();
    let mut buttons =
        world.query::<(&Press, &UiGlobalTransform, &ComputedNode, &InheritedVisibility)>();
    buttons
        .iter(world)
        .find(|(press, _, node, visible)| {
            **press == wanted && visible.get() && node.size() != Vec2::ZERO
        })
        .map(|(_, place, node, _)| (place.translation, node.size()))
}

/// Touches a button and lifts the finger.
fn press(app: &mut App, wanted: Press) {
    let (position, _) = button(app, wanted).unwrap_or_default();
    assert!(position != Vec2::ZERO, "{wanted:?} does not show");
    let window = window(app);
    for phase in [TouchPhase::Started, TouchPhase::Ended] {
        app.world_mut().write_message(TouchInput { phase, position, window, force: None, id: 1 });
        app.update();
    }
}

fn words(app: &mut App) -> Vec<String> {
    let world = app.world_mut();
    let mut texts = world.query::<(&Text, &InheritedVisibility)>();
    texts.iter(world).filter(|(_, seen)| seen.get()).map(|(text, _)| text.0.clone()).collect()
}

fn tariffs() -> Tariffs {
    let Ok(tariffs) = Tariffs::shipped() else { unreachable!("the shipped tariffs are valid") };
    tariffs
}

#[test]
fn the_counter_waits_for_a_player_who_reads_the_settings() {
    let mut app = start(&MemoryStore::default(), PHONE);
    tap(&mut app, KeyCode::Escape);
    stop_there(&mut app);
    assert!(!is_open(&app), "the counter took the place of the settings");
    tap(&mut app, KeyCode::Escape);
    assert!(is_open(&app), "the counter never opened");
    tap(&mut app, KeyCode::Escape);
    assert!(!is_open(&app), "the counter opened twice for one stop");
}

#[test]
fn a_finger_repairs_the_bike_in_cash_and_the_client_stays() {
    let broken = Broken::default().with(Part::Seat).with(Part::Mirror);
    let mut app = at_the_counter(Wallet { cash: 1_000, mobile: 1_000 }, broken);
    assert_eq!(bike(&mut app).0, broken, "nobody paid yet");
    press(&mut app, Press::Pay(Pays::Cash));
    assert!(bike(&mut app).0.is_empty());
    let price = broken.price(&tariffs().repairs);
    assert_eq!(wallet(&app), Wallet { cash: 1_000 - price, mobile: 1_000 });
    press(&mut app, Press::Close);
    frames(&mut app, 200);
    assert!(!is_open(&app), "one stop opened the counter twice");
    let world = app.world_mut();
    assert_eq!(world.query::<&Client>().iter(world).count(), 1);
}

#[test]
fn cash_repairs_the_bike_of_a_driver_who_owes_money_on_the_phone() {
    let broken = Broken::default().with(Part::Wheel).with(Part::Engine);
    let price = broken.price(&tariffs().repairs);
    let mut app = at_the_counter(Wallet { cash: price + 250, mobile: -7_650 }, broken);
    press(&mut app, Press::Pay(Pays::Phone));
    assert_eq!(bike(&mut app).0, broken, "a debt paid for the repair");
    press(&mut app, Press::Pay(Pays::Cash));
    assert!(bike(&mut app).0.is_empty());
    assert_eq!(wallet(&app), Wallet { cash: 250, mobile: -7_650 });
}

#[test]
fn a_finger_buys_an_umbrella_by_phone_and_only_once() {
    let price = Item::Umbrella.price(&tariffs().shop);
    let mut app =
        at_the_counter(Wallet { cash: 100, mobile: 3 * price }, Broken::default().with(Part::Seat));
    press(&mut app, Press::Choose(UMBRELLA));
    press(&mut app, Press::Pay(Pays::Cash));
    assert!(!bike(&mut app).1.0.has(Item::Umbrella), "100 FCFA is not enough");
    press(&mut app, Press::Pay(Pays::Phone));
    press(&mut app, Press::Pay(Pays::Phone));
    assert!(bike(&mut app).1.0.has(Item::Umbrella));
    assert_eq!(wallet(&app), Wallet { cash: 100, mobile: 2 * price });
}

#[test]
fn the_keyboard_chooses_pays_and_leaves() {
    let price = Item::Finish.price(&tariffs().shop);
    let mut app = at_the_counter(Wallet { cash: price, mobile: price }, Broken::default());
    tap(&mut app, KeyCode::ArrowRight);
    tap(&mut app, KeyCode::ArrowRight);
    tap(&mut app, KeyCode::ArrowDown);
    tap(&mut app, KeyCode::Enter);
    assert!(bike(&mut app).1.0.has(Item::Finish));
    assert_eq!(wallet(&app), Wallet { cash: price, mobile: 0 });
    tap(&mut app, KeyCode::Escape);
    assert!(!is_open(&app));
}

/// The player rides the old bike of the owner, and an umbrella waits on their own.
fn ride_the_old_bike(app: &mut App) {
    let world = app.world_mut();
    let waits = Kit::default().with(Item::Umbrella);
    world.query::<&mut Lent>().iter_mut(world).for_each(|mut lent| {
        lent.0 = Loan::OldBike { waits };
    });
    frames(app, 2);
}

#[test]
fn a_finger_buys_a_padlock() {
    let price = Item::Padlock.price(&tariffs().shop);
    let mut app = at_the_counter(Wallet { cash: price, mobile: 0 }, Broken::default());
    press(&mut app, Press::Choose(PADLOCK));
    press(&mut app, Press::Pay(Pays::Cash));
    assert!(bike(&mut app).1.0.has(Item::Padlock));
    assert_eq!(wallet(&app), Wallet::default());
}

#[test]
fn the_own_bike_is_for_sale_only_while_the_player_rides_the_old_one() {
    let price = tariffs().theft.buy_back;
    let rich = Wallet { cash: price, mobile: 0 };
    let mut app = at_the_counter(rich, Broken::default());
    assert_eq!(button(&mut app, Press::Choose(Goods::OwnBike)), None);
    ride_the_old_bike(&mut app);
    press(&mut app, Press::Choose(Goods::OwnBike));
    press(&mut app, Press::Pay(Pays::Cash));
    assert!(bike(&mut app).1.0.has(Item::Umbrella));
    assert_eq!(wallet(&app), Wallet::default());
    frames(&mut app, 2);
    assert_eq!(button(&mut app, Press::Choose(Goods::OwnBike)), None);
}

#[test]
fn the_old_bike_is_still_there_at_the_next_start() {
    let store = MemoryStore::default();
    ride_the_old_bike(&mut start(&store, PHONE));
    let mut next = start(&store, PHONE);
    let world = next.world_mut();
    let lent = world.query::<&Lent>().iter(world).next().copied();
    assert_eq!(lent, Some(Lent(Loan::OldBike { waits: Kit::default().with(Item::Umbrella) })));
}

#[test]
fn the_player_can_leave_without_paying_and_the_ride_stops_meanwhile() {
    let rich = Wallet { cash: 90_000, mobile: 90_000 };
    let mut app = at_the_counter(rich, Broken::ALL);
    let ride = |app: &App| app.world().resource::<Time<Virtual>>().elapsed();
    let before = ride(&app);
    frames(&mut app, 30);
    assert_eq!(ride(&app), before);
    press(&mut app, Press::Close);
    frames(&mut app, 2);
    assert!(ride(&app) > before);
    assert_eq!((wallet(&app), bike(&mut app).0), (rich, Broken::ALL));
}

#[test]
fn a_poor_driver_reads_what_a_part_of_the_repair_costs() {
    let price = Part::Mirror.price(&tariffs().repairs);
    let broken = Broken::default().with(Part::Wheel).with(Part::Mirror);
    let mut app = at_the_counter(Wallet { cash: price, mobile: 0 }, broken);
    app.insert_resource(Spoken(Language::En));
    frames(&mut app, 2);
    let shown = words(&mut app);
    let expected = format!("Repairs for {price}\u{a0}FCFA");
    assert!(shown.contains(&expected), "{shown:?}");
    assert!(shown.contains(&"Repair: wheel, mirror".to_owned()), "{shown:?}");
    press(&mut app, Press::Pay(Pays::Cash));
    assert_eq!(bike(&mut app).0, Broken::default().with(Part::Wheel));
    assert_eq!(wallet(&app), Wallet::default());
}

#[test]
fn every_button_fits_every_screen_and_a_thumb() {
    for screen in
        [Vec2::new(568.0, 320.0), PHONE, Vec2::new(360.0, 740.0), Vec2::new(1920.0, 1080.0)]
    {
        let mut app = at_the_counter_on(screen, Wallet::default(), Broken::ALL);
        ride_the_old_bike(&mut app);
        let all = [
            Press::Choose(Goods::Repair),
            Press::Choose(Goods::OwnBike),
            Press::Choose(UMBRELLA),
            Press::Choose(PADLOCK),
            Press::Choose(Goods::Object(Item::Finish)),
            Press::Choose(Goods::Object(Item::Cargo)),
            Press::Pay(Pays::Cash),
            Press::Pay(Pays::Phone),
            Press::Close,
        ];
        for wanted in all {
            let (middle, size) = button(&mut app, wanted).unwrap();
            assert!(size.min_element() >= 43.0, "{wanted:?} is {size} on {screen}");
            let (low, high) = (middle - size / 2.0, middle + size / 2.0);
            let fits = low.min_element() >= -0.5 && (high - screen).max_element() <= 0.5;
            assert!(fits, "{wanted:?} goes from {low} to {high} on {screen}");
        }
    }
}

#[test]
fn the_money_the_umbrella_and_the_hour_come_back_at_the_next_start() {
    let store = MemoryStore::default();
    let mut app = start(&store, PHONE);
    assert_eq!(store.load(), None, "a start without a change saves nothing");
    let price = Item::Umbrella.price(&tariffs().shop);
    let evening = app.world().resource::<Day>().clone().at_hour(20.0);
    let second = evening.second();
    app.insert_resource(evening);
    let money = Wallet { cash: price, mobile: 700 };
    app.world_mut().resource_mut::<Purse>().update(|wallet| *wallet = money);
    let world = app.world_mut();
    let broken = Broken::default().with(Part::Mirror);
    world.query::<&mut Damage>().iter_mut(world).for_each(|mut damage| damage.0 = broken);
    stop_there(&mut app);
    press(&mut app, Press::Choose(UMBRELLA));
    press(&mut app, Press::Pay(Pays::Cash));

    let mut next = start(&store, PHONE);
    assert_eq!(wallet(&next), Wallet { cash: 0, mobile: 700 });
    let (still_broken, fitted) = bike(&mut next);
    assert_eq!(still_broken, broken);
    assert!(fitted.0.has(Item::Umbrella));
    assert!(next.world().resource::<Day>().second() >= second, "a new start skipped the evening");
}
