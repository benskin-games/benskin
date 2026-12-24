//! Rides through the yards of others, without a window.

use std::time::Duration;

use avian3d::prelude::*;
use benskin::{
    SimulationPlugin,
    bike::{self, Bike, Controls},
    breakage::Condition,
    client::Client,
    ground::{Shape, Town},
    parts::Damage,
    purse::Purse,
    weather::DaysBefore,
    yards::{Owner, OwnerSays, Pot, Rope, Yards, YardsPlugin},
};
use benskin_sim::{
    shortcut::{Barrier, Belonging, CLOSED_FOR, Kind, Shortcut},
    story::Moment,
    tariffs::Tariffs,
};
use bevy::{prelude::*, time::TimeUpdateStrategy};

#[derive(Resource, Default)]
struct Heard(Vec<Moment>);

fn listen(mut says: MessageReader<OwnerSays>, mut heard: ResMut<Heard>) {
    heard.0.extend(says.read().map(|it| it.about));
}

fn new_app() -> App {
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, TransformPlugin, SimulationPlugin, YardsPlugin))
        .init_resource::<Heard>()
        .add_systems(Update, listen)
        .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_micros(15_625)));
    app.finish();
    app.cleanup();
    app.update();
    app
}

/// The number and the place of the first shortcut of this kind.
fn shortcut(app: &App, kind: Kind) -> (usize, Shortcut) {
    let all = &app.world().resource::<Town>().0.shortcuts;
    let number = all.iter().position(|it| it.kind == kind).expect("the first map has every kind");
    (number, all[number])
}

/// Puts the bike on the way, `along` metres from its start, and lets it look at the other end.
fn put(app: &mut App, yard: &Shortcut, along: f32, across: f32, speed: f32) {
    let (x, z) = yard.way().point(along, across);
    let ahead = yard.way().ahead();
    let ahead = Vec3::new(ahead.0, 0.0, ahead.1);
    let y = app.world().resource::<Shape>().0.height(x, z) + bike::SIZE.y / 2.0 + 0.05;
    let world = app.world_mut();
    let mut bikes = world.query_filtered::<(&mut Transform, &mut LinearVelocity), With<Bike>>();
    for (mut place, mut velocity) in bikes.iter_mut(world) {
        *place = Transform::from_xyz(x, y, z).looking_to(ahead, Vec3::Y);
        velocity.0 = ahead * speed;
    }
}

fn place(app: &mut App) -> Vec3 {
    let world = app.world_mut();
    let mut bikes = world.query_filtered::<&Transform, With<Bike>>();
    bikes.single(world).map(|bike| bike.translation).unwrap_or_default()
}

fn along(app: &mut App, yard: &Shortcut) -> f32 {
    let at = place(app);
    yard.way().locate(at.x, at.z).along
}

/// Rides straight on until the bike is `to` metres along the way. Says whether it came there.
fn ride(app: &mut App, yard: &Shortcut, to: f32, mut look: impl FnMut(&mut App)) -> bool {
    for _ in 0..3_000 {
        let at = place(app);
        let it = yard.way().locate(at.x, at.z);
        if it.along >= to {
            return true;
        }
        let world = app.world_mut();
        let mut bikes =
            world.query_filtered::<(&Transform, &LinearVelocity, &mut Damage), With<Bike>>();
        let (mut turn, mut speed) = (0.0, 0.0);
        for (bike, velocity, mut damage) in bikes.iter_mut(world) {
            // A bent wheel would pull this simple driver into a wall.
            *damage = Damage::default();
            let goal = Vec2::from(yard.way().point(it.along + 6.0, 0.0));
            turn = -bike.forward().xz().angle_to(goal - bike.translation.xz());
            speed = velocity.length();
        }
        let throttle = if speed < 6.0 { 0.6 } else { 0.0 };
        app.insert_resource(Controls { throttle, steer: (2.0 * turn).clamp(-1.0, 1.0) });
        app.update();
        look(app);
    }
    false
}

