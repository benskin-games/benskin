//! The large map.

use benskin::{ground::Town, travel::Journey};
use benskin_sim::{
    known::Known,
    map::{Life, Map, Street},
    region::{Region, Texts},
};

use super::*;

fn map_open(app: &App) -> bool {
    app.world().resource::<Page>().shows_map()
}

#[test]
fn a_finger_makes_the_map_large_and_stops_the_ride() {
    let mut app = new_app();
    let ride = |app: &App| app.world().resource::<Time<Virtual>>().elapsed();
    press(&mut app, Press::OpenMap);
    assert!(map_open(&app) && !page_open(&app));
    let before = ride(&app);
    frames(&mut app, 30);
    assert_eq!((ride(&app), app.world().resource::<Controls>()), (before, &Controls::default()));
    press(&mut app, Press::Close);
    frames(&mut app, 2);
    assert!(!map_open(&app) && ride(&app) > before);
}

#[test]
fn a_key_opens_and_closes_the_map() {
    let mut app = new_app();
    for close in [KeyCode::KeyM, KeyCode::Escape] {
        tap(&mut app, KeyCode::KeyM);
        assert!(map_open(&app));
        tap(&mut app, close);
        assert!(!map_open(&app) && !page_open(&app), "{close:?}");
    }
}

#[test]
fn the_settings_page_hides_the_map() {
    let mut app = new_app();
    assert!(button(&mut app, Press::OpenMap).1);
    press(&mut app, Press::Open);
    frames(&mut app, 2);
    assert!(!button(&mut app, Press::OpenMap).1);
}

#[test]
fn a_shortcut_stays_on_the_map_at_the_next_start() {
    let store = MemoryStore::default();
    let map = benskin_sim::map::Map::first(1);
    // The middle of a small street, far from its two crossings.
    let lane = map.streets.iter().find(|it| it.life == Life::OldHomes && it.length() > 45.0);
    let (x, z) = lane.map(|it| it.point(it.length() / 2.0, 0.0)).unwrap();
    let shortcuts = |app: &App| {
        let known = &app.world().resource::<Found>().0;
        map.streets.iter().filter(|street| known.road(street) == Some(Road::Shortcut)).count()
    };
    let mut app = app_with_map(store.clone());
    assert_eq!(shortcuts(&app), 0);
    let world = app.world_mut();
    let bike = world.query_filtered::<Entity, With<Bike>>().single(world).unwrap();
    // The smoothing may take it back to where the physics left it.
    let mut bike = world.entity_mut(bike);
    bike.remove_with_requires::<TransformInterpolation>();
    bike.get_mut::<Transform>().unwrap().translation = Vec3::new(x, 1.0, z);
    frames(&mut app, 2);
    // One lane, with each of its parts between two bends.
    let found = shortcuts(&app);
    assert!(found > 0);
    assert_eq!(shortcuts(&app_with_map(store)), found);
}

/// Reading the clues in the street must stay useful.
#[test]
fn the_map_never_shows_the_police() {
    let mut app = new_app();
    let before = on_the_map(&mut app);
    assert!(before.iter().filter(|(_, shows)| *shows).count() > 4, "{before:?}");
    let check = Check::new(Officer::Honest, 1.0);
    app.world_mut().spawn((check, Transform::from_xyz(7.0, 0.0, -60.0)));
    frames(&mut app, 5);
    assert_eq!(on_the_map(&mut app), before);
}

/// Opens the map over the whole screen. The street under the bike goes up and down in its middle.
fn open_map(app: &mut App) {
    press(app, Press::OpenMap);
    frames(app, 2);
}

fn picked(app: &App) -> Option<Vec2> {
    app.world().resource::<Found>().0.picked().map(Vec2::from)
}

fn tap_at(app: &mut App, at: Vec2) {
    touch(app, TouchPhase::Started, at);
    touch(app, TouchPhase::Ended, at);
}

#[test]
fn the_map_covers_the_whole_screen_and_its_words_fit() {
    let mut app = new_app();
    open_map(&mut app);
    let (at, width) = small_map(&mut app);
    assert_eq!((at, width), (SCREEN / 2.0, SCREEN.x));
    let words = words(&mut app);
    for wanted in ["En pause", "Déjà visité"] {
        assert!(words.iter().any(|text| text == wanted), "{wanted} in {words:?}");
    }
}

