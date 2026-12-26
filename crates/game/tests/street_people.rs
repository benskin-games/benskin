//! Looks at the people who work beside the street, without a window.

use std::time::{Duration, Instant};

use avian3d::prelude::{LinearVelocity, RigidBody, TransformInterpolation};
use benskin::{
    SimulationPlugin,
    bike::Bike,
    busy::Paid,
    bystanders::{Astray, Bystander},
    floored::Floored,
    ground::{Shape, Town},
    parts::{Damage, WORKSHOP},
    street_people::{StreetPeoplePlugin, Worker},
    view::ViewPlugin,
    walking::{Going, Model, Shown, WalkingPlugin},
    weather::Day,
};
use benskin_sim::{
    clutter::clutter,
    map::{BuildingKind, Lot},
    parts::{Broken, Part},
};
use bevy::{
    log::LogPlugin,
    prelude::*,
    render::{RenderPlugin, settings::WgpuSettings},
    time::TimeUpdateStrategy,
    winit::WinitPlugin,
};

const LONGEST_LOAD: Duration = Duration::from_secs(60);
/// The height of the middle of the bike above the ground, in metres.
const HEIGHT: f32 = 0.55;
/// Among the traders of the large market.
const MARKET: Vec2 = Vec2::new(66.0, 448.0);

/// The town at this hour, with the bike here, but no window and no graphics card.
fn town(hour: f32, at: Vec2) -> App {
    let mut app = App::new();
    app.add_plugins((
        DefaultPlugins
            .set(RenderPlugin {
                render_creation: WgpuSettings { backends: None, ..default() }.into(),
                ..default()
            })
            .disable::<WinitPlugin>()
            .disable::<LogPlugin>(),
        SimulationPlugin,
        ViewPlugin,
        WalkingPlugin,
        StreetPeoplePlugin,
    ))
    .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_micros(15_625)));
    app.finish();
    app.cleanup();
    app.update();
    let day = app.world().resource::<Day>().clone().at_hour(hour);
    app.insert_resource(day);
    put_the_bike(&mut app, at);
    app
}

fn put_the_bike(app: &mut App, at: Vec2) {
    let world = app.world_mut();
    let mut bikes =
        world.query_filtered::<(Entity, &mut Transform, &mut LinearVelocity), With<Bike>>();
    let Ok((bike, mut place, mut speed)) = bikes.single_mut(world) else { unreachable!("no bike") };
    (place.translation, speed.0) = (Vec3::new(at.x, HEIGHT, at.y), Vec3::ZERO);
    world.entity_mut(bike).remove::<TransformInterpolation>();
}

fn wait(app: &mut App, seconds: f32) {
    for _ in 0..(seconds * 64.0) as u32 {
        app.update();
    }
}

/// Everyone at work, and where they stand. Some who shop have the model of a seller.
fn workers(app: &mut App) -> Vec<(Worker, Vec3)> {
    let world = app.world_mut();
    let mut models = world.query::<(&Model, &GlobalTransform, &ChildOf)>();
    let is_at_work =
        |body: Entity| world.get::<Name>(body).is_some_and(|name| name.as_str() == "Street worker");
    models
        .iter(world)
        .filter(|(.., body)| is_at_work(body.parent()))
        .filter_map(|(model, place, _)| match model {
            Model::Worker(who) => Some((*who, place.translation())),
            _ => None,
        })
        .collect()
}

/// The middle of a building, and a place some metres in front of it.
fn before(app: &App, kind: BuildingKind, looks: u8, look: u8, away: f32) -> Option<(Vec2, Vec2)> {
    let buildings = app.world().resource::<Town>().0.buildings();
    let building = buildings.iter().find(|it| it.kind == kind && it.variant % looks == look)?;
    let middle = Vec2::from(building.area.middle());
    Some((middle, middle + Vec2::from(building.towards) * away))
}

#[test]
fn a_seller_stands_behind_the_goods_and_goes_when_the_player_is_far() {
    let mut app = town(12.0, Vec2::ZERO);
    let (stall, street) = before(&app, BuildingKind::Goods, 7, 0, 6.0).expect("the town has it");
    put_the_bike(&mut app, street);
    wait(&mut app, 1.0);
    let nearest = seller_at(&mut app, stall).expect("a seller");
    assert!(nearest.distance(stall) < 2.5, "{nearest} is not at {stall}");
    assert!(nearest.distance(street) > stall.distance(street), "in front of the goods");
    put_the_bike(&mut app, stall + Vec2::splat(400.0));
    wait(&mut app, 1.0);
    assert!(workers(&mut app).iter().all(|it| it.1.xz().distance(stall) > 100.0));
}

