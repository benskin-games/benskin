//! The full screen, the mouse and the words of the hints.

use super::*;

fn window_mode(app: &mut App) -> Option<WindowMode> {
    let window = window(app);
    app.world().get::<Window>(window).map(|window| window.mode)
}

const FULLSCREEN_ROW: Press = Press::Change { row: 2, forward: true };

#[test]
fn the_player_goes_to_the_full_screen_and_back_from_the_page() {
    let mut app = new_computer();
    assert_eq!(window_mode(&mut app), Some(WindowMode::Windowed), "every start is in a window");
    press(&mut app, Press::Open);
    press(&mut app, Press::Turn(Tab::Graphics));
    frames(&mut app, 2);
    let (at, _) = button(&mut app, FULLSCREEN_ROW);
    touch(&mut app, TouchPhase::Started, at);
    assert_eq!(window_mode(&mut app), Some(WindowMode::Windowed), "a browser refuses it so early");
    touch(&mut app, TouchPhase::Ended, at);
    assert!(matches!(window_mode(&mut app), Some(WindowMode::BorderlessFullscreen(_))));
    press(&mut app, FULLSCREEN_ROW);
    assert_eq!(window_mode(&mut app), Some(WindowMode::Windowed));
}

#[test]
fn the_page_is_a_rail_or_the_whole_screen() {
    let mut app = new_computer();
    press(&mut app, Press::Open);
    press(&mut app, Press::Turn(Tab::Graphics));
    frames(&mut app, 2);
    let panel = |app: &mut App| {
        let world = app.world_mut();
        let mut panels = world.query::<(&Name, &ComputedNode)>();
        let page = panels.iter(world).find(|(name, _)| name.as_str() == "Settings page");
        page.map(|(_, node)| node.size()).unwrap()
    };
    assert_eq!(panel(&mut app), Vec2::new(486.0, SCREEN.y));
    press(&mut app, FULLSCREEN_ROW);
    frames(&mut app, 2);
    assert_eq!(panel(&mut app), SCREEN);
}

#[test]
fn the_settings_open_on_the_first_start_and_go_back_to_it() {
    let store = MemoryQualityStore::default();
    let mut app = start(&store);
    press(&mut app, Press::Open);
    frames(&mut app, 2);
    assert!(page_open(&app) && !words(&mut app).contains(&"Qualité de l’image".into()));
    assert!(app.world().resource::<Time<Virtual>>().is_paused(), "no ride has started");
    press(&mut app, Press::Close);
    frames(&mut app, 2);
    assert!(words(&mut app).contains(&"Qualité de l’image".into()));
    assert_eq!(store.load(), None);
    press(&mut app, Press::Close);
    frames(&mut app, 2);
    assert!(!asks_first(&app) && !app.world().resource::<Time<Virtual>>().is_paused());
}

#[test]
fn a_device_without_a_choice_has_no_row_for_the_full_screen() {
    let mut app = new_app();
    tap(&mut app, KeyCode::Escape);
    tap(&mut app, KeyCode::Tab);
    frames(&mut app, 2);
    let world = app.world_mut();
    let mut arrows = world.query::<(&Press, &ComputedNode)>();
    let arrow = arrows.iter(world).find(|(press, _)| **press == FULLSCREEN_ROW);
    assert_eq!(arrow.map(|(_, node)| node.size()), Some(Vec2::ZERO));
    // From the picture to the relief.
    tap(&mut app, KeyCode::ArrowDown);
    tap(&mut app, KeyCode::ArrowRight);
    assert_eq!(app.world().resource::<ModelDetail>().relief, Some(true));
}

#[test]
fn the_page_frees_the_mouse_and_a_click_on_it_does_not_take_it_again() {
    let mut app = new_app();
    let window = window(&mut app);
    let click = |app: &mut App, at: Vec2| {
        app.world_mut().get_mut::<Window>(window).unwrap().set_cursor_position(Some(at));
        for state in [ButtonState::Pressed, ButtonState::Released] {
            let button = MouseButton::Left;
            app.world_mut().write_message(MouseButtonInput { button, state, window });
            app.update();
        }
    };
    click(&mut app, SCREEN / 2.0);
    assert!(app.world().resource::<Captured>().0);
    tap(&mut app, KeyCode::Escape);
    frames(&mut app, 2);
    assert!(!app.world().resource::<Captured>().0);
    assert!(app.world().get::<CursorOptions>(window).unwrap().visible);
    let (at, _) = button(&mut app, Press::Change { row: 0, forward: true });
    click(&mut app, at);
    assert_eq!(mode(&app), CameraMode::CloseUp);
    let (at, _) = button(&mut app, Press::Close);
    click(&mut app, at);
    assert!(!page_open(&app) && !app.world().resource::<Captured>().0);
}

#[test]
fn the_hints_have_words_in_the_language_of_the_player_until_the_gesture_is_used() {
    let mut app = new_app();
    assert_eq!(words(&mut app), ["Glisser\u{a0}: tourner", "Maintenir\u{a0}: accélérer"]);
    app.insert_resource(Spoken(Language::En));
    touch(&mut app, TouchPhase::Started, SCREEN * 0.75);
    frames(&mut app, 2);
    assert_eq!(words(&mut app), ["Slide: brake", "Slide: steer"]);
}

#[test]
fn the_page_hides_the_words_of_the_hints() {
    let mut app = new_app();
    press(&mut app, Press::Open);
    frames(&mut app, 2);
    let words = words(&mut app);
    assert!(!words.iter().any(|text| text.contains("tourner")), "{words:?}");
}
