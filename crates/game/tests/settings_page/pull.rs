//! The words that say why the bike pulls to the right.

use benskin::{parts::Damage, purse::Purse, savings::SavingsPlugin};
use benskin_sim::parts::{Broken, Part};

use super::*;

const SECOND: u32 = 63;

fn break_only(app: &mut App, broken: Broken) {
    let world = app.world_mut();
    world.query::<&mut Damage>().iter_mut(world).for_each(|mut damage| damage.0 = broken);
    frames(app, 3);
}

fn tells(app: &mut App) -> bool {
    words(app).iter().any(|words| words.contains("tire à droite") && words.contains("garage"))
}

#[test]
fn the_player_reads_why_the_bike_pulls_when_the_wheel_bends_and_only_then() {
    let mut app = new_app();
    assert!(!tells(&mut app), "the bike is whole");
    break_only(&mut app, Broken::default().with(Part::Seat));
    assert!(!tells(&mut app), "only the seat is torn");
    break_only(&mut app, Broken::default().with(Part::Wheel));
    assert!(tells(&mut app));
    frames(&mut app, 9 * SECOND);
    assert!(!tells(&mut app), "the words leave the street free");
}

#[test]
fn the_words_leave_with_the_repair() {
    let mut app = new_app();
    break_only(&mut app, Broken::default().with(Part::Wheel));
    break_only(&mut app, Broken::default());
    assert!(!tells(&mut app));
}

#[test]
fn the_words_wait_until_the_player_rides() {
    let mut app = new_app();
    tap(&mut app, KeyCode::Escape);
    break_only(&mut app, Broken::default().with(Part::Wheel));
    frames(&mut app, 9 * SECOND);
    assert!(page_open(&app) && !tells(&mut app));
    tap(&mut app, KeyCode::Escape);
    frames(&mut app, 3);
    assert!(!page_open(&app) && tells(&mut app));
}

#[test]
fn a_wheel_that_was_bent_at_the_last_start_is_explained_at_this_one() {
    let store = MemoryStore::default();
    store.save("cash 500\nbroken wheel\n").unwrap();
    let mut app = App::new();
    app.add_plugins(SavingsPlugin::new(store));
    let mut app = fill(app, MemoryStore::default(), MemoryStore::default(), false);
    assert_eq!(app.world().resource::<Purse>().wallet().cash, 500);
    assert!(tells(&mut app));
}
