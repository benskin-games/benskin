//! Looks at the models of the passengers: at the side of the street, on the bike and on the run.

use std::time::{Duration, Instant};

use avian3d::prelude::TransformInterpolation;
use benskin::{
    SimulationPlugin,
    bike::{Bike, Controls},
    bike_motion::BikeMotionPlugin,
    bike_view::BikeViewPlugin,
    client::{Client, Passenger},
    driver_view::DriverViewPlugin,
    ground::Shape,
    passenger_view::{PassengerViewPlugin, Sits},
    quality::QualityChoice,
    riders::{RidersPlugin, Traffic, Waving},
    riders_view::RidersViewPlugin,
    rides::Travels,
    runaway::{Flees, Runner},
    runaway_view::RunawayViewPlugin,
    view::ViewPlugin,
    walking::{Model, Shown, StandIn, WalkingPlugin},
    way_home::{GotOff, WalksHome},
};
use benskin_sim::{
    quality::{Platform, Quality},
    relief::Relief,
};
use bevy::{
    ecs::query::QueryFilter,
    log::LogPlugin,
    prelude::*,
    render::{RenderPlugin, settings::WgpuSettings},
    time::TimeUpdateStrategy,
    winit::WinitPlugin,
};

const LONGEST_LOAD: Duration = Duration::from_secs(60);
const STAY: Controls = Controls { throttle: 0.0, steer: 0.0 };
const HEAD: &str = "mixamorig:Head";
const HIPS: &str = "mixamorig:Hips";

/// What the player holds: the reader of the keys writes over `Controls`.
#[derive(Resource)]
struct Held(Controls);

/// Flat ground, two people who wait and no other rider, but no window and no graphics card.
fn game(asset_folder: &str) -> App {
    let mut app = App::new();
    app.add_plugins((
        DefaultPlugins
            .set(AssetPlugin { file_path: asset_folder.into(), ..default() })
            .set(RenderPlugin {
                render_creation: WgpuSettings { backends: None, ..default() }.into(),
                ..default()
            })
            .disable::<WinitPlugin>()
            .disable::<LogPlugin>(),
        SimulationPlugin,
        ViewPlugin,
        BikeViewPlugin,
        BikeMotionPlugin,
        DriverViewPlugin,
        RidersPlugin,
        RidersViewPlugin,
        RunawayViewPlugin,
        WalkingPlugin,
        PassengerViewPlugin,
    ))
    .insert_resource(Traffic { clients: 2, ..Traffic::EMPTY })
    .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(16)))
    .insert_resource(Shape(Relief::flat()))
    .insert_resource(Held(STAY))
    .add_systems(FixedPreUpdate, |held: Res<Held>, mut asked: ResMut<Controls>| {
        *asked = held.0;
    });
    app.finish();
    app.cleanup();
    app
}

fn count<F: QueryFilter>(app: &mut App) -> usize {
    app.world_mut().query_filtered::<(), F>().iter(app.world()).count()
}

/// The street also has three goats, whose models may come first.
fn passengers_shown(app: &mut App) -> usize {
    let mut shown = app.world_mut().query_filtered::<&Model, With<Shown>>();
    shown.iter(app.world()).filter(|model| matches!(model, Model::Passenger(_))).count()
}

/// The game once the client and the two people who wait have their model.
fn loaded() -> App {
    let mut app = game("assets");
    let start = Instant::now();
    while passengers_shown(&mut app) < 3 {
        assert!(start.elapsed() < LONGEST_LOAD, "a model never came");
        app.update();
    }
    hold(&mut app, STAY, 30);
    app
}

fn hold(app: &mut App, controls: Controls, frames: u32) {
    app.insert_resource(Held(controls));
    for _ in 0..frames {
        app.update();
    }
}

fn one<F: QueryFilter>(app: &mut App) -> Option<Entity> {
    app.world_mut().query_filtered::<Entity, F>().iter(app.world()).next()
}

/// Where a part of someone's model is, from a body that both belong to.
fn part(app: &mut App, whose: Entity, name: &str, from: Entity) -> Option<Vec3> {
    let world = app.world_mut();
    let mut children = world.query::<&Children>();
    let mut parts = world.query::<(&Name, &GlobalTransform)>();
    let place = children
        .query(world)
        .iter_descendants(whose)
        .filter_map(|part| parts.get(world, part).ok())
        .find(|(it, _)| it.as_str() == name)
        .map(|(_, place)| place.translation())?;
    let from = world.get::<GlobalTransform>(from)?;
    Some(from.affine().inverse().transform_point3(place))
}

/// Where a part of the client on the bike is, from the middle of the bike.
fn of_the_client(app: &mut App, name: &str) -> Option<Vec3> {
    let (client, bike) = (one::<With<Client>>(app)?, one::<With<Bike>>(app)?);
    part(app, client, name, bike)
}

