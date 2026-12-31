//! The buttons of the headlamp and of getting off the bike.

use super::*;

fn lamp_is_on(app: &mut App) -> bool {
    let world = app.world_mut();
    let mut switches = world.query_filtered::<&HeadlampSwitch, With<Bike>>();
    switches.single(world).is_ok_and(|switch| switch.0)
}

#[test]
fn a_finger_switches_the_headlamp_while_the_other_one_rides() {
    let mut app = new_app();
    finger(&mut app, 2, TouchPhase::Started, SCREEN * 0.75);
    let (at, visible) = button(&mut app, Press::Lamp);
    assert!(visible);
    for expected in [true, false] {
        // A finger on the button that slides down does not brake.
        touch(&mut app, TouchPhase::Started, at);
        touch(&mut app, TouchPhase::Moved, at + Vec2::Y * 100.0);
        frames(&mut app, 5);
        assert_eq!(app.world().resource::<Controls>().throttle, 1.0);
        assert_eq!(lamp_is_on(&mut app), expected);
        touch(&mut app, TouchPhase::Ended, at);
    }
    assert!(!page_open(&app));
}

#[test]
fn a_key_switches_the_headlamp_during_the_ride_only() {
    let mut app = new_app();
    tap(&mut app, KeyCode::KeyL);
    frames(&mut app, 2);
    assert!(lamp_is_on(&mut app));
    tap(&mut app, KeyCode::KeyP);
    tap(&mut app, KeyCode::KeyL);
    frames(&mut app, 2);
    assert!(lamp_is_on(&mut app), "the page takes the keys");
}

/// What the line under the money says, while the player sees it.
fn line_of_the_people(app: &mut App) -> Option<String> {
    let world = app.world_mut();
    let mut rows = world.query::<(Entity, &Name, &InheritedVisibility)>();
    let row = rows.iter(world).find(|it| it.1.as_str() == "What people want" && it.2.get())?.0;
    let mut texts = world.query::<(Entity, &Text)>();
    let texts: Vec<_> = texts.iter(world).map(|(it, text)| (it, text.0.clone())).collect();
    let mut parents = world.query::<&ChildOf>();
    let parents = parents.query(world);
    texts.into_iter().find(|it| parents.root_ancestor(it.0) == row).map(|it| it.1)
}

/// The key also mends the bike, and must do only one of the two.
#[test]
fn the_key_pays_people_after_a_hit_before_it_does_anything_else() {
    let mut app = new_app();
    app.insert_resource(Purse::with(Wallet { cash: 5_000, mobile: 0 }));
    // By now, everything that is hidden sleeps.
    frames(&mut app, 70);
    assert!(!button(&mut app, Press::PayWitnesses).1);
    let world = app.world_mut();
    let bike = *world.query_filtered::<&Transform, With<Bike>>().single(world).unwrap();
    world.resource_mut::<Witnesses>().0.see_a_hit(bike.translation.xz().into());
    frames(&mut app, 10);
    assert!(button(&mut app, Press::PayWitnesses).1);
    assert_eq!(line_of_the_people(&mut app), Some("La foule demande 500\u{a0}FCFA".into()));
    tap(&mut app, KeyCode::KeyR);
    frames(&mut app, 5);
    let price = app.world().resource::<Prices>().0.hits.crowd;
    assert_eq!(app.world().resource::<Purse>().wallet().cash, 5_000 - price);
    assert!(!button(&mut app, Press::PayWitnesses).1);
    assert_eq!(line_of_the_people(&mut app), None);
}

#[test]
fn the_ride_goes_on_behind_the_page_without_hands() {
    let mut app = new_app();
    let ride = |app: &App| app.world().resource::<Time<Virtual>>().elapsed();
    touch(&mut app, TouchPhase::Started, SCREEN * 0.75);
    frames(&mut app, 60);
    let before = ride(&app);
    tap(&mut app, KeyCode::Escape);
    frames(&mut app, 30);
    assert!(page_open(&app) && ride(&app) > before);
    assert_eq!(app.world().resource::<Controls>(), &Controls::default());
}

#[test]
fn the_button_shows_during_the_ride_and_over_the_map() {
    let mut app = new_app();
    touch(&mut app, TouchPhase::Started, SCREEN * 0.75);
    frames(&mut app, 90);
    assert!(button(&mut app, Press::Open).1);
    tap(&mut app, KeyCode::KeyM);
    press(&mut app, Press::Open);
    assert!(page_open(&app) && !app.world().resource::<Time<Virtual>>().is_paused());
}

/// Where the driver is off the bike.
fn walker(app: &mut App) -> Option<Vec3> {
    let world = app.world_mut();
    let mut walkers = world.query_filtered::<&Transform, With<OnFoot>>();
    walkers.single(world).ok().map(|place| place.translation)
}

#[test]
fn one_button_gets_off_and_on_and_its_finger_never_walks() {
    let mut app = new_app();
    let (at, visible) = button(&mut app, Press::ChangeSeat);
    assert!(visible && SCREEN.x - at.x > 72.0, "{at}");
    touch(&mut app, TouchPhase::Started, at);
    frames(&mut app, 10);
    assert!(walker(&mut app).is_some());
    assert_eq!(*app.world().resource::<Steps>(), Steps::default());
    touch(&mut app, TouchPhase::Ended, at);
    assert!(!button(&mut app, Press::ChangeSeat).1, "he is still busy with the last press");
    frames(&mut app, 120);
    assert_eq!(button(&mut app, Press::ChangeSeat), (at, true), "the button never moves");
    press(&mut app, Press::ChangeSeat);
    frames(&mut app, 150);
    assert_eq!(walker(&mut app), None);
}

#[test]
fn the_button_leaves_while_the_bike_rides_or_is_far() {
    let mut app = new_app();
    touch(&mut app, TouchPhase::Started, SCREEN * 0.75);
    frames(&mut app, 60);
    assert!(!button(&mut app, Press::ChangeSeat).1);

    let mut app = new_app();
    tap(&mut app, KeyCode::KeyE);
    let thumb = Vec2::new(200.0, 300.0);
    touch(&mut app, TouchPhase::Started, thumb);
    touch(&mut app, TouchPhase::Moved, thumb - Vec2::Y * 80.0);
    frames(&mut app, 220);
    assert!(!button(&mut app, Press::ChangeSeat).1);
}

#[test]
fn the_left_thumb_walks_and_the_camera_follows_him() {
    let mut app = new_app();
    app.insert_resource(CameraMode::Driver);
    tap(&mut app, KeyCode::KeyE);
    frames(&mut app, 60);
    let from = walker(&mut app).unwrap();
    let thumb = Vec2::new(200.0, 300.0);
    touch(&mut app, TouchPhase::Started, thumb);
    touch(&mut app, TouchPhase::Moved, thumb - Vec2::Y * 80.0);
    frames(&mut app, 180);
    let to = walker(&mut app).unwrap();
    assert!(to.z < from.z - 10.0, "he went from {from} to {to}");
    // Nobody sees through his eyes on foot: the camera goes behind him.
    let camera = camera(&mut app);
    let away = camera.translation - to;
    assert!((3.0..7.0).contains(&away.length()) && away.z > 2.0, "{away}");
}