#[test]
fn a_tap_on_the_large_map_picks_a_point_and_a_second_one_takes_it_away() {
    let mut app = new_app();
    open_map(&mut app);
    assert_eq!(picked(&app), None, "the finger that opened the map picks nothing");
    let ahead = SCREEN * Vec2::new(0.5, 0.35);
    tap_at(&mut app, ahead);
    let at = picked(&app).unwrap();
    assert!(at.x == 0.0 && at.y < -30.0, "{at} is not ahead on the street");
    tap_at(&mut app, ahead);
    assert_eq!(picked(&app), None);
}

#[test]
fn a_finger_that_moves_the_map_picks_nothing() {
    let mut app = new_app();
    open_map(&mut app);
    let from = SCREEN / 2.0;
    touch(&mut app, TouchPhase::Started, from);
    touch(&mut app, TouchPhase::Moved, from + Vec2::Y * 60.0);
    touch(&mut app, TouchPhase::Ended, from + Vec2::Y * 60.0);
    assert_eq!(picked(&app), None);
    // What was above the middle is there now.
    tap_at(&mut app, from);
    assert!(picked(&app).is_some_and(|at| at.y < -30.0), "{:?}", picked(&app));
}

#[test]
fn no_button_on_the_large_map_covers_another_one() {
    let mut app = new_app();
    open_map(&mut app);
    let world = app.world_mut();
    let mut parts = world.query::<(
        &UiGlobalTransform,
        &ComputedNode,
        &InheritedVisibility,
        Option<&Press>,
        Option<&Tool>,
    )>();
    let buttons: Vec<Rect> = parts
        .iter(world)
        .filter(|(.., seen, press, tool)| {
            seen.get() && (tool.is_some() || press.is_some_and(|press| *press != Press::OpenMap))
        })
        .map(|(place, node, ..)| Rect::from_center_size(place.translation, node.size()))
        .collect();
    assert_eq!(buttons.len(), 5, "back, settings, two to zoom and one to the driver");
    for (number, one) in buttons.iter().enumerate() {
        for other in &buttons[number + 1..] {
            assert!(one.intersect(*other).is_empty(), "{one:?} and {other:?}");
        }
    }
}

#[test]
fn the_buttons_on_the_large_map_pick_nothing() {
    let mut app = new_app();
    open_map(&mut app);
    for wanted in [Tool::Closer, Tool::Farther, Tool::ToMe] {
        let world = app.world_mut();
        let mut tools = world.query::<(&Tool, &UiGlobalTransform)>();
        let place = tools.iter(world).find(|(tool, _)| **tool == wanted).unwrap().1.translation;
        tap_at(&mut app, place);
        assert_eq!(picked(&app), None, "{wanted:?}");
    }
}

#[test]
fn a_player_without_a_pointer_moves_the_map_and_picks_its_middle() {
    let mut app = new_app();
    open_map(&mut app);
    tap(&mut app, KeyCode::Space);
    assert_eq!(picked(&app), None, "the driver is there already");
    let window = window(&mut app);
    let key = |state| KeyboardInput {
        key_code: KeyCode::ArrowUp,
        logical_key: Key::Unidentified(NativeKey::Unidentified),
        state,
        text: None,
        repeat: false,
        window,
    };
    app.world_mut().write_message(key(ButtonState::Pressed));
    frames(&mut app, 12);
    app.world_mut().write_message(key(ButtonState::Released));
    tap(&mut app, KeyCode::Space);
    assert!(map_open(&app));
    let at = picked(&app).unwrap();
    assert!(at.x == 0.0 && at.y < -30.0, "{at}");
}

#[test]
fn a_stop_marks_the_place_and_the_ridden_road_stays_at_the_next_start() {
    let store = MemoryStore::default();
    let mut app = app_with_map(store.clone());
    let kiosk = Vec2::from(benskin_sim::map::KIOSK);
    let world = app.world_mut();
    let rider = world.query_filtered::<Entity, With<Bike>>().single(world).unwrap();
    // The smoothing may take it back to where the physics left it.
    world.entity_mut(rider).remove_with_requires::<TransformInterpolation>();
    let mut bike = world.query_filtered::<(&mut Transform, &mut LinearVelocity), With<Bike>>();
    let (mut place, mut speed) = bike.single_mut(world).unwrap();
    place.translation = Vec3::new(kiosk.x - 6.0, 1.0, kiosk.y);
    speed.z = -6.0;
    app.update();
    let world = app.world_mut();
    bike.single_mut(world).unwrap().1.0 = Vec3::ZERO;
    frames(&mut app, 3);
    let next = app_with_map(store);
    let known = &next.world().resource::<Found>().0;
    assert_eq!(known.visited().map(Vec2::from).collect::<Vec<_>>(), [kiosk]);
    assert!(known.ridden().len() > 0);
}