#[test]
fn a_market_is_full_of_people_and_nobody_stands_in_the_goods_or_in_someone_else() {
    let mut app = town(11.0, MARKET);
    let map = &app.world().resource::<Town>().0;
    let goods = clutter(map).into_iter().map(|it| it.area);
    let taken: Vec<_> = goods.chain(map.buildings().iter().map(|it| it.area)).collect();
    wait(&mut app, 1.0);
    let mut moved = 0;
    let mut before = shoppers(&mut app);
    for _ in 0..20 {
        wait(&mut app, 1.0);
        let people = shoppers(&mut app);
        assert!(people.len() >= 10, "only {} people shop here", people.len());
        // Some sellers have a place between their own goods.
        let is_in = |at: &&Vec2| taken.iter().any(|it| it.contains(at.x, at.y));
        assert_eq!(people.iter().find(is_in), None, "someone stands in something");
        let sellers = workers(&mut app).into_iter().map(|it| it.1.xz());
        let all: Vec<Vec2> = people.iter().copied().chain(sellers).collect();
        for (number, at) in all.iter().enumerate() {
            let near = all[..number].iter().map(|it| it.distance(*at)).fold(f32::MAX, f32::min);
            assert!(near > 0.5, "two people share {at}");
        }
        moved += people.iter().filter(|at| !before.contains(at)).count();
        before = people;
    }
    assert!(moved > 20, "nobody goes from heap to heap");
    let day = app.world().resource::<Day>().clone().at_hour(21.7);
    app.insert_resource(day);
    put_the_bike(&mut app, Vec2::new(0.0, -400.0));
    wait(&mut app, 1.0);
    assert_eq!(shoppers(&mut app), [], "they shop where nobody sells");
    put_the_bike(&mut app, MARKET);
    wait(&mut app, 1.0);
    let people = shoppers(&mut app).len();
    assert!(people < 5, "{people} people shop at night");
}

/// Everyone on foot whom a bike can knock over, or not, and where they stand.
fn bystanders(app: &mut App, can_fall: bool) -> Vec<(Entity, Transform)> {
    let world = app.world_mut();
    let mut people = world.query::<(Entity, &Bystander, &Name, &Transform)>();
    let people = people.iter(world).filter(|it| it.1.can_fall == can_fall);
    people.filter(|it| it.2.as_str() == "Shopper").map(|it| (it.0, *it.3)).collect()
}

/// The bike comes at this person from the middle of the street, 8 m away.
fn ride_at(app: &mut App, who: Transform, speed: f32, each: &mut impl FnMut(&mut App)) {
    ride_until(app, who, speed, &mut |app| {
        each(app);
        false
    });
}

/// Lets the bike ride this way, in metres per second. The wheels only roll ahead.
fn push(app: &mut App, way: Vec2) {
    let world = app.world_mut();
    let mut bikes = world.query_filtered::<(&mut Transform, &mut LinearVelocity), With<Bike>>();
    let Ok((mut place, mut velocity)) = bikes.single_mut(world) else { unreachable!("no bike") };
    velocity.0 = Vec3::new(way.x, 0.0, way.y);
    place.look_to(velocity.0, Vec3::Y);
}

/// The same, but the bike goes back as soon as `ends` says so. Whether it did.
fn ride_until(
    app: &mut App,
    who: Transform,
    speed: f32,
    ends: &mut impl FnMut(&mut App) -> bool,
) -> bool {
    let at = who.translation.xz();
    let start = at + (who.rotation * Vec3::new(-7.5, 0.0, -2.4)).xz();
    let way = (at - start).normalize() * speed;
    put_the_bike(app, start);
    let has_ended = (0..(12.0 / speed * 64.0) as u32).any(|_| {
        push(app, way);
        app.update();
        ends(app)
    });
    put_the_bike(app, start);
    has_ended
}