/// The first client now plans to flee.
fn make_them_flee(app: &mut App) -> Option<()> {
    let client = one::<With<Client>>(app)?;
    app.world_mut().entity_mut(client).remove::<Travels>().insert(Flees::default());
    Some(())
}

/// Which way the model of someone on foot looks.
fn looks_to(app: &mut App, who: Entity) -> Option<Vec3> {
    let mut models = app.world_mut().query_filtered::<(&ChildOf, &Transform), With<Model>>();
    let mut models = models.iter(app.world());
    let (_, place) = models.find(|(body, _)| body.parent() == who)?;
    Some(place.rotation * Vec3::Z)
}

/// How many of those who wait, run or walk home show their box.
fn plain_shapes(app: &mut App) -> usize {
    let world = app.world_mut();
    let mut people =
        world.query_filtered::<(), Or<(With<Waving>, With<Runner>, With<WalksHome>)>>();
    let mut looks = world.query_filtered::<(&Visibility, &ChildOf), With<StandIn>>();
    looks
        .iter(world)
        .filter(|(look, _)| **look != Visibility::Hidden)
        .filter(|(_, body)| people.get(world, body.parent()).is_ok())
        .count()
}

/// Another level loads other files. While a model changes to its new file, its look stays as it was.
fn wait_for_boxes(app: &mut App, expected: usize) {
    let start = Instant::now();
    while plain_shapes(app) != expected {
        assert!(start.elapsed() < LONGEST_LOAD, "{} boxes show", plain_shapes(app));
        app.update();
    }
}

fn on_a_phone(tier: Quality) -> QualityChoice {
    QualityChoice { tier, platform: Platform::Phone }
}

#[test]
fn the_client_sits_behind_the_driver_in_place_of_the_box() {
    let mut app = loaded();
    assert_eq!(count::<(With<Client>, With<Mesh3d>)>(&mut app), 0);
    let hips = of_the_client(&mut app, HIPS).unwrap();
    // Around the ground: the middle of the bike is half its height above.
    let above = hips.y + benskin::bike::SIZE.y / 2.0;
    assert!((0.85..1.0).contains(&above), "the hips are {above} m above the ground");
    assert!((0.5..0.8).contains(&hips.z) && hips.x.abs() < 0.1, "the hips are at {hips}");
    // Whoever looks ahead has their eyes in front of the middle of the head.
    let head = of_the_client(&mut app, HEAD).unwrap();
    let nose = of_the_client(&mut app, "mixamorig:LeftToeBase").unwrap();
    let heel = of_the_client(&mut app, "mixamorig:LeftFoot").unwrap();
    assert!(head.y > hips.y + 0.4 && nose.z < heel.z, "head {head}, toes {nose}, heel {heel}");
}

#[test]
fn the_brakes_throw_the_client_forward_and_not_off_the_seat() {
    let mut app = loaded();
    hold(&mut app, Controls { throttle: 1.0, steer: 0.0 }, 200);
    let before = of_the_client(&mut app, HEAD).unwrap();
    let (mut most, mut slid): (f32, f32) = (0.0, 0.0);
    for _ in 0..40 {
        hold(&mut app, Controls { throttle: -1.0, steer: 0.0 }, 2);
        most = most.max(before.z - of_the_client(&mut app, HEAD).unwrap().z);
        slid = slid.max((of_the_client(&mut app, HIPS).unwrap().z - 0.65).abs());
    }
    assert!(most > 0.05, "the head only went {most} m forward");
    assert!(slid < 0.12, "the hips went {slid} m along the seat");
}

#[test]
fn a_client_who_flees_leans_out_on_the_seat_then_runs_away() {
    let mut app = loaded();
    make_them_flee(&mut app).unwrap();
    let aside = |app: &mut App, name| of_the_client(app, name).unwrap().x;
    let mut clue = None;
    for _ in 0..3_000 {
        hold(&mut app, Controls { throttle: 0.4, steer: 0.0 }, 1);
        clue = app.world_mut().query::<&Flees>().iter(app.world()).find_map(Flees::clue);
        if clue.is_some() {
            break;
        }
    }
    let to_the_left = clue.unwrap() == benskin::runaway::Side::Left;
    hold(&mut app, Controls { throttle: 0.4, steer: 0.0 }, 3);
    let head = aside(&mut app, HEAD);
    assert!(head.abs() > 0.12 && (head < 0.0) == to_the_left, "the head is {head} m aside");
    let hips = aside(&mut app, HIPS);
    assert!(hips.abs() < 0.08, "the hips are {hips} m aside");

    // Whoever jumps off is the same person, and runs. One ride shows both, for it is long.
    for _ in 0..600 {
        hold(&mut app, Controls { throttle: -1.0, steer: 0.0 }, 1);
        if count::<With<Runner>>(&mut app) > 0 {
            break;
        }
    }
    hold(&mut app, STAY, 30);
    let runner = one::<With<Runner>>(&mut app).unwrap();
    assert_eq!(app.world().get::<Passenger>(runner), Some(&Passenger::LateStudent));
    assert_eq!(plain_shapes(&mut app), 0);
    // The runner itself never turns, so the way they go shows in its place.
    let way = |app: &App| app.world().get::<Transform>(runner).unwrap().translation;
    let turned = looks_to(&mut app, runner).unwrap();
    let before = way(&app);
    hold(&mut app, STAY, 5);
    let went = (way(&app) - before).normalize();
    assert!(turned.dot(went) > 0.9, "looks to {turned} and goes to {went}");
}

