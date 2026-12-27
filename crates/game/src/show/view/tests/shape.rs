//! The shape and the triangles of the ground.

use bevy::ecs::system::RunSystemOnce;

use super::{
    super::{dressing::HILL_NEAR, joined::Outlines},
    *,
};

#[test]
fn the_player_sees_the_ground_that_the_bike_rides_on() {
    // On a hill, one large triangle takes the place of many small ones.
    let hills = benskin_sim::relief::Relief::of(&street::map()).smooth();
    let mut app = dressed_street();
    let mut compared = 0;
    for (x, z) in PLACES {
        go_to(&mut app, x, z);
        let world = app.world_mut();
        let mut pieces = world.query::<(&Collider, &Mesh3d, &Ground)>();
        let meshes = world.resource::<Assets<Mesh>>();
        for (collider, mesh, ground) in pieces.iter(world) {
            let seen = triangles(meshes.get(&mesh.0).unwrap());
            // The hanging edges are the only triangles that do not face up. Beside the road,
            // the player sees less detail.
            let on_the_road = |at: Vec3| match ground.0.road {
                Road::Across => at.z.abs() < 4.0,
                Road::Along => at.x.abs() < 4.0,
                Road::Main { .. } | Road::Crossing => true,
            };
            let top = seen.iter().filter(|it| it.normal().unwrap().y > 0.5);
            for triangle in top.filter(|it| on_the_road(it.centroid())).step_by(37) {
                let at = triangle.centroid();
                let from = at + Vec3::Y;
                let hit =
                    collider.cast_ray(Vec3::ZERO, Quat::IDENTITY, from, Vec3::NEG_Y, 2.0, true);
                let height = from.y - hit.unwrap().0;
                let is_hilly = hills.is_hilly(&ground.0.area());
                let most = if is_hilly { 1e-2 } else { 1e-3 };
                assert!((height - at.y).abs() < most, "{height} is not {} at {at}", at.y);
                compared += 1;
            }
        }
    }
    assert!(compared > 10_000, "only {compared} triangles compared");
}

#[test]
fn the_street_stays_inside_the_triangle_budget() {
    const BUDGET: usize = 90_000;
    let mut app = dressed_street();
    let mut worst = 0;
    for (x, z) in PLACES {
        go_to(&mut app, x, z);
        let everything = drawn(&mut app, Which::All);
        assert!(everything.iter().any(|(_, range, _)| range.is_none()), "only the ground");
        let most = cameras_around(x, z).map(|camera| {
            let shown = everything.iter().filter(|look| is_shown(look, camera));
            shown.map(|(.., mesh)| mesh.len()).sum::<usize>()
        });
        worst = worst.max(most.max().unwrap());
    }
    println!("{worst} triangles all around");
    assert!((1..=BUDGET).contains(&worst), "{worst} triangles");
}

/// The first camera, from the middle of the bike.
const CAMERA_OFFSET: Vec3 = Vec3::new(0.0, 4.0, 8.0);

#[test]
fn the_first_camera_is_where_the_street_was_drawn_for() {
    let shot = CameraMode::default().shot();
    assert!((shot.target() + shot.arm(0.0, Vec2::ZERO)).distance(CAMERA_OFFSET) < 1e-4);
}

/// Where the camera can be while the bike is around `x`, `z`.
fn cameras_around(x: f32, z: f32) -> impl Iterator<Item = Vec3> {
    (-14..=14i16).flat_map(move |back| {
        [-10.0, -4.0, 0.0, 4.0, 10.0]
            .map(|aside| Vec3::new(x + aside, CAMERA_OFFSET.y, z + f32::from(back)))
    })
}

/// Where the camera is when the bike stands at `x`, `z` and heads along the street.
pub(super) fn camera_behind(x: f32, z: f32) -> Vec3 {
    Vec3::new(x, 0.0, z) + CAMERA_OFFSET
}

/// The most triangles around any of the places, and where the camera is.
fn most_around(which: Which) -> (usize, Vec3) {
    most_around_these(&mut dressed_street(), &PLACES, which)
}

/// The same for these places of the map of this game.
fn most_around_these(app: &mut App, places: &[(f32, f32)], which: Which) -> (usize, Vec3) {
    let mut worst = (0, 0, Vec3::ZERO);
    for &(x, z) in places {
        go_to(app, x, z);
        let looks = drawn(app, which);
        for camera in cameras_around(x, z) {
            let shown = looks.iter().filter(|look| is_shown(look, camera));
            let (most, meshes) =
                shown.fold((0, 0), |(all, meshes), (.., mesh)| (all + mesh.len(), meshes + 1));
            if most > worst.0 {
                worst = (most, meshes, camera);
            }
        }
    }
    let (most, meshes, camera) = worst;
    println!("{which:?} alone: {most} triangles all around, in {meshes} meshes, at {camera}");
    (most, camera)
}

#[test]
fn the_ground_takes_a_quarter_of_the_triangle_budget() {
    const LIMIT: usize = 24_000;
    let (most, camera) = most_around(Which::Ground);
    assert!((1..=LIMIT).contains(&most), "{most} triangles at {camera}");
}