#[test]
fn a_fast_bike_knocks_shoppers_over_and_they_go_back_to_the_goods() {
    let mut app = town(11.0, MARKET);
    let map = &app.world().resource::<Town>().0;
    let goods = clutter(map).into_iter().map(|it| it.area);
    let taken: Vec<_> = goods.chain(map.buildings().iter().map(|it| it.area)).collect();
    wait(&mut app, 1.0);
    let mut fell = 0;
    // Heaps of goods stop the bike before some of them. People come and go, so look again each time.
    for turn in 0..6 {
        if fell == 2 {
            break;
        }
        let Some((who, place)) = bystanders(&mut app, true).into_iter().nth(turn) else { break };
        let mut falls = false;
        ride_at(&mut app, place, 14.0, &mut |app| {
            falls |= app.world().get::<Floored>(who).is_some()
        });
        if !falls {
            continue;
        }
        fell += 1;
        wait(&mut app, 4.0);
        assert!(app.world().get::<Floored>(who).is_some(), "nobody gets up at once");
        let at = app.world().get::<Transform>(who).unwrap().translation.xz();
        // The bike also throws goods out of the way.
        let world = app.world_mut();
        let mut solids = world.query_filtered::<&Transform, With<RigidBody>>();
        let solids: Vec<Vec2> = solids.iter(world).map(|it| it.translation.xz()).collect();
        let stands = |it: &&Lot| solids.iter().any(|at| at.distance(it.middle().into()) < 0.1);
        assert!(taken.iter().filter(stands).count() > 10, "no goods stand there");
        let inside = taken.iter().filter(stands).any(|it| it.contains(at.x, at.y));
        assert!(!inside, "they lie in something at {at}");
        wait(&mut app, 14.0);
        assert!(app.world().get::<Astray>(who).is_none(), "they do not go back");
    }
    assert!(fell >= 2, "only {fell} fell");
}

#[test]
fn a_child_jumps_clear_of_a_fast_bike() {
    let mut app = town(11.0, MARKET);
    wait(&mut app, 1.0);
    let children = bystanders(&mut app, false);
    assert!(!children.is_empty(), "no child shops here");
    let mut jumped = 0;
    for (who, place) in children.into_iter().take(4) {
        let (mut left, mut nearest) = (false, f32::MAX);
        ride_at(&mut app, place, 14.0, &mut |app| {
            let world = app.world_mut();
            let mut bikes = world.query_filtered::<&Transform, With<Bike>>();
            let bike = bikes.single(world).unwrap().translation.xz();
            // Those far behind the player go home.
            let Ok(person) = world.get_entity(who) else { return };
            assert!(!person.contains::<Floored>(), "a child falls");
            left |= person.contains::<Astray>();
            nearest =
                nearest.min(person.get::<Transform>().unwrap().translation.xz().distance(bike));
        });
        assert!(!left || nearest > 0.55, "the bike comes to {nearest} m from a child");
        jumped += usize::from(left);
    }
    assert!(jumped > 0, "no child jumps");
}

#[test]
fn nobody_goes_back_into_a_bike_that_stands_in_their_place() {
    let mut app = town(11.0, MARKET);
    wait(&mut app, 1.0);
    // A stall can stand in the way of the bike to some of them.
    let mut people = bystanders(&mut app, true).into_iter();
    let left = people.find(|(who, place)| {
        ride_until(&mut app, *place, 5.0, &mut |app| {
            let now = app.world().get::<Transform>(*who);
            now.is_some_and(|now| now.translation.distance(place.translation) > 0.9)
        })
    });
    let (who, place) = left.expect("the bike reaches someone");
    let home = place.translation.xz();
    let bike = home + (place.rotation * Vec3::new(0.0, 0.0, -0.3)).xz();
    put_the_bike(&mut app, bike);
    wait(&mut app, 5.0);
    let beside = app.world().get::<Transform>(who).unwrap().translation.xz().distance(bike);
    assert!(beside > 0.4, "they stand {beside} m from the middle of the bike");
    put_the_bike(&mut app, home + Vec2::new(8.0, 2.4));
    wait(&mut app, 6.0);
    assert!(app.world().get::<Astray>(who).is_none(), "they never go back");
}

/// Where everyone stands who shops.
fn shoppers(app: &mut App) -> Vec<Vec2> {
    let world = app.world_mut();
    let mut people = world.query::<(&Name, &Transform)>();
    let people = people.iter(world).filter(|(name, _)| name.as_str() == "Shopper");
    people.map(|(_, place)| place.translation.xz()).collect()
}

#[test]
fn the_guard_sits_at_the_gate_only_after_dark() {
    for (hour, is_there) in [(12.0, false), (20.0, true)] {
        let mut app = town(hour, Vec2::ZERO);
        let (_, street) = before(&app, BuildingKind::Villa, 4, 3, 12.0).expect("the town has it");
        put_the_bike(&mut app, street);
        wait(&mut app, 1.0);
        let guards = workers(&mut app).into_iter().filter(|it| it.0 == Worker::NightGuard);
        assert_eq!(guards.count() > 0, is_there, "at {hour}");
    }
}

