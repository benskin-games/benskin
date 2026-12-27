use std::{collections::BTreeMap, time::Duration};

use benskin_sim::{
    fallen_pole::{Down, Fall},
    power::Network,
};
use bevy::time::TimeUpdateStrategy;

use super::*;
use crate::{
    SimulationPlugin,
    deep_water::{LastSafe, Sinks},
    fallen_poles::{Fallen, FallenPoles},
    ground::Streamed,
    play::groves::Trunks,
    power::Power,
    street,
};

mod came;
mod late;
mod river;

const STEP: Duration = Duration::from_micros(15_625);

/// The game without anything that draws, and without a client on the bike.
fn game() -> App {
    let mut app = App::new();
    app.add_plugins((
        MinimalPlugins,
        TransformPlugin,
        SimulationPlugin,
        crate::riders::RidersPlugin,
        crate::cars::CarsPlugin,
        crate::crossing::CrossingPlugin,
        crate::chase::ChasePlugin,
        crate::watering::WateringPlugin,
        crate::theft::TheftPlugin,
        crate::police::PolicePlugin,
        crate::yards::YardsPlugin,
        crate::theft::night::NightPlugin,
    ))
    .insert_resource(TimeUpdateStrategy::ManualDuration(STEP));
    app.finish();
    app.cleanup();
    app.update();
    let mut clients = app.world_mut().query_filtered::<Entity, With<Client>>();
    for client in clients.iter(app.world()).collect::<Vec<_>>() {
        app.world_mut().despawn(client);
    }
    app.update();
    app
}

fn region(app: &App) -> Region {
    app.world().resource::<Town>().0.region
}

/// Puts the bike in the gate to this map, or a little behind it when the map shows what is there. Waits
/// until the next map is made, and until the picture is back.
fn ride_through_the_gate(app: &mut App, to: Region) {
    let town = &app.world().resource::<Town>().0;
    let (gate, shows) = (*town.gate_to(to).unwrap(), town.shown().joins().next().is_some());
    let behind = if shows { over::BEHIND + 5.0 } else { 0.0 };
    let at = (Vec2::from(gate.at) - Vec2::from(gate.inwards) * behind).into();
    let mut bikes = app.world_mut().query_filtered::<&mut Transform, With<Bike>>();
    let mut bike = bikes.single_mut(app.world_mut()).unwrap();
    (bike.translation.x, bike.translation.z) = at;
    app.update();
    let since = std::time::Instant::now();
    let is_ready = |app: &App| {
        let world = app.world();
        region(app) == to || world.resource::<Next>().has(to, nights::today(world))
    };
    while shows && !is_ready(app) {
        assert!(since.elapsed().as_secs() < 100, "nobody makes the map behind the gate");
        app.update();
    }
    (0..150).for_each(|_| app.update());
}

/// How many things with each name are there, without those that come and go around the player.
fn things(app: &mut App) -> BTreeMap<String, usize> {
    let mut things = BTreeMap::new();
    let mut names = app.world_mut().query_filtered::<&Name, Without<Streamed>>();
    for name in names.iter(app.world()) {
        *things.entry(name.to_string()).or_default() += 1;
    }
    things
}

#[test]
fn a_ride_there_and_back_brings_the_same_town_back() {
    let mut app = game();
    // The first ride leads to a map that shows its neighbours, as in the game.
    ride_through_the_gate(&mut app, Region::FirstRoad);
    ride_through_the_gate(&mut app, Region::LargeTown);
    let before = things(&mut app);
    ride_through_the_gate(&mut app, Region::FirstRoad);
    assert_eq!(region(&app), Region::FirstRoad);
    let road = things(&mut app);
    for gone in ["Kiosk", "Workshop", "Bench", "Other rider", "Crossing"] {
        assert!(before.contains_key(gone), "{gone}");
        assert!(!road.contains_key(gone), "{gone} came along");
    }
    // The road has its own river. The banks of a map are one thing, so a second one came along.
    assert_eq!((before.get("Banks"), road.get("Banks")), (Some(&1), Some(&1)));
    // The great river has a bridge here too, but the town has more of them.
    for fewer in ["Bridge", "Rails of a bridge"] {
        assert!(road[fewer] < before[fewer], "{fewer}: {} of {}", road[fewer], before[fewer]);
    }
    ride_through_the_gate(&mut app, Region::LargeTown);
    assert_eq!(region(&app), Region::LargeTown);
    let after = things(&mut app);
    // The bike is somewhere else now, so other puddles have a visitor.
    for (name, count) in before.iter().filter(|(name, _)| !name.ends_with("at a puddle")) {
        assert_eq!(after.get(name), Some(count), "{name}");
    }
}