/// Only a road that the player knows shows more of the country, and what lies behind it stays a secret.
#[test]
fn the_large_map_shows_the_other_maps_that_the_driver_has_been_to() {
    let store = MemoryStore::default();
    let road = Map::of(Region::FirstRoad, 21);
    let (x, z) = road.gate_to(Region::ForestVillage).unwrap().at;
    store.save(&format!("ridden 0 0\nmap first-road\nridden {x:.0} {z:.0}\n")).unwrap();
    let mut app = app_with_map(store);
    // `words` leaves out the button with the same text.
    let marks = |app: &mut App| {
        let mut texts = app.world_mut().query::<&Text>();
        texts.iter(app.world()).filter(|text| text.0 == "?").count()
    };
    let before = marks(&mut app);
    open_map(&mut app);
    let started = std::time::Instant::now();
    while marks(&mut app) == before {
        assert!(started.elapsed() < Duration::from_secs(60), "nobody draws the other map");
        frames(&mut app, 1);
    }
    let mut texts = app.world_mut().query::<&Text>();
    let names =
        |name: &str| texts.iter(app.world()).filter(|text| text.0.starts_with(name)).count();
    assert_eq!(["Big Wata", "Vieux Kwat"].map(names), [1, 0]);
}

/// The share of the first town that its name on the map says.
fn share(app: &mut App) -> Option<f32> {
    let mut texts = app.world_mut().query::<&Text>();
    let name = texts.iter(app.world()).find_map(|text| text.0.strip_prefix("Big Wata · "))?;
    name.trim_end_matches(['%', '\u{a0}']).parse().ok()
}

#[test]
fn the_large_map_shows_what_the_driver_saw_since_it_was_last_open() {
    let mut app = new_app();
    open_map(&mut app);
    let before = share(&mut app).unwrap();
    press(&mut app, Press::Close);
    frames(&mut app, 2);
    let town = app.world().resource::<Town>().0.clone();
    for street in &town.streets {
        let (x, z) = street.point(street.length() / 2.0, 0.0);
        app.world_mut().resource_mut::<Found>().0.ride(&town, x, z);
    }
    open_map(&mut app);
    let after = share(&mut app).unwrap();
    assert!(after > before + 20.0, "{before} and then {after}");
}

#[test]
fn a_road_that_he_found_just_before_a_gate_stays_on_the_map() {
    let store = MemoryStore::default();
    let mut app = app_with_map(store.clone());
    frames(&mut app, 2);
    let town = app.world().resource::<Town>().0.clone();
    // The game writes a new shortcut at once, but not a main road.
    let is_main = |street: &&Street| Known::default().road(street) == Some(Road::Main);
    let main: Vec<_> = town.streets.iter().filter(is_main).collect();
    let middle = |street: &Street| street.point(street.length() / 2.0, 0.0);
    let ride = |app: &mut App, (x, z): (f32, f32)| {
        assert!(app.world_mut().resource_mut::<Found>().0.ride(&town, x, z));
    };
    // The game has just written the map, and waits before it writes it again.
    ride(&mut app, middle(main[main.len() / 2]));
    frames(&mut app, 2);
    let (x, z) = middle(main[main.len() - 1]);
    ride(&mut app, (x, z));
    // The game takes him over the gate after a step of the physics, and changes the map in the next frame.
    let over = |mut journey: ResMut<Journey>, town: Res<Town>| {
        if town.0.region == Region::LargeTown {
            *journey = Journey::RidesOver(Region::FirstRoad);
        }
    };
    app.add_systems(FixedPostUpdate, over);
    frames(&mut app, 4);
    assert_eq!(app.world().resource::<Town>().0.region, Region::FirstRoad);
    let texts = Texts::from_text(&store.load().unwrap_or_default());
    let known = Known::from_text(texts.of(Region::LargeTown));
    let near = |at: (f32, f32)| (at.0 - x).hypot(at.1 - z) < 20.0;
    assert!(known.ridden().any(near), "the last road of the town is lost");
}