#[test]
fn the_mechanic_comes_to_the_bike_after_a_repair_and_goes_back() {
    let mut app = town(12.0, WORKSHOP + Vec2::X * 6.5);
    set_damage(&mut app, Broken::default().with(Part::Wheel));
    let start = Instant::now();
    while !is_shown(&mut app) {
        assert!(start.elapsed() < LONGEST_LOAD, "the mechanic never came");
        app.update();
    }
    let home = mechanic(&mut app).expect("a mechanic");
    set_damage(&mut app, Broken::default());
    wait(&mut app, 2.0);
    assert!(mechanic(&mut app).expect("a mechanic").distance(home) < 0.01, "nobody paid him");

    set_damage(&mut app, Broken::default().with(Part::Wheel));
    wait(&mut app, 0.1);
    set_damage(&mut app, Broken::default());
    app.world_mut().write_message(Paid);
    wait(&mut app, 6.0);
    let bike = WORKSHOP + Vec2::X * 6.5;
    let there = mechanic(&mut app).expect("a mechanic").distance(bike);
    assert!((0.5..1.3).contains(&there), "he kneels {there} m from the bike");

    put_the_bike(&mut app, bike + Vec2::X * 8.0);
    wait(&mut app, 6.0);
    assert!(
        mechanic(&mut app).expect("a mechanic").distance(home) < 0.1,
        "he stays away from his place"
    );
}

#[test]
fn a_seller_throws_her_arms_up_when_the_player_hits_her_stall() {
    let mut app = town(12.0, Vec2::ZERO);
    let (stall, street) = before(&app, BuildingKind::Goods, 7, 0, 5.0).expect("the town has it");
    put_the_bike(&mut app, street);
    let start = Instant::now();
    while highest_hand(&mut app, stall) == 0.0 {
        assert!(start.elapsed() < LONGEST_LOAD, "the seller never came");
        app.update();
    }
    wait(&mut app, 1.0);
    assert!(highest_hand(&mut app, stall) < 1.1, "she shouts at nobody");
    let mut highest = 0.0_f32;
    for frame in 0..320 {
        if frame < 50 {
            push(&mut app, (stall - street).normalize() * 7.0);
        }
        app.update();
        highest = highest.max(highest_hand(&mut app, stall));
    }
    assert!(highest > 1.2, "her hands only reach {highest} m");
}

/// The seller nearest to this stall.
fn seller_at(app: &mut App, stall: Vec2) -> Option<Vec2> {
    let sellers = workers(app).into_iter().filter(|it| it.0 == Worker::StallOwner);
    let places = sellers.map(|it| it.1.xz());
    places.min_by(|one, other| one.distance(stall).total_cmp(&other.distance(stall)))
}

/// How high above the ground the hands of the seller at this stall are, in metres. 0 before their models are there.
fn highest_hand(app: &mut App, stall: Vec2) -> f32 {
    let Some(seller) = seller_at(app, stall) else { return 0.0 };
    let world = app.world_mut();
    let ground = world.resource::<Shape>().0.height(stall.x, stall.y);
    let mut bones = world.query::<(&Name, &GlobalTransform)>();
    bones
        .iter(world)
        .filter(|(name, _)| name.ends_with("LeftHand") || name.ends_with("RightHand"))
        .map(|(_, place)| place.translation())
        .filter(|hand| hand.xz().distance(seller) < 0.9)
        .map(|hand| hand.y - ground)
        .fold(0.0, f32::max)
}

fn set_damage(app: &mut App, broken: Broken) {
    let world = app.world_mut();
    world.query::<&mut Damage>().iter_mut(world).for_each(|mut damage| damage.0 = broken);
}

fn mechanic(app: &mut App) -> Option<Vec2> {
    let all = workers(app);
    all.iter().find(|it| it.0 == Worker::Mechanic).map(|it| it.1.xz())
}

/// Whether the model of the mechanic is there.
fn is_shown(app: &mut App) -> bool {
    let world = app.world_mut();
    let mut models = world.query_filtered::<(&Model, &ChildOf), With<Shown>>();
    let bodies: Vec<_> = models
        .iter(world)
        .filter(|(model, _)| **model == Model::Worker(Worker::Mechanic))
        .map(|(_, body)| body.parent())
        .collect();
    bodies.iter().any(|&body| world.entity(body).contains::<Going>())
}
