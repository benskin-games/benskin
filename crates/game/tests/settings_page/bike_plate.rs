//! The state of the bike on the screen.

use super::*;

/// The parts that light up now. None does when the plate itself is hidden.
fn lit(app: &mut App) -> Vec<Part> {
    let world = app.world_mut();
    let mut lights = world.query::<(&Lights, &InheritedVisibility)>();
    let mut lit: Vec<_> =
        lights.iter(world).filter(|(_, seen)| seen.get()).map(|(light, _)| light.0).collect();
    lit.sort_by_key(|part| *part as usize);
    lit
}

fn plate(app: &mut App) -> (Vec2, Vec2, bool) {
    let world = app.world_mut();
    let mut plates = world
        .query_filtered::<(&UiGlobalTransform, &ComputedNode, &InheritedVisibility), With<BikePlate>>();
    // Every test that reads it fails on a plate without a size.
    plates
        .single(world)
        .map_or_else(|_| default(), |(at, node, seen)| (at.translation, node.size(), seen.get()))
}

fn damage(app: &mut App, change: impl FnOnce(&mut Damage)) {
    let world = app.world_mut();
    let mut bikes = world.query_filtered::<&mut Damage, With<Bike>>();
    if let Ok(mut damage) = bikes.single_mut(world) {
        change(&mut damage);
    }
    frames(app, 2);
}

#[test]
fn the_bike_shows_only_while_a_part_is_broken_and_each_one_lights_up() {
    let mut app = new_app();
    assert!(!plate(&mut app).2, "a whole bike shows nothing");
    assert_eq!(lit(&mut app), []);
    for part in Part::ALL {
        damage(&mut app, |damage| damage.0 = damage.0.with(part));
        assert!(lit(&mut app).contains(&part), "{part:?}");
    }
    assert_eq!(lit(&mut app), Part::ALL);
    damage(&mut app, |damage| damage.0 = damage.0.without(Part::Wheel));
    assert!(plate(&mut app).2 && !lit(&mut app).contains(&Part::Wheel));
    damage(&mut app, |damage| *damage = Damage::default());
    assert!(!plate(&mut app).2, "the last repair hides it");
}

#[test]
fn a_part_that_just_broke_blinks_then_stays_lit() {
    let mut app = new_app();
    damage(&mut app, |damage| damage.0 = damage.0.with(Part::Mirror));
    app.world_mut().write_message(PartBroke(Part::Seat));
    damage(&mut app, |damage| damage.0 = damage.0.with(Part::Seat));
    let mut seen = Vec::new();
    // One second, at 16 ms for each frame.
    for _ in 0..60 {
        frames(&mut app, 1);
        seen.push(lit(&mut app));
    }
    assert!(seen.iter().all(|lit| lit.contains(&Part::Mirror)), "an old one never blinks");
    assert!(seen.iter().any(|lit| lit.contains(&Part::Seat)));
    assert!(seen.iter().any(|lit| !lit.contains(&Part::Seat)));
    frames(&mut app, 250);
    let after: Vec<_> = (0..60).map(|_| (frames(&mut app, 1), lit(&mut app)).1).collect();
    assert!(after.iter().all(|lit| lit.contains(&Part::Seat)));
}

#[test]
fn it_lies_beside_the_small_map_and_leaves_with_the_ride() {
    let mut app = new_app();
    damage(&mut app, |damage| damage.0 = damage.0.with(Part::Mirror));
    let (map, side) = small_map(&mut app);
    let (at, size, _) = plate(&mut app);
    assert!(at.x - size.x / 2.0 >= map.x + side / 2.0, "{at} beside {map}");
    assert!(plate(&mut app).2);
    tap(&mut app, KeyCode::KeyM);
    frames(&mut app, 2);
    assert!(!plate(&mut app).2, "the large map covers it");
}

#[test]
fn the_player_resizes_and_hides_it() {
    let mut app = new_app();
    damage(&mut app, |damage| damage.0 = damage.0.with(Part::Mirror));
    let before = plate(&mut app).1;
    app.world_mut().resource_mut::<Dashboard>().bike_size = Size::new(150);
    frames(&mut app, 2);
    assert!((plate(&mut app).1.x / before.x - 1.5).abs() < 0.05);
    assert!(plate(&mut app).2);
    app.world_mut().resource_mut::<Dashboard>().bike = false;
    frames(&mut app, 2);
    assert!(!plate(&mut app).2);
}

#[test]
fn a_whole_bike_shows_beside_the_settings_so_that_the_player_sees_its_size() {
    let mut app = new_app();
    press(&mut app, Press::Open);
    frames(&mut app, 2);
    assert!(!plate(&mut app).2);
    press(&mut app, Press::Turn(Tab::Dashboard));
    frames(&mut app, 2);
    assert!(plate(&mut app).2);
}
