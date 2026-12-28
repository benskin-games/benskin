//! A road shows its ruts and holes before the player can see them.

use std::{collections::HashMap, time::Instant};

use benskin_sim::{
    map::Area,
    quality::{Level, Platform, Quality},
    turbo,
};
use bevy::ecs::system::RunSystemOnce;

use super::{shape::camera_behind, *};
use crate::{
    ground::{self, Stretch},
    mirror::Eye,
    quality::QualityChoice,
    view::{
        ahead::{Ahead, LooksAhead, Reach, has_its_shape, is_dressed},
        dressing::Dressed,
        ground_mesh::shaped_mesh,
        joined::{Distant, Outlines},
    },
};

const FRAME: f32 = 1.0 / 64.0;
/// How long another thread may take for the mesh of one road.
const FOR_ONE_ROAD: Duration = Duration::from_secs(1);
/// Without optimisation, the same work takes longer.
const PACE: u32 = if cfg!(debug_assertions) { 2 } else { 1 };

/// How many stretches near the camera are still without their ruts and holes.
fn bare(app: &mut App, reach: Reach) -> usize {
    let count = move |stretches: Query<(&Stretch, Option<&Ahead>)>,
                      dressed: Query<(), With<Dressed>>,
                      camera: Single<&Transform, Eye>| {
        let Vec3 { x, z, .. } = camera.translation;
        let near = stretches.iter().filter(|(it, _)| it.area().distance(x, z) < reach.shape);
        near.filter(|(it, ahead)| !has_its_shape(it, *ahead, &dressed)).count()
    };
    app.world_mut().run_system_once(count).unwrap()
}

/// Whether other threads still make the next roads. A ride starts long after that.
fn is_shaping(app: &mut App) -> bool {
    let mut ahead = app.world_mut().query::<&Ahead>();
    ahead.iter(app.world()).any(|it| matches!(it, Ahead::Shaping(_)))
}

/// Waits for the roads that another thread has had for longer than one may take: all tests share its
/// threads, so a road can wait there for the work of another test. A ride never does.
fn finish_the_late_ones(app: &mut App, since: &mut HashMap<Entity, u16>, frame: u16) {
    let start = Instant::now();
    loop {
        let mut ahead = app.world_mut().query::<(Entity, &Ahead)>();
        let is_late = ahead.iter(app.world()).any(|(entity, it)| {
            let Ahead::Shaping(work) = it else { return false };
            let age = frame - *since.entry(entity).or_insert(frame);
            f32::from(age) * FRAME > FOR_ONE_ROAD.as_secs_f32() && !work.is_ready()
        });
        if !is_late {
            return;
        }
        assert!(start.elapsed() < Duration::from_secs(60), "a road never comes");
        std::thread::sleep(Duration::from_millis(1));
    }
}

/// The street on this tier of a computer, once everything near the start is there.
fn street_on(tier: Quality) -> (App, Reach) {
    let mut app = dressed_street();
    let choice = QualityChoice { tier, platform: Platform::Computer };
    let reach = Reach::of(choice.level());
    app.insert_resource(choice);
    settle(&mut app, reach);
    (app, reach)
}

/// Until everything near the camera is there.
fn settle(app: &mut App, reach: Reach) {
    let start = Instant::now();
    app.update();
    while bare(app, reach) > 0 || is_shaping(app) {
        assert!(start.elapsed() < Duration::from_secs(60), "the roads never come");
        std::thread::sleep(Duration::from_millis(1));
        app.update();
    }
}

pub(super) fn put_the_bike(app: &mut App, at: Vec2) {
    let height = app.world().resource::<Shape>().0.height(at.x, at.y) + 0.6;
    let world = app.world_mut();
    let mut bikes = world.query_filtered::<&mut Transform, With<Bike>>();
    bikes.single_mut(world).unwrap().translation = at.extend(height).xzy();
}

/// With the turbo, from the main street into the centre.
#[test]
fn no_road_changes_its_look_in_front_of_a_fast_bike() {
    for tier in [Quality::Low, Quality::High] {
        let (mut app, reach) = street_on(tier);
        let ways = [((0.0, -80.0), (0.0, -150.0)), ((0.0, -150.0), (90.0, -150.0))];
        // No ride jumps to its start, so the roads there have time.
        for _ in 0..64 {
            put_the_bike(&mut app, Vec2::from(ways[0].0));
            app.update();
        }
        settle(&mut app, reach);
        for (from, to) in ways.map(|(from, to)| (Vec2::from(from), Vec2::from(to))) {
            let step = (to - from).normalize() * turbo::TOP_SPEED * FRAME;
            let mut since = HashMap::new();
            for number in 0..(from.distance(to) / step.length()) as u16 {
                let frame = Instant::now();
                let at = from + step * f32::from(number);
                put_the_bike(&mut app, at);
                finish_the_late_ones(&mut app, &mut since, number);
                app.update();
                assert_eq!(bare(&mut app, reach), 0, "{tier:?}: a road without its look at {at}");
                std::thread::sleep(Duration::from_secs_f32(FRAME).saturating_sub(frame.elapsed()));
            }
        }
    }
}

