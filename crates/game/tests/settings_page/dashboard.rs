//! The dashboard: the small map, the money and the hints.

use super::*;

fn set(app: &mut App, change: impl FnOnce(&mut Dashboard)) {
    change(&mut app.world_mut().resource_mut::<Dashboard>());
    frames(app, 2);
}

#[test]
fn the_small_map_leaves_the_corners_to_the_thumbs_and_goes_where_a_computer_wants_it() {
    let mut app = new_app();
    let middle = SCREEN / 2.0;
    let touched = small_map(&mut app).0;
    assert!(touched.x < middle.x && touched.y < middle.y, "{touched}");
    // A key of the bike shows that the player has a keyboard.
    tap(&mut app, KeyCode::ArrowUp);
    frames(&mut app, 2);
    let at = small_map(&mut app).0;
    assert!(at.x < middle.x && at.y > middle.y, "{at}");
    set(&mut app, |dashboard| dashboard.map_place = MapPlace::BottomRight);
    let at = small_map(&mut app).0;
    assert!(at.x > middle.x && at.y > middle.y, "{at}");
    touch(&mut app, TouchPhase::Started, SCREEN * Vec2::new(0.8, 0.5));
    touch(&mut app, TouchPhase::Ended, SCREEN * Vec2::new(0.8, 0.5));
    frames(&mut app, 2);
    assert_eq!(small_map(&mut app).0, touched);
}

#[test]
fn the_player_resizes_and_hides_the_small_map_and_still_opens_the_large_one() {
    let mut app = new_app();
    let before = small_map(&mut app).1;
    set(&mut app, |dashboard| dashboard.map_size = Size::new(150));
    assert!((small_map(&mut app).1 / before - 1.5).abs() < 0.02);
    set(&mut app, |dashboard| dashboard.map = false);
    assert_eq!(small_map(&mut app).1, 0.0);
    tap(&mut app, KeyCode::KeyM);
    assert!(small_map(&mut app).1 > before);
}

#[test]
fn the_money_shows_always_or_never_and_grows() {
    let mut app = new_app();
    let zeros = |app: &mut App| words(app).iter().filter(|text| *text == "0").count();
    assert_eq!(zeros(&mut app), 0);
    set(&mut app, |dashboard| dashboard.money = MoneyShows::Always);
    assert_eq!(zeros(&mut app), 2, "cash and mobile money, and no change");
    set(&mut app, |dashboard| dashboard.money_size = Size::new(200));
    assert_eq!(zeros(&mut app), 2);
    set(&mut app, |dashboard| dashboard.money = MoneyShows::Never);
    app.world_mut().resource_mut::<Purse>().update(|wallet| wallet.cash += 12_000);
    frames(&mut app, 2);
    assert!(!words(&mut app).iter().any(|text| text.contains("12")));
}

#[test]
fn a_player_hides_the_hints() {
    let mut app = new_app();
    assert_eq!(words(&mut app).len(), 2);
    set(&mut app, |dashboard| dashboard.hints = false);
    assert!(words(&mut app).is_empty());
}

/// Whether the page has a row with these words.
fn has_row(app: &mut App, label: &str) -> bool {
    words(app).iter().any(|text| text == label)
}

#[test]
fn a_finger_opens_the_dashboard_and_sees_each_change_beside_the_page() {
    let mut app = new_app();
    press(&mut app, Press::Open);
    frames(&mut app, 2);
    assert_eq!(small_map(&mut app).1, 0.0, "the settings hide the map");
    press(&mut app, Press::Turn(Tab::Dashboard));
    frames(&mut app, 2);
    let (at, before) = small_map(&mut app);
    let page = app.world().resource::<Page>();
    assert!(page.is_open() && at.x > SCREEN.x / 2.0 && before > 0.0, "{at} {before}");
    // The first row of the dashboard is the map, after the seven rows of the game and the graphics.
    press(&mut app, Press::Change { row: 7, forward: true });
    frames(&mut app, 2);
    assert!(small_map(&mut app).1 > before);
    for _ in 0..3 {
        press(&mut app, Press::Change { row: 7, forward: false });
    }
    frames(&mut app, 2);
    assert_eq!(small_map(&mut app).1, 0.0);
    assert!(!app.world().resource::<Dashboard>().map);
}

#[test]
fn a_keyboard_goes_to_the_dashboard_and_places_the_map() {
    let mut app = new_app();
    tap(&mut app, KeyCode::ArrowUp);
    tap(&mut app, KeyCode::Escape);
    tap(&mut app, KeyCode::Tab);
    tap(&mut app, KeyCode::Tab);
    tap(&mut app, KeyCode::ArrowDown);
    tap(&mut app, KeyCode::ArrowRight);
    assert_eq!(app.world().resource::<Dashboard>().map_place, MapPlace::BottomRight);
    tap(&mut app, KeyCode::ArrowUp);
    tap(&mut app, KeyCode::ArrowUp);
    tap(&mut app, KeyCode::ArrowRight);
    assert!(!app.world().resource::<Dashboard>().faces, "the last row comes after the first");
}

#[test]
fn a_player_with_a_touchscreen_has_no_place_to_choose_for_the_map() {
    let mut app = new_app();
    press(&mut app, Press::Open);
    press(&mut app, Press::Turn(Tab::Dashboard));
    frames(&mut app, 2);
    let world = app.world_mut();
    let mut arrows = world.query::<(&Press, &ComputedNode)>();
    let row = |wanted| {
        let wanted = Press::Change { row: wanted, forward: true };
        arrows.iter(world).find(|(press, _)| **press == wanted).map(|(_, node)| node.size().y)
    };
    let mut row = row;
    assert_eq!(row(8), Some(0.0));
    assert!(row(9).is_some_and(|height| height >= 43.0));
    assert!(has_row(&mut app, "Tableau"));
}
