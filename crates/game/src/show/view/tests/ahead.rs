//! A road shows its ruts and holes before the player can see them.

use std::time::Instant;

use benskin_sim::{
    map::Area,
    quality::{Level, Platform, Quality},
    turbo,
};
use bevy::ecs::system::RunSystemOnce;

use super::{shape::camera_behind, *};
use crate::{
    ground::Stretch,
    mirror::Eye,
    quality::QualityChoice,
    view::{
        ahead::{Ahead, Reach, has_its_shape},
        dressing::Dressed,
    },
};

const FRAME: f32 = 1.0 / 64.0;
/// Without optimisation, and with other tests on the same cores, other threads need longer for the same work.
const PACE: f32 = if cfg!(debug_assertions) { 2.0 } else { 1.0 };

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

/// The street on this tier of a computer, once everything near the start is there.
fn street_on(tier: Quality) -> (App, Reach) {
    let mut app = dressed_street();
    let choice = QualityChoice { tier, platform: Platform::Computer };
    let reach = Reach::of(choice.level());
    app.insert_resource(choice);
    let start = Instant::now();
    app.update();
    while bare(&mut app, reach) > 0 || is_shaping(&mut app) {
        assert!(start.elapsed() < Duration::from_secs(60), "the roads never come");
        std::thread::sleep(Duration::from_millis(1));
        app.update();
    }
    (app, reach)
}

/// With the turbo, from the main street into the centre.
#[test]
fn no_road_changes_its_look_in_front_of_a_fast_bike() {
    for tier in [Quality::Low, Quality::High] {
        let (mut app, reach) = street_on(tier);
        let ways = [((0.0, -80.0), (0.0, -150.0)), ((0.0, -150.0), (90.0, -150.0))];
        for (from, to) in ways.map(|(from, to)| (Vec2::from(from), Vec2::from(to))) {
            let step = (to - from).normalize() * turbo::TOP_SPEED * FRAME;
            for number in 0..(from.distance(to) / step.length()) as u16 {
                let frame = Instant::now();
                let at = from + step * f32::from(number);
                let height = app.world().resource::<Shape>().0.height(at.x, at.y) + 0.6;
                let world = app.world_mut();
                let mut bikes = world.query_filtered::<&mut Transform, With<Bike>>();
                bikes.single_mut(world).unwrap().translation = at.extend(height).xzy();
                app.update();
                assert_eq!(bare(&mut app, reach), 0, "{tier:?}: a road without its look at {at}");
                std::thread::sleep(
                    Duration::from_secs_f32(FRAME * PACE).saturating_sub(frame.elapsed()),
                );
            }
        }
    }
}

#[test]
fn a_better_level_shows_ruts_and_holes_from_further_away() {
    let reach = Level::ALL.map(|level| Reach::of(level).shape);
    assert!(reach.is_sorted(), "{reach:?}");
    assert!(reach[2] > MIDDLE && reach[4] >= 200.0, "{reach:?}");
}

/// The meshes with the shape take the place of the far look, and leave it to the pieces.
#[test]
fn the_roads_ahead_cover_the_ground_once() {
    let (mut app, _) = street_on(Quality::High);
    let size = |areas: &[Area]| areas.iter().map(|it| it.size().0 * it.size().1).sum::<f32>();
    let map = &app.world().resource::<Town>().0;
    // The main street is also in the area of the centre, and `banks_view.rs` shows what the water cuts.
    let whole = size(&map.ground) - 60.0 * 400.0 - size(map.waters.squares());
    for (x, z) in [PLACES[0], PLACES[4], PLACES[16]] {
        go_to(&mut app, x, z);
        for _ in 0..200 {
            std::thread::sleep(Duration::from_millis(5));
            app.update();
        }
        let camera = camera_behind(x, z);
        let ground = drawn_ground(&mut app);
        let shown = ground.iter().filter(|look| is_shown(look, camera));
        let from_above =
            |it: &Triangle3d| it.area() * it.normal().map_or(0.0, |normal| normal.y.max(0.0));
        let area: f32 = shown.map(|(.., mesh)| mesh.iter().map(from_above).sum::<f32>()).sum();
        assert!((area - whole).abs() < 30.0, "{area} of {whole} square metres at {x}, {z}");
    }
}