#[test]
fn a_rider_comes_in_at_the_gate_that_leads_back_and_stands_on_the_ground() {
    let mut app = game();
    ride_through_the_gate(&mut app, Region::FirstRoad);
    let mut bikes = app.world_mut().query_filtered::<&Transform, With<Bike>>();
    let bike = *bikes.single(app.world()).unwrap();
    let gate = app.world().resource::<Town>().0.gate_to(Region::LargeTown).unwrap();
    assert!(bike.translation.xz().distance(gate.comes_in().into()) < 3.0, "{bike:?}");
    assert!(bike::heading(&bike).xz().dot(gate.inwards.into()) > 0.9, "looks into the map");
    let height = app.world().resource::<Shape>().0.height(bike.translation.x, bike.translation.z);
    assert!((bike.translation.y - height - bike::SIZE.y / 2.0).abs() < 0.3, "{bike:?}, {height}");
    assert_eq!(*app.world().resource::<Journey>(), Journey::Rides);
}

#[test]
fn a_bank_of_the_last_map_is_no_safe_place_on_the_next_one() {
    let mut app = game();
    let mut bikes = app.world_mut().query_filtered::<(Entity, &LastSafe), With<Bike>>();
    let (bike, safe) = bikes.single(app.world()).unwrap();
    let before = safe.0.unwrap();
    app.world_mut().entity_mut(bike).insert(Sinks(0.5));
    ride_through_the_gate(&mut app, Region::FirstRoad);
    let bike = app.world().entity(bike);
    assert!(!bike.contains::<Sinks>(), "it still sinks");
    // The road has water too, so the driver soon knows a safe place there.
    let (safe, here) = (bike.get::<LastSafe>().unwrap().0, bike.get::<Transform>().unwrap());
    let is_here = safe.is_none_or(|it| it.translation.distance(here.translation) < 20.0);
    assert!(is_here, "it goes back to {safe:?}, and was at {before:?}");
}

#[test]
fn the_trunks_around_a_rider_are_those_of_his_map() {
    let mut app = game();
    ride_through_the_gate(&mut app, Region::FirstRoad);
    let mut bikes = app.world_mut().query_filtered::<&Transform, With<Bike>>();
    let bike = bikes.single(app.world()).unwrap().translation.xz();
    let mut trunks = app.world_mut().query_filtered::<&Transform, With<Trunks>>();
    let places: Vec<Vec2> = trunks.iter(app.world()).map(|it| it.translation.xz()).collect();
    assert!(places.len() > 3, "{places:?}");
    assert!(places.iter().all(|it| it.distance(bike) < 60.0), "{places:?} around {bike}");
}

#[test]
fn a_client_keeps_the_player_on_the_map() {
    let mut app = game();
    let mut bikes = app.world_mut().query_filtered::<Entity, With<Bike>>();
    let bike = bikes.single(app.world()).unwrap();
    app.world_mut().spawn((Client::default(), Transform::default(), ChildOf(bike)));
    ride_through_the_gate(&mut app, Region::FirstRoad);
    assert_eq!(region(&app), Region::LargeTown);
}

#[test]
fn the_road_goes_on_to_the_mountain_town_with_its_own_riders() {
    let mut app = game();
    ride_through_the_gate(&mut app, Region::FirstRoad);
    ride_through_the_gate(&mut app, Region::MountainTown);
    let there = things(&mut app);
    for name in ["Kiosk", "Workshop", "Other rider", "Waving client"] {
        assert!(there.contains_key(name), "no {name} in {there:?}");
    }
    assert!(!there.contains_key("Bench"), "a person placed it in the large town");
    let network = Network::of(app.world().resource::<Town>().0.shown());
    assert!(app.world().resource::<Power>().network == network, "the cables of another map");
}

#[test]
fn a_game_that_opens_in_another_town_takes_the_player_there() {
    let mut app = game();
    open_on(app.world_mut(), Region::MarketTown);
    (0..5).for_each(|_| app.update());
    assert_eq!(region(&app), Region::MarketTown);
    assert!(things(&mut app).contains_key("Kiosk"));
    let mut bikes = app.world_mut().query_filtered::<&Transform, With<Bike>>();
    let at = bikes.single(app.world()).unwrap().translation;
    assert!(at.xz().length() < 1.0, "it starts on the main street: {at}");
}