/// Goes through the middle of a yard, where nothing stands, then far away.
fn pass(app: &mut App, yard: &Shortcut) {
    put(app, yard, yard.middle() - 1.0, 0.0, 0.0);
    app.insert_resource(Controls::default());
    (0..3).for_each(|_| app.update());
    go_away(app, yard);
}

/// Sends the client away: a lost ride costs fuel, and these tests count the money.
fn ride_alone(app: &mut App) {
    let world = app.world_mut();
    let clients: Vec<_> = world.query_filtered::<Entity, With<Client>>().iter(world).collect();
    clients.into_iter().for_each(|client| world.entity_mut(client).despawn());
}

fn go_away(app: &mut App, yard: &Shortcut) {
    put(app, yard, -45.0, 0.0, 0.0);
    (0..5).for_each(|_| app.update());
}

fn count<T: Component>(app: &mut App) -> usize {
    let world = app.world_mut();
    world.query::<&T>().iter(world).count()
}

fn heard(app: &mut App) -> Vec<Moment> {
    std::mem::take(&mut app.world_mut().resource_mut::<Heard>().0)
}

fn sleep(app: &mut App) {
    app.world_mut().resource_mut::<DaysBefore>().0 += 1;
    (0..3).for_each(|_| app.update());
}

#[test]
fn every_kind_of_shortcut_can_be_ridden_from_one_road_to_the_other() {
    for kind in [Kind::Yard, Kind::Passage, Kind::Veranda] {
        let mut app = new_app();
        let (_, yard) = shortcut(&app, kind);
        put(&mut app, &yard, 0.0, 0.0, 0.0);
        let end = yard.way().length();
        let mut nearest = f32::MAX;
        let arrives = ride(&mut app, &yard, end, |app| {
            let bike = place(app);
            let world = app.world_mut();
            for owner in world.query_filtered::<&Transform, With<Owner>>().iter(world) {
                nearest = nearest.min(owner.translation.xz().distance(bike.xz()));
            }
        });
        assert!(arrives, "{kind:?}: stuck at {} of {end} m", along(&mut app, &yard));
        assert!(nearest > 1.0, "{kind:?}: the bike comes {nearest} m near the owner");
        assert!(nearest < 5.0, "{kind:?}: nobody was there");
        assert_eq!(heard(&mut app), [Moment::Trespasses], "{kind:?}");
        assert_eq!(app.world().resource::<Purse>().wallet().total(), 0, "a careful driver pays");
    }
}

#[test]
fn an_owner_warns_once_then_closes_both_ends_and_opens_them_after_some_days() {
    let mut app = new_app();
    let (number, yard) = shortcut(&app, Kind::Yard);
    put(&mut app, &yard, 0.0, 0.0, 0.0);
    app.update();
    let is_shut = |app: &App| app.world().resource::<Yards>().0[number].is_shut();
    for turn in 1..=yard.patience {
        assert!(!heard(&mut app).contains(&Moment::LastWarning), "warned before pass {turn}");
        pass(&mut app, &yard);
        assert_eq!(is_shut(&app), [false; 2], "closed without a warning");
    }
    assert_eq!(heard(&mut app).last(), Some(&Moment::LastWarning));
    pass(&mut app, &yard);
    assert_eq!(heard(&mut app), [Moment::Trespasses, Moment::WayClosed]);
    assert_eq!((is_shut(&app), count::<Rope>(&mut app)), ([true; 2], 2));

    // The owner says so to who comes near, and the rope holds.
    put(&mut app, &yard, 0.0, 0.0, 0.0);
    assert!(!ride(&mut app, &yard, yard.openings[0].along + 1.0, |_| {}));
    assert_eq!(heard(&mut app), [Moment::WayClosed]);
    go_away(&mut app, &yard);
    for day in 0..CLOSED_FOR {
        assert_eq!(is_shut(&app), [true; 2], "open after {day} days");
        sleep(&mut app);
    }
    assert_eq!((is_shut(&app), count::<Rope>(&mut app)), ([false; 2], 0));
}