#[test]
fn no_road_takes_longer_than_a_fast_ride_allows() {
    let app = dressed_street();
    let relief = &app.world().resource::<Shape>().0;
    let ground = ground::stretches(&app.world().resource::<Town>().0);
    let largest = ground.iter().max_by_key(|it| it.pieces.len()).unwrap();
    let time = |_| {
        let start = Instant::now();
        let area = largest.area();
        shaped_mesh(&relief.within(&area), &largest.pieces, area.middle());
        start.elapsed()
    };
    // Other tests can slow one try down.
    let fastest = (0..3).map(time).min().unwrap();
    println!("{fastest:?}");
    assert!(fastest < FOR_ONE_ROAD * PACE, "{fastest:?}");
}

#[test]
fn a_better_level_shows_ruts_and_holes_from_further_away() {
    let reach = Level::ALL.map(|level| Reach::of(level).shape);
    assert!(reach.is_sorted(), "{reach:?}");
    assert!(reach[2] > MIDDLE && reach[4] >= 200.0, "{reach:?}");
}

/// Other threads can finish the pieces of a road before its mesh.
#[test]
fn a_late_road_never_shows_above_its_pieces() {
    let (mut app, _) = street_on(Quality::Low);
    let forget = |mut commands: Commands, stretches: Query<(Entity, &Ahead)>| {
        for (stretch, ahead) in &stretches {
            if let Ahead::Shaped(look) = ahead {
                commands.entity(*look).despawn();
            }
            commands.entity(stretch).remove::<Ahead>();
        }
    };
    app.world_mut().run_system_once(forget).unwrap();
    let count = |stretches: Query<(&Stretch, &Ahead)>,
                 dressed: Query<(), With<Dressed>>,
                 looks: Query<&Visibility, With<LooksAhead>>| {
        let late = stretches.iter().filter_map(|(it, ahead)| {
            let Ahead::Shaped(look) = ahead else { return None };
            is_dressed(it, &dressed).then(|| looks.get(*look).copied())
        });
        let (hidden, shown): (Vec<_>, Vec<_>) = late.partition(|it| *it == Ok(Visibility::Hidden));
        (hidden.len(), shown.len())
    };
    let start = Instant::now();
    let mut late = 0;
    while late == 0 || is_shaping(&mut app) {
        assert!(start.elapsed() < Duration::from_secs(60), "the roads never come");
        std::thread::sleep(Duration::from_millis(1));
        app.update();
        let (hidden, shown) = app.world_mut().run_system_once(count).unwrap();
        assert_eq!(shown, 0, "a road shows above its pieces");
        late = hidden;
    }
}

/// The meshes with the shape take the place of the far look, and leave it to the pieces.
#[test]
fn the_roads_ahead_cover_the_ground_once() {
    for tier in [Quality::Low, Quality::High] {
        cover_the_ground_once(tier);
    }
}

fn cover_the_ground_once(tier: Quality) {
    let (mut app, _) = street_on(tier);
    let size = |areas: &[Area]| areas.iter().map(|it| it.size().0 * it.size().1).sum::<f32>();
    let map = &app.world().resource::<Town>().0;
    // The main street is also in the area of the centre, and `banks_view.rs` shows what the water cuts.
    let whole = size(&map.ground) - size(map.waters.squares());
    let mut joined = 0;
    for (x, z) in [PLACES[0], PLACES[4], PLACES[16]] {
        go_to(&mut app, x, z);
        for _ in 0..200 {
            std::thread::sleep(Duration::from_millis(5));
            app.update();
        }
        let start = Instant::now();
        let world = app.world_mut();
        let mut distant = world.query::<&Distant>();
        // All tests share a few threads, so this mesh can take a while.
        while distant.iter(app.world()).count() == 0 {
            assert!(start.elapsed() < Duration::from_secs(60), "the far parts are never one mesh");
            std::thread::sleep(Duration::from_millis(5));
            app.update();
        }
        let world = app.world_mut();
        joined += world.query::<&Outlines>().iter(world).count();
        let camera = camera_behind(x, z);
        let ground = drawn_ground(&mut app);
        let shown = ground.iter().filter(|look| is_shown(look, camera));
        let from_above =
            |it: &Triangle3d| it.area() * it.normal().map_or(0.0, |normal| normal.y.max(0.0));
        let area: f32 = shown.map(|(.., mesh)| mesh.iter().map(from_above).sum::<f32>()).sum();
        assert!(
            (area - whole).abs() < 30.0,
            "{tier:?}: {area} of {whole} square metres at {x}, {z}"
        );
    }
    // On high, and beside the main street, every piece shows more than its far look.
    assert_eq!(joined > 0, tier == Quality::Low, "the far pieces are one mesh");
}