#[test]
fn a_fallen_pole_still_lies_in_its_own_town_after_a_trip() {
    let mut app = game();
    let town = &app.world().resource::<Town>().0;
    let fall = Fall::after(town, (0.0, -700.0), 8.0, (1.0, 0.0), &[]).unwrap();
    app.world_mut().resource_mut::<FallenPoles>().0 = vec![Fallen::lying(fall, Down::default())];
    let down = |app: &App| app.world().resource::<FallenPoles>().0.len();
    ride_through_the_gate(&mut app, Region::FirstRoad);
    assert_eq!(down(&app), 0, "it came along");
    ride_through_the_gate(&mut app, Region::LargeTown);
    assert_eq!(down(&app), 1);
}

#[test]
fn a_game_that_opens_in_another_town_fills_its_street_once() {
    let mut app = game();
    ride_through_the_gate(&mut app, Region::FirstRoad);
    ride_through_the_gate(&mut app, Region::MountainTown);
    let before = things(&mut app);
    app.world_mut().run_schedule(OpenGame);
    app.update();
    let after = things(&mut app);
    for name in ["Other rider", "Waving client", "Crossing", "Bike"] {
        assert_eq!(after.get(name), before.get(name), "{name}");
    }
}

/// One more night is over, and the driver slept or not.
fn a_night(app: &mut App, slept: bool) {
    app.world_mut().resource_mut::<crate::weather::DaysBefore>().0 += 1;
    app.world_mut().write_message(crate::purse::Evening { fee: 0, slept });
}

/// The driver sleeps through one more night, and the picture is back.
fn sleep(app: &mut App) {
    a_night(app, true);
    let since = std::time::Instant::now();
    app.update();
    while *app.world().resource::<Journey>() != Journey::Rides {
        assert!(since.elapsed().as_secs() < 100, "the night never ends");
        app.update();
    }
}

#[test]
fn the_player_wakes_up_at_the_same_place_in_a_town_that_changed() {
    let mut app = game();
    let before = app.world().resource::<Town>().0.clone();
    let place = |app: &mut App| {
        let mut bikes = app.world_mut().query_filtered::<&Transform, With<Bike>>();
        bikes.single(app.world()).unwrap().translation
    };
    let (slept, bench) = (place(&mut app), things(&mut app)["Bench"]);
    (0..8).for_each(|_| sleep(&mut app));
    let now = &app.world().resource::<Town>().0;
    assert_eq!((now.region, now.days.nights), (Region::LargeTown, 8));
    assert_ne!(now.streets, before.streets);
    assert_ne!(now.buildings(), before.buildings());
    assert_eq!(things(&mut app)["Bench"], bench);
    let woken = place(&mut app);
    assert!(woken.xz().distance(slept.xz()) < 0.5, "{slept} {woken}");
    let height = app.world().resource::<Shape>().0.height(woken.x, woken.z);
    assert!((woken.y - height - bike::SIZE.y / 2.0).abs() < 0.3, "{woken}, {height}");
}

#[test]
fn a_driver_who_rides_through_the_night_finds_the_new_town_later() {
    let mut app = game();
    let mut bikes = app.world_mut().query_filtered::<Entity, With<Bike>>();
    let bike = bikes.single(app.world()).unwrap();
    let sits = (Client::default(), Transform::default(), ChildOf(bike));
    let client = app.world_mut().spawn(sits).id();
    a_night(&mut app, false);
    for _ in 0..200 {
        app.update();
        assert_eq!(*app.world().resource::<Journey>(), Journey::Rides, "it gets dark on a ride");
    }
    assert_eq!(app.world().resource::<Town>().0.days.nights, 0);
    assert!(app.world_mut().despawn(client), "the client is gone");
    sleep(&mut app);
    assert_eq!(app.world().resource::<Town>().0.days.nights, 2);
}

#[test]
fn a_night_near_a_gate_ends_too() {
    let mut app = game();
    let gate = app.world().resource::<Town>().0.gates[0];
    let before = Vec2::from(gate.at) + Vec2::from(gate.inwards) * 60.0;
    let mut bikes = app.world_mut().query_filtered::<&mut Transform, With<Bike>>();
    let mut bike = bikes.single_mut(app.world_mut()).unwrap();
    (bike.translation.x, bike.translation.z) = before.into();
    (0..5).for_each(|_| app.update());
    sleep(&mut app);
    assert_eq!(app.world().resource::<Town>().0.days.nights, 1);
    ride_through_the_gate(&mut app, gate.to);
    let town = &app.world().resource::<Town>().0;
    assert_eq!((town.region, town.days.nights), (gate.to, 1));
}

