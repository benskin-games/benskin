//! The first start, and what shows during a ride.

use super::*;

#[test]
fn a_new_player_picks_a_tier_once_and_then_rides() {
    let store = MemoryQualityStore::default();
    let mut app = start(&store);
    assert!(asks_first(&app));
    assert!(app.world().resource::<Time<Virtual>>().is_paused());
    press(&mut app, Press::Pick(Quality::High));
    assert_eq!(app.world().resource::<QualityChoice>().tier, Quality::High);
    assert!(asks_first(&app), "the player may change their mind");
    press(&mut app, Press::Close);
    frames(&mut app, 2);
    assert!(!asks_first(&app) && !app.world().resource::<Time<Virtual>>().is_paused());
    assert!(!words(&mut app).iter().any(|text| text == "Jouer"), "the screen is still there");
    assert_eq!(store.load(), Some(Quality::High));
    assert!(!asks_first(&start(&store)));
}

#[test]
fn one_key_keeps_the_suggested_tier() {
    let store = MemoryQualityStore::default();
    let mut app = start(&store);
    tap(&mut app, KeyCode::Enter);
    assert!(!asks_first(&app));
    assert_eq!(store.load(), Some(Quality::Medium));
}

#[test]
fn the_first_start_speaks_english_too() {
    let mut app = start(&MemoryQualityStore::default());
    assert!(words(&mut app).contains(&"Qualité de l’image".into()));
    press(&mut app, Press::OtherLanguage);
    frames(&mut app, 2);
    assert!(words(&mut app).contains(&"Picture quality".into()));
}

#[test]
fn the_money_shows_when_it_changes_and_not_over_the_page() {
    let mut app = new_app();
    let shows = |app: &mut App, wanted: &str| words(app).iter().any(|text| text == wanted);
    let (cash, change) = ("12\u{a0}000", "+12\u{a0}000\u{a0}FCFA");
    assert!(!shows(&mut app, "0"), "a new player has no money to look at");
    app.world_mut().resource_mut::<Purse>().update(|wallet| wallet.cash += 12_000);
    frames(&mut app, 2);
    assert!(shows(&mut app, cash) && shows(&mut app, change));
    // The bike has not moved: the amount stays, and the change goes away after two seconds.
    frames(&mut app, 130);
    assert!(shows(&mut app, cash) && !shows(&mut app, change));
    press(&mut app, Press::Open);
    frames(&mut app, 2);
    assert!(!shows(&mut app, cash));
}

#[test]
fn the_map_shows_where_the_client_goes_only_while_one_sits_there() {
    let mut app = new_app();
    let signs = |app: &mut App| on_the_map(app).iter().filter(|(_, shows)| *shows).count();
    let before = signs(&mut app);
    let world = app.world_mut();
    let client = world.query_filtered::<Entity, With<Client>>().single(world).unwrap();
    app.world_mut().despawn(client);
    frames(&mut app, 2);
    assert_eq!(signs(&mut app), before - 1);
}