#[test]
fn rivers_and_sea_stay_inside_their_triangle_budget() {
    const LIMIT: usize = 10_000;
    let (most, camera) = most_around(Which::BanksAndWater);
    assert!((1..=LIMIT).contains(&most), "{most} triangles at {camera}");
}

/// Along the path beside the lake, and on the bridge of the first road.
#[test]
fn a_lake_stays_inside_the_triangle_budget_of_rivers() {
    const LIMIT: usize = 10_000;
    const LAKE: [(f32, f32); 13] = [
        (-70.0, 893.0),
        (-150.0, 862.0),
        (-240.0, 848.0),
        (-310.0, 862.0),
        (-370.0, 905.0),
        (-440.0, 875.0),
        (-510.0, 918.0),
        (-560.0, 935.0),
        (-600.0, 950.0),
        (-640.0, 925.0),
        (-680.0, 900.0),
        (-720.0, 855.0),
        (-815.0, 810.0),
    ];
    let mut app = dressed_street_of(Region::FirstRoad, MORNING);
    let (most, camera) = most_around_these(&mut app, &LAKE, Which::BanksAndWater);
    assert!((1..=LIMIT).contains(&most), "{most} triangles at {camera}");
    let (most, camera) = most_around_these(&mut app, &LAKE, Which::Ground);
    assert!((1..=24_000).contains(&most), "{most} triangles of ground at {camera}");
}

#[test]
fn the_bike_rides_on_more_detail_than_the_player_sees() {
    let mut app = dressed_street();
    let world = app.world_mut();
    let mut pieces = world.query::<(&Collider, &Ground)>();
    for (collider, ground) in pieces.iter(world) {
        let triangles = collider.shape().as_trimesh().unwrap().indices().len();
        match ground.0.road {
            Road::Main { left: false, right: false } => {
                assert_eq!(triangles, 8_960, "cells of 25 cm on the road");
            }
            Road::Main { .. } => assert!(triangles > 8_960, "a street needs more cells"),
            _ => assert_eq!(triangles, 3_200, "cells of 50 cm on the other streets"),
        }
    }
}

#[test]
fn every_camera_sees_the_whole_street_once() {
    let mut app = dressed_street();
    let from_above = |mesh: &[Triangle3d]| -> f32 {
        mesh.iter().map(|it| it.area() * it.normal().unwrap().y.max(0.0)).sum()
    };
    let map = &app.world().resource::<Town>().0;
    let size = |areas: &[Area]| -> f32 { areas.iter().map(|it| it.size().0 * it.size().1).sum() };
    // The main street is also in the area of the centre, and the banks have a look of their own.
    let whole = size(&map.ground) - size(map.waters.squares());
    for (x, z) in PLACES {
        go_to(&mut app, x, z);
        let ground: Vec<_> = drawn_ground(&mut app)
            .into_iter()
            .map(|look| {
                let area = from_above(&look.2);
                (look, area)
            })
            .collect();
        for camera in cameras_around(x, z) {
            let shown = ground.iter().filter(|(look, _)| is_shown(look, camera));
            let area: f32 = shown.map(|(_, area)| area).sum();
            assert!((area - whole).abs() < 20.0, "{area} of {whole} square metres at {camera}");
        }
    }
}

/// The hanging edge hides the gap between two meshes, seen from inside or outside.
#[test]
fn an_edge_hides_the_gap_around_each_mesh_of_the_ground() {
    let mut app = dressed_street();
    let relief = app.world().resource::<Shape>().0.clone();
    // By the distance up to which the camera sees the mesh.
    let mut off = [NEAR, MIDDLE, OUT_OF_SIGHT].map(|until| (until, 0.0f32));
    for (place, range, mesh) in drawn_ground(&mut app) {
        // The far looks and the yards on level ground have no range. Yards on a hill have an edge of their own.
        let Some(range) = range else { continue };
        if [range.start_margin.start, range.end_margin.end].contains(&HILL_NEAR) {
            continue;
        }
        let (top, edge): (Vec<&Triangle3d>, Vec<&Triangle3d>) =
            mesh.iter().partition(|it| it.normal().unwrap().y > 0.5);
        let corners: Vec<Vec3> = top.iter().flat_map(|it| it.vertices).collect();
        let low = corners.iter().copied().reduce(Vec3::min).unwrap();
        let high = corners.iter().copied().reduce(Vec3::max).unwrap();
        let outwards =
            |it: &&Triangle3d| it.normal().unwrap().dot(it.centroid() - (low + high) / 2.0) > 0.0;
        assert!(edge.iter().all(outwards), "an edge faces inwards");
        let around = 2.0 * (high.x - low.x + high.z - low.z);
        let hanging: f32 = edge.iter().map(|it| it.area()).sum();
        assert!((hanging / (around * SKIRT) - 1.0).abs() < 0.01, "{hanging} m² for {around} m");

        // How far each border is from the real height, halfway between two corners.
        for (along, across, end) in [(2, 0, low), (2, 0, high), (0, 2, low), (0, 2, high)] {
            let on_border = |at: &&Vec3| (at[across] - end[across]).abs() < 1e-3;
            let mut border: Vec<Vec3> = corners.iter().filter(on_border).copied().collect();
            border.sort_by(|one, other| one[along].total_cmp(&other[along]));
            let detail = off.iter_mut().find(|(until, _)| *until == range.end_margin.end);
            let widest = &mut detail.unwrap().1;
            for pair in border.windows(2) {
                let middle = pair[0].midpoint(pair[1]) + place;
                *widest = widest.max((middle.y - relief.height(middle.x, middle.z)).abs());
            }
        }
    }
    println!("borders off by up to {off:?}");
    let [near, middle, far] = off.map(|(_, widest)| widest);
    let gap = (near + near).max(near + middle).max(middle + far);
    assert!(gap < SKIRT, "two meshes can be {gap} m apart");
}