/// Whatever the player does, no barrier appears where he is.
#[test]
fn nobody_is_locked_in() {
    let mut app = new_app();
    let (number, yard) = shortcut(&app, Kind::Passage);
    put(&mut app, &yard, 0.0, 0.0, 0.0);
    app.update();
    (0..yard.patience).for_each(|_| pass(&mut app, &yard));
    put(&mut app, &yard, yard.middle(), 0.0, 0.0);
    app.update();
    // Out of sight of the owner, but still between the walls and the road.
    put(&mut app, &yard, 2.0, 0.0, 0.0);
    (0..60).for_each(|_| app.update());
    let state = &app.world().resource::<Yards>().0[number];
    assert_eq!((state.temper.barrier(), state.is_shut()), (Some(Barrier::Rope), [false; 2]));
}

#[test]
fn a_pot_and_a_bench_are_paid_when_a_fast_bike_hits_them() {
    let tariffs = Tariffs::shipped().unwrap();
    for (what, price) in
        [(Belonging::Pot, tariffs.yards.pot), (Belonging::Bench, tariffs.yards.bench)]
    {
        let mut app = new_app();
        ride_alone(&mut app);
        let (_, yard) = shortcut(&app, Kind::Yard);
        let (_, at) = yard.belongings().into_iter().find(|it| it.0 == what).unwrap();
        let it = yard.way().locate(at.0, at.1);
        put(&mut app, &yard, it.along - 5.0, it.across, 0.0);
        (0..3).for_each(|_| app.update());
        put(&mut app, &yard, it.along - 5.0, it.across, 12.0);
        app.insert_resource(Controls { throttle: 0.9, steer: 0.0 });
        (0..60).for_each(|_| app.update());
        let world = app.world_mut();
        let over = match what {
            Belonging::Pot => world.query::<&Pot>().iter(world).filter(|pot| pot.is_over).count(),
            Belonging::Bench => 1,
        };
        let purse = *world.resource::<Purse>();
        assert_eq!((over, purse.last_change(), purse.changes()), (1, -price, 1), "{what:?}");
        assert!(heard(&mut app).contains(&Moment::KnocksOver), "{what:?}");
    }
}

#[test]
fn a_fast_bike_breaks_through_a_row_of_benches_and_pays() {
    let mut app = new_app();
    ride_alone(&mut app);
    let (number, yard) = shortcut(&app, Kind::Yard);
    {
        let mut yards = app.world_mut().resource_mut::<Yards>();
        let temper = &mut yards.0[number].temper;
        // The second time, the owner takes benches.
        for _ in 0..2 {
            (0..CLOSED_FOR).for_each(|_| temper.sleep());
            while temper.barrier().is_none() {
                let _ = temper.pass(yard.patience, 0);
            }
        }
        assert_eq!(temper.barrier(), Some(Barrier::Bench));
    }
    go_away(&mut app, &yard);
    let standing = count::<Condition>(&mut app);
    put(&mut app, &yard, 0.0, 0.0, 14.0);
    app.insert_resource(Controls { throttle: 1.0, steer: 0.0 });
    (0..100).for_each(|_| app.update());
    let past = along(&mut app, &yard) - yard.openings[0].along;
    assert!(past > 1.0, "stopped {past} m past the benches");
    assert!(count::<Condition>(&mut app) < standing);
    let paid = -app.world().resource::<Purse>().wallet().total();
    let price = Tariffs::shipped().unwrap().yards.bench;
    assert!(paid >= price && paid % price == 0, "{paid} FCFA");
}

#[test]
fn the_ground_of_a_yard_shakes_the_client_of_a_fast_driver() {
    let mood = |speed: f32| {
        let mut app = new_app();
        let (_, yard) = shortcut(&app, Kind::Veranda);
        put(&mut app, &yard, yard.openings[0].along + 1.0, 0.0, speed);
        for _ in 0..180 {
            app.insert_resource(Controls { throttle: speed / 14.0, steer: 0.0 });
            app.update();
        }
        let world = app.world_mut();
        world.query::<&Client>().iter(world).next().map(Client::mood)
    };
    assert_ne!(mood(13.0), mood(4.0));
}