#[test]
fn an_evening_after_a_damaged_number_of_days_stops_nothing() {
    use crate::weather::{Day, DaysBefore};

    let mut app = game();
    app.world_mut().resource_mut::<DaysBefore>().0 = u32::MAX;
    let evening = app.world().resource::<Day>().clone().at_hour(21.9);
    app.insert_resource(evening);
    (0..5).for_each(|_| app.update());
    assert_eq!(*app.world().resource::<Journey>(), Journey::Rides);
}

#[test]
fn a_bike_that_slept_where_a_house_grew_stands_on_the_street() {
    let map = street::map().after(Days { nights: 30, seed: 3 });
    let shape = Shape(street::relief());
    let house = map.buildings()[40].area.middle();
    let bike = Transform::from_xyz(house.0, 1.0, house.1);
    let woken = nights::woken(&map, &shape, &bike).translation;
    let is_near = |it: &benskin_sim::map::Street| it.locate(woken.x, woken.z).across.abs() < 0.1;
    assert!(map.streets.iter().any(is_near), "{woken}");
    let beside = Transform::from_xyz(woken.x, 1.0, woken.z);
    assert_eq!(nights::woken(&map, &shape, &beside), beside);
}

#[test]
fn a_fallen_pole_still_lies_there_the_next_morning() {
    let mut app = game();
    let town = &app.world().resource::<Town>().0;
    let fall = Fall::after(town, (0.0, -700.0), 8.0, (1.0, 0.0), &[]).unwrap();
    app.world_mut().resource_mut::<FallenPoles>().0 = vec![Fallen::lying(fall, Down::default())];
    sleep(&mut app);
    assert_eq!(app.world().resource::<FallenPoles>().0.len(), 1);
}

#[test]
fn someone_who_moves_to_the_next_town_rides_along_to_their_new_home() {
    use benskin_sim::moving::Luggage;

    use crate::{
        bargain::Agreed,
        client::Passenger,
        moving::Moves,
        rides::{GoesTo, Patience, Travels},
    };

    let mut app = game();
    let mut bikes = app.world_mut().query_filtered::<Entity, With<Bike>>();
    let bike = bikes.single(app.world()).unwrap();
    let who = Passenger::MarketTrader;
    let client = app
        .world_mut()
        .spawn((
            (Client::default(), who, Transform::default(), ChildOf(bike)),
            (Beyond(Region::MountainTown), Agreed::default(), Patience::new(who, 5_000.0)),
            (Moves::new(Luggage::Suitcases, 5_000.0), GoesTo(Vec2::ZERO), Travels::default()),
        ))
        .id();
    let goes_to = |app: &App| app.world().get::<GoesTo>(client).unwrap().0;
    let gate = |app: &App, to| Vec2::from(app.world().resource::<Town>().0.gate_to(to).unwrap().at);

    ride_through_the_gate(&mut app, Region::FirstRoad);
    assert_eq!(region(&app), Region::FirstRoad);
    assert_eq!(goes_to(&app), gate(&app, Region::MountainTown), "along the road");
    assert_eq!(app.world().get::<Moves>(client).unwrap().loose(), 0.0, "the gate shook the load");

    ride_through_the_gate(&mut app, Region::LargeTown);
    assert_eq!(region(&app), Region::FirstRoad, "the client does not go back");

    ride_through_the_gate(&mut app, Region::MountainTown);
    assert_eq!(region(&app), Region::MountainTown);
    assert!(app.world().get::<Beyond>(client).is_none(), "they are in their town");
    let away = goes_to(&app).distance(gate(&app, Region::FirstRoad));
    assert!((60.0..800.0).contains(&away), "the new home is {away} m from the gate");
}

#[test]
fn what_fell_from_the_rack_before_a_gate_is_lost() {
    use benskin_sim::moving::{Luggage, Piece};

    use crate::moving::{Fallen as Lost, Moves, falling};

    let mut app = game();
    let mut bikes = app.world_mut().query_filtered::<(Entity, &Transform), With<Bike>>();
    let (bike, &place) = bikes.single(app.world()).unwrap();
    let client = app
        .world_mut()
        .spawn((
            (Client::default(), Transform::default(), ChildOf(bike)),
            (Beyond(Region::MountainTown), Moves::new(Luggage::Suitcases, 5_000.0)),
        ))
        .id();
    let thing = falling(Piece::Bag, client, &place, Vec3::ZERO, app.world().resource::<Shape>());
    app.world_mut().spawn(thing);
    app.update();
    let mut lost = app.world_mut().query::<&Lost>();
    assert_eq!(lost.iter(app.world()).count(), 1);

    ride_through_the_gate(&mut app, Region::FirstRoad);
    assert!(app.world().get::<Moves>(client).is_some(), "the client rides along");
    assert_eq!(lost.iter(app.world()).count(), 0, "it stays in the old town");
}