/// Otherwise the bike would seem to float or to sink.
#[test]
fn the_ground_around_the_bike_looks_as_high_as_it_is() {
    const AROUND: f32 = 2.0;
    let mut app = dressed_street();
    let map = app.world().resource::<Town>().0.clone();
    let mut widest: f32 = 0.0;
    for (x, z) in PLACES {
        go_to(&mut app, x, z);
        app.world_mut().run_system_once(take_the_outlines_apart).unwrap();
        let ground = drawn_ground(&mut app);
        let world = app.world_mut();
        let mut pieces =
            world.query_filtered::<(&Transform, &Collider), Or<(With<Ground>, With<Yards>)>>();
        let pieces: Vec<_> = pieces.iter(world).collect();
        let height = |at: Vec3| {
            let from = at + Vec3::Y;
            pieces.iter().find_map(|(piece, collider)| {
                let (at, turned) = (piece.translation, piece.rotation);
                let hit = collider.cast_ray(at, turned, from, Vec3::NEG_Y, 2.0, true);
                hit.map(|(distance, _)| from.y - distance)
            })
        };
        let steps = (-3..=3i16).map(|step| f32::from(step) * 3.7);
        for (x, z) in steps.flat_map(|dz| [-9.0, 0.0, 4.0, 15.0].map(|dx| (x + dx, z + dz))) {
            if !map.has_ground(x, z) {
                continue;
            }
            let camera = camera_behind(x, z);
            let around: Vec<_> = ground
                .iter()
                .filter(|look| is_shown(look, camera))
                .flat_map(|(place, _, mesh)| {
                    mesh.iter().map(|it| it.vertices.map(|at| at + *place))
                })
                .filter(|corners| {
                    let low = corners.iter().copied().reduce(Vec3::min).unwrap();
                    let high = corners.iter().copied().reduce(Vec3::max).unwrap();
                    let at = Vec3::new(x, 0.0, z);
                    (low - at).xz().max_element() < AROUND
                        && (at - high).xz().max_element() < AROUND
                })
                .collect();
            for spot in 0..25i16 {
                let aside = Vec2::new(f32::from(spot % 5 - 2), f32::from(spot / 5 - 2)) * 0.49;
                let at = Vec3::new(x + aside.x * AROUND, 0.0, z + aside.y * AROUND);
                // The banks show the very triangles that the bike rides on: see `banks_view`.
                let is_bank = map.waters.squares().iter().any(|it| it.contains(at.x, at.z));
                if is_bank || !map.has_ground(at.x, at.z) {
                    continue;
                }
                let seen = around.iter().find_map(|corners| height_in(corners, at.xz())).unwrap();
                let real = height(at.with_y(seen)).unwrap();
                // The middle of the road shows the very triangles that the bike rides on.
                // The ruts of a street that leaves it lie across the triangles, which are wider there.
                let allowed = match at.x.abs() {
                    ..NEAR_ROAD => 0.001,
                    ..20.0 => 0.06,
                    _ => 0.13,
                };
                assert!((seen - real).abs() < allowed, "{seen} is not {real} at {at}");
                widest = widest.max((seen - real).abs());
            }
        }
    }
    println!("around the bike, the drawn ground is off by up to {widest} m");
}

/// This test looks from other places than the camera, and there other pieces are far away.
fn take_the_outlines_apart(
    mut commands: Commands,
    joined: Query<Entity, With<Outlines>>,
    mut pieces: Query<&mut Visibility, With<Ground>>,
) {
    joined.iter().for_each(|it| commands.entity(it).despawn());
    pieces.iter_mut().for_each(|mut it| *it = Visibility::Inherited);
}

/// Height of this triangle at `at`, if it lies above or below it.
fn height_in(corners: &[Vec3; 3], at: Vec2) -> Option<f32> {
    let [a, b, c] = corners.map(|corner| corner.xz());
    let whole = (b - a).perp_dot(c - a);
    if whole.abs() < 1e-6 {
        return None;
    }
    let shares = [(b - at).perp_dot(c - at), (c - at).perp_dot(a - at), (a - at).perp_dot(b - at)]
        .map(|share| share / whole);
    let inside = shares.iter().all(|share| *share > -1e-4);
    inside.then(|| shares.iter().zip(corners).map(|(share, corner)| share * corner.y).sum())
}