#[test]
fn whoever_got_off_walks_away_as_the_same_person() {
    let mut app = loaded();
    let client = one::<With<Client>>(&mut app).unwrap();
    app.world_mut().despawn(client);
    let who = Some(Passenger::LateStudent);
    app.world_mut().write_message(GotOff { client, who, to: None });
    hold(&mut app, STAY, 60);
    let walker = one::<With<WalksHome>>(&mut app).unwrap();
    assert_eq!(app.world().get::<Passenger>(walker), who.as_ref());
    assert_eq!(plain_shapes(&mut app), 0);
    let way = |app: &App| app.world().get::<Transform>(walker).unwrap().translation;
    let before = way(&app);
    hold(&mut app, STAY, 5);
    let went = (way(&app) - before).normalize();
    let looks = looks_to(&mut app, walker).unwrap();
    assert!(looks.dot(went) > 0.9, "looks to {looks} and goes to {went}");
}

#[test]
fn two_different_people_wait_with_a_hand_above_the_head() {
    let mut app = loaded();
    let world = app.world_mut();
    let mut waiting = world.query_filtered::<(Entity, &Passenger), With<Waving>>();
    let waiting: Vec<_> = waiting.iter(world).map(|(entity, &who)| (entity, who)).collect();
    assert_eq!(waiting.len(), 2);
    assert_ne!(waiting[0].1, waiting[1].1);
    assert_eq!(plain_shapes(&mut app), 0);
    for (person, who) in waiting {
        let above = |app: &mut App, name| part(app, person, name, person).unwrap().y;
        let (hand, head) = (above(&mut app, "mixamorig:RightHand"), above(&mut app, HEAD));
        assert!(hand > head, "{who:?} has the hand at {hand} m and the head at {head} m");
        let foot = above(&mut app, "mixamorig:LeftFoot") + benskin::client::SIZE.y / 2.0;
        assert!((0.0..0.2).contains(&foot), "{who:?} has a foot {foot} m above the ground");
    }
}

#[test]
fn whoever_gets_on_is_the_one_who_waited() {
    let mut app = loaded();
    let client = one::<With<Client>>(&mut app).unwrap();
    app.world_mut().despawn(client);
    let bike = one::<With<Bike>>(&mut app).unwrap();
    // One of the two is a stranger, who talks first and gets on later. Their order in the world
    // depends on whose model came first.
    let world = app.world_mut();
    let mut waiting = world.query_filtered::<(Entity, &Passenger), With<Waving>>();
    let known = waiting.iter(world).find(|(_, who)| !who.is_stranger());
    let waving = known.map(|(entity, _)| entity).unwrap();
    let who = *app.world().get::<Passenger>(waving).unwrap();
    let there = app.world().get::<Transform>(waving).unwrap().translation;
    // The smoothing may take it back to where the physics left it.
    let mut bike = app.world_mut().entity_mut(bike);
    bike.remove_with_requires::<TransformInterpolation>();
    let mut place = bike.get_mut::<Transform>().unwrap();
    place.translation.x = there.x + 1.0;
    place.translation.z = there.z;
    hold(&mut app, STAY, 10);
    let client = one::<With<Client>>(&mut app).unwrap();
    assert_eq!(app.world().get::<Passenger>(client), Some(&who));
    // The model is loaded, so no box shows before it.
    assert_eq!(count::<(With<Client>, With<Mesh3d>)>(&mut app), 0);
    assert!(of_the_client(&mut app, HIPS).is_some());
}

/// Both wait more than 15 m away from the start.
#[test]
fn the_lowest_tier_draws_whoever_waits_far_away_as_a_box() {
    let mut app = loaded();
    app.insert_resource(on_a_phone(Quality::Low));
    wait_for_boxes(&mut app, 2);
    app.insert_resource(on_a_phone(Quality::Medium));
    wait_for_boxes(&mut app, 0);
}

#[test]
fn without_the_files_the_boxes_stay() {
    let mut app = game("no-such-folder");
    hold(&mut app, STAY, 120);
    assert_eq!(count::<(With<Client>, With<Mesh3d>)>(&mut app), 1);
    assert_eq!(count::<With<Sits>>(&mut app), 0);
    assert_eq!(plain_shapes(&mut app), 2);
}
