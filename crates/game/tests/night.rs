//! Checks the sunset, the night and the lamps without a window.
//!
//! The model of the shading is the one of `light.rs`, with colours, and with the spot lights of
//! Bevy 0.20.1: `bevy_pbr/src/render/pbr_lighting.wesl`, `point_light` and `spot_light`.

use std::{
    f32::consts::PI,
    time::{Duration, Instant},
};

use benskin::{
    SimulationPlugin,
    bike::{self, Bike, Controls},
    bike_view::BikeViewPlugin,
    ground::Shape,
    hazard::Pothole,
    lamps::{Headlamp, StreetLamp, headlamp_share, street_lamp_share},
    light::{Light, LightSettings, TimeOfDay, light_at},
    street::{self, Bump},
    view::ViewPlugin,
};
use bevy::{
    camera::{Exposure, visibility::VisibilityRange},
    input::InputPlugin,
    light::NotShadowCaster,
    log::LogPlugin,
    mesh::VertexAttributeValues,
    prelude::*,
    render::{RenderPlugin, settings::WgpuSettings},
    time::TimeUpdateStrategy,
    winit::WinitPlugin,
};

const FRAME: Duration = Duration::from_millis(16);
/// See `light.rs`.
const SKY_SHARE: f32 = 0.452;
/// The colour of dust, `surface_color` in `view.rs`.
const DUST: Color = Color::srgb_u8(0xc9, 0x8b, 0x5e);

/// The share of the contrast of 13:00 that a pothole or a bump keeps under the sun or moon alone.
/// The lowest share is at 17:00, which is still the light of the day: the turn of the sun alone
/// takes the third pothole down to 0.876 riding out. No later hour takes a pothole more than two
/// hundredths below its own share at 17:00, which the test checks too.
const KEPT: f32 = 0.87;
/// Under the moon and the headlamp, the light side of a pothole is this many times the dark one.
const SIDES_APART: f32 = 1.5;
/// And their CIE lightness L* differs by this much. One unit is about the smallest difference that
/// an eye sees side by side. Five is five times that, for a small phone in motion.
const LIGHTNESS_APART: f32 = 5.0;
/// The part of a second that a rider takes to react, and a little more.
const REACTION: f32 = 1.5;

/// Every quarter of an hour from the end of the day to the end of work.
fn evening() -> impl Iterator<Item = TimeOfDay> {
    (68..=88u8).map(|quarter| TimeOfDay::new(f32::from(quarter) / 4.0))
}

fn every_minute() -> impl Iterator<Item = TimeOfDay> {
    (0..=24 * 60u16).map(|minute| TimeOfDay::new(f32::from(minute) / 60.0))
}

#[test]
fn the_light_changes_without_a_jump_all_day_and_night() {
    let minutes: Vec<_> = every_minute()
        .map(|time| (light_at(time), headlamp_share(time), street_lamp_share(time)))
        .collect();
    assert_eq!(minutes.len(), 1_441);
    for (minute, pair) in minutes.windows(2).enumerate() {
        let [(before, head, street), (after, next_head, next_street)] = [pair[0], pair[1]];
        assert!(before.to_sun.distance(after.to_sun) < 0.004, "the sun jumps at {minute}");
        assert!((after.illuminance - before.illuminance).abs() < 70.0, "lux at {minute}");
        assert!((after.sky_brightness - before.sky_brightness).abs() < 4.0, "sky at {minute}");
        for colour in [
            |light: Light| light.sky_color,
            |light: Light| light.sun_color,
            |light: Light| light.background,
        ] {
            let [one, other] = [before, after].map(|light| colour(light).to_linear().to_vec3());
            assert!(one.distance(other) < 0.035, "{one} then {other} at minute {minute}");
        }
        assert!((next_head - head).abs() < 0.06, "the headlamp jumps at {minute}");
        assert!((next_street - street).abs() < 0.06, "the lamps jump at {minute}");
        // The relief never vanishes: there is always a sun or a moon, above the horizon.
        assert!(after.illuminance >= 2_000.0 && after.to_sun.y > 0.42, "dark at {minute}");
        assert!((after.to_sun.length() - 1.0).abs() < 1e-4);
        // Right of and behind a rider who goes out, so never a change of side.
        assert!(after.to_sun.x > 0.0 && after.to_sun.z > 0.0, "{} at {minute}", after.to_sun);
    }
}

#[test]
fn the_sun_sinks_at_sunset_and_at_dawn_and_the_night_is_blue() {
    let height = |hours| light_at(TimeOfDay::new(hours)).to_sun.y.asin().to_degrees();
    for hours in [18.25, 5.75] {
        assert!((height(hours) - 25.0).abs() < 0.1, "{} at {hours} h", height(hours));
        let sun = light_at(TimeOfDay::new(hours)).sun_color.to_linear();
        assert!(sun.red > 2.0 * sun.blue, "{sun:?} is not warm");
    }
    for hours in [19.0, 22.0, 0.0, 5.0] {
        let light = light_at(TimeOfDay::new(hours));
        assert!((height(hours) - height(12.0)).abs() < 1e-3, "{} at {hours} h", height(hours));
        assert!(light.sun_color.to_linear().blue > light.sun_color.to_linear().red);
        assert_eq!(light.background, Color::srgb_u8(0x1b, 0x23, 0x40));
        let day = light_at(TimeOfDay::new(12.0));
        let bright =
            |colour: Color, strength: f32| luminance(colour.to_linear().to_vec3()) * strength;
        let moon =
            bright(light.sun_color, light.illuminance) / bright(day.sun_color, day.illuminance);
        let sky = bright(light.sky_color, light.sky_brightness)
            / bright(day.sky_color, day.sky_brightness);
        assert!((0.25..0.29).contains(&moon), "the moon is {moon} of the sun");
        assert!((0.27..0.31).contains(&sky), "the night sky is {sky} of the day sky");
    }
}

#[test]
fn by_day_the_light_is_as_it_was_and_the_lamps_are_off() {
    let day = |minute: u16| TimeOfDay::new(f32::from(minute) / 60.0);
    for time in (7 * 60..=17 * 60).map(day) {
        let light = light_at(time);
        let hours = time.hours();
        let turn = 45f32.lerp(30.0, (hours - 7.0) / 10.0).to_radians();
        let level = Vec2::new(18.0, 28.0).length();
        let wanted = Vec3::new(level * turn.sin(), 18.0, level * turn.cos()).normalize();
        assert_eq!(light.to_sun, wanted, "at {hours} h");
        assert_eq!((light.illuminance, light.sky_brightness), (4_900.0, 250.0));
        assert_eq!((light.sun_color, light.sky_color), (Color::WHITE, Color::WHITE));
        assert_eq!(light.background, Color::srgb_u8(0x9e, 0xc7, 0xe0));
        assert_eq!((headlamp_share(time), street_lamp_share(time)), (0.0, 0.0));
    }
}

fn street(time: f32) -> App {
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, AssetPlugin::default(), TransformPlugin, InputPlugin))
        .init_asset::<Mesh>()
        .init_asset::<StandardMaterial>()
        .add_plugins((SimulationPlugin, ViewPlugin))
        .insert_resource(TimeUpdateStrategy::ManualDuration(FRAME))
        .insert_resource(TimeOfDay::new(time));
    app.finish();
    app.cleanup();
    for _ in 0..3 {
        app.update();
    }
    app
}

/// A corner of the drawn ground: where it is, which way it seems to face, and its colour.
#[derive(Clone, Copy)]
struct Corner {
    at: Vec3,
    normal: Vec3,
    colour: Vec3,
}

/// A mesh of the ground: where it is, from how far the camera sees it, and its corners.
struct Drawn {
    place: Vec3,
    range: VisibilityRange,
    corners: Vec<Corner>,
}

fn ground(app: &mut App) -> Vec<Drawn> {
    let world = app.world_mut();
    let mut looks = world.query::<(&GlobalTransform, &Mesh3d, &VisibilityRange)>();
    let meshes = world.resource::<Assets<Mesh>>();
    looks
        .iter(world)
        .map(|(place, mesh, range)| {
            let Some(mesh) = meshes.get(&mesh.0) else { unreachable!("a mesh without asset") };
            let read = |id| mesh.attribute(id).and_then(|values| values.as_float3());
            let (Some(places), Some(normals), Some(VertexAttributeValues::Float32x4(colours))) = (
                read(Mesh::ATTRIBUTE_POSITION),
                read(Mesh::ATTRIBUTE_NORMAL),
                mesh.attribute(Mesh::ATTRIBUTE_COLOR),
            ) else {
                unreachable!("a mesh of the ground without places, normals or colours")
            };
            let place = place.translation();
            let corners = places
                .iter()
                .zip(normals)
                .zip(colours)
                .map(|((&at, &normal), &[red, green, blue, _])| Corner {
                    at: Vec3::from(at) + place,
                    normal: Vec3::from(normal),
                    colour: Vec3::new(red, green, blue),
                })
                .collect();
            Drawn { place, range: range.clone(), corners }
        })
        .collect()
}

/// The corners within `half` metres of `middle` that a camera at `eye` sees.
fn seen_around(ground: &[Drawn], middle: Vec3, half: Vec2, eye: Vec3) -> Vec<Corner> {
    ground
        .iter()
        .filter(|mesh| mesh.range.is_visible_at_all(eye.distance(mesh.place)))
        .flat_map(|mesh| &mesh.corners)
        .filter(|corner| {
            (corner.at.x - middle.x).abs() <= half.x && (corner.at.z - middle.z).abs() <= half.y
        })
        .copied()
        .collect()
}

/// A spot light of the world.
#[derive(Clone, Copy)]
struct Spot {
    light: SpotLight,
    place: GlobalTransform,
}

fn lamps<Kind: Component>(app: &mut App) -> Vec<Spot> {
    let world = app.world_mut();
    let mut spots = world.query_filtered::<(&SpotLight, &GlobalTransform), With<Kind>>();
    spots.iter(world).map(|(light, place)| Spot { light: *light, place: *place }).collect()
}

/// Bevy 0.20.1, `Fd_Burley`, without its `1 / PI`.
fn burley(roughness: f32, n_v: f32, n_l: f32, l_h: f32) -> f32 {
    let f90 = 0.5 + 2.0 * roughness * l_h * l_h;
    let schlick = |cosine: f32| 1.0 + (f90 - 1.0) * (1.0 - cosine).powi(5);
    schlick(n_l) * schlick(n_v)
}

/// What the camera at `eye` gets from the rough ground at `corner`, in linear red, green and blue.
/// Above 1, the screen cannot show it.
fn lit(light: &Light, spots: &[Spot], corner: Corner, eye: Vec3) -> Vec3 {
    let Corner { at, normal, colour } = corner;
    let view = (eye - at).normalize();
    let diffuse = |to_light: Vec3| {
        let n_l = normal.dot(to_light).clamp(0.0, 1.0);
        let l_h = to_light.dot((to_light + view).normalize()).clamp(0.0, 1.0);
        n_l * burley(1.0, normal.dot(view).max(1e-4), n_l, l_h) / PI
    };
    let linear = |colour: Color| colour.to_linear().to_vec3();
    let mut total = linear(light.sun_color) * light.illuminance * diffuse(light.to_sun)
        + linear(light.sky_color) * light.sky_brightness * SKY_SHARE;
    for spot in spots {
        let towards = spot.place.translation() - at;
        let square = towards.length_squared();
        let fade = (1.0 - (square / spot.light.range.powi(2)).powi(2)).clamp(0.0, 1.0).powi(2);
        let (inner, outer) = (spot.light.inner_angle.cos(), spot.light.outer_angle.cos());
        let along = spot.place.forward().dot(-towards.normalize());
        let cone = ((along - outer) / (inner - outer).max(1e-4)).clamp(0.0, 1.0).powi(2);
        let candela = spot.light.intensity / (4.0 * PI);
        total += linear(spot.light.color) * candela * fade * cone / square.max(1e-4)
            * diffuse(towards.normalize());
    }
    colour * total * Exposure::default().exposure()
}

fn luminance(linear: Vec3) -> f32 {
    linear.dot(Vec3::new(0.2126, 0.7152, 0.0722))
}

/// CIE 1976 lightness of what the screen shows.
fn lightness(linear: Vec3) -> f32 {
    let y = luminance(linear.min(Vec3::ONE));
    if y > 0.008_856 { 116.0 * y.cbrt() - 16.0 } else { 903.3 * y }
}

/// The mean of the darkest tenth of `values`, then of the brightest tenth.
fn sides(mut values: Vec<f32>) -> [f32; 2] {
    assert!(!values.is_empty(), "nothing to see");
    values.sort_by(f32::total_cmp);
    let tenth = (values.len() / 10).max(1);
    let mean = |part: &[f32]| part.iter().sum::<f32>() / part.len() as f32;
    [mean(&values[..tenth]), mean(&values[values.len() - tenth..])]
}

/// Where the camera is when the bike, in the middle of the street, is `before` metres before `z`,
/// on the way whose sign is `way`.
fn camera_before(relief: &benskin_sim::relief::Relief, z: f32, before: f32, way: f32) -> Vec3 {
    let z = z + way * before;
    let bike = Vec3::new(0.0, relief.height(0.0, z) + bike::SIZE.y / 2.0, z);
    bike + Vec3::new(0.0, 4.0, way * 8.0)
}

fn places<Body: Component>(app: &mut App) -> Vec<Vec3> {
    let world = app.world_mut();
    let mut bodies = world.query_filtered::<&Transform, With<Body>>();
    bodies.iter(world).map(|transform| transform.translation).collect()
}

/// Riding out, towards -z, and riding back.
const WAYS: [(&str, f32); 2] = [("out", 1.0), ("back", -1.0)];

/// The weakest share of its contrast at 13:00 that each pothole keeps through the evening, under
/// the sun or moon and the sky alone.
#[test]
fn every_pothole_keeps_its_contrast_from_day_to_night_without_any_lamp() {
    let mut app = street(13.0);
    let relief = app.world().resource::<Shape>().0.clone();
    let ground = ground(&mut app);
    let holes = places::<Pothole>(&mut app);
    assert_eq!(holes.len(), 5);
    let mut worst = f32::INFINITY;
    let mut at_night = f32::INFINITY;
    for hole in holes {
        for (way, sign) in WAYS {
            // The pothole in the middle hides behind the bike from nearer.
            let before = if hole.x == 0.0 { 14.0 } else { 8.0 };
            let eye = camera_before(&relief, hole.z, before, sign);
            let corners = seen_around(&ground, hole, Vec2::new(0.6, 0.8), eye);
            assert!(corners.len() >= 6, "{} corners in a hole", corners.len());
            let contrast = |time: TimeOfDay| {
                let light = light_at(time);
                // The colour of dust all over, so that only the shading counts.
                let [dark, bright] = sides(
                    corners
                        .iter()
                        .map(|&corner| {
                            let dust = Corner { colour: DUST.to_linear().to_vec3(), ..corner };
                            luminance(lit(&light, &[], dust, eye))
                        })
                        .collect(),
                );
                bright / dark
            };
            let by_day = contrast(TimeOfDay::new(13.0));
            let at_five = contrast(TimeOfDay::new(17.0)) / by_day;
            for time in evening() {
                let share = contrast(time) / by_day;
                assert!(
                    share >= KEPT,
                    "{share} of {by_day} at {}, {} h, {way}",
                    hole.z,
                    time.hours()
                );
                assert!(share >= 0.98 * at_five, "{share} under {at_five} at {}, {way}", hole.z);
                worst = worst.min(share);
                if time.hours() >= 19.0 {
                    at_night = at_night.min(share);
                }
            }
        }
    }
    println!("at night the potholes keep at least {at_night}");
    println!("the potholes keep at least {worst} of their contrast");
}

#[test]
fn every_speed_bump_keeps_its_contrast_from_day_to_night_without_any_lamp() {
    let mut app = street(13.0);
    let relief = app.world().resource::<Shape>().0.clone();
    let world = app.world_mut();
    let mut bumps = world.query_filtered::<(&Transform, &Mesh3d), With<Bump>>();
    let meshes = world.resource::<Assets<Mesh>>();
    let mut worst = f32::INFINITY;
    let mut count = 0;
    for (place, mesh) in bumps.iter(world) {
        let Some(mesh) = meshes.get(&mesh.0) else { unreachable!("a mesh without asset") };
        let read = |id| mesh.attribute(id).and_then(|values| values.as_float3());
        let (Some(points), Some(normals)) =
            (read(Mesh::ATTRIBUTE_POSITION), read(Mesh::ATTRIBUTE_NORMAL))
        else {
            unreachable!("a mesh without places or normals")
        };
        count += 1;
        // What sticks out of the ground: 10 cm at the top.
        let top = place.translation.y + street::BUMP_RADIUS - 0.1;
        let shown: Vec<Corner> = points
            .iter()
            .zip(normals)
            .map(|(&point, &normal)| Corner {
                at: place.transform_point(Vec3::from(point)),
                normal: place.rotation * Vec3::from(normal),
                colour: DUST.to_linear().to_vec3(),
            })
            // Without the two ends.
            .filter(|corner| corner.at.y > top && corner.normal.x.abs() < 0.5)
            .collect();
        for (way, sign) in WAYS {
            let eye = camera_before(&relief, place.translation.z, 8.0, sign);
            let contrast = |time: TimeOfDay| {
                let light = light_at(time);
                let [plus, minus] = [1.0, -1.0].map(|side| {
                    let values: Vec<f32> = shown
                        .iter()
                        .filter(|corner| (corner.at.z - place.translation.z) * side > 0.01)
                        .map(|&corner| luminance(lit(&light, &[], corner, eye)))
                        .collect();
                    assert!(!values.is_empty(), "a side of the bump does not show");
                    values.iter().sum::<f32>() / values.len() as f32
                });
                (plus / minus).max(minus / plus)
            };
            let by_day = contrast(TimeOfDay::new(13.0));
            for time in evening() {
                let share = contrast(time) / by_day;
                let z = place.translation.z;
                assert!(share >= KEPT, "{share} of {by_day} at {z}, {} h, {way}", time.hours());
                worst = worst.min(share);
            }
        }
    }
    assert_eq!(count, 3);
    println!("the bumps keep at least {worst} of their contrast");
}

/// A slope that the sun or moon does not reach is a black patch, which looks like a hole.
#[test]
fn no_corner_of_the_ground_loses_all_direct_light_at_any_minute() {
    let mut app = street(13.0);
    let ground = ground(&mut app);
    // Only a slope steeper than the sun is high can turn away from it.
    let lowest = 12f32.to_radians();
    let steep: Vec<Vec3> = ground
        .iter()
        .flat_map(|mesh| &mesh.corners)
        .map(|corner| corner.normal)
        .filter(|normal| normal.xz().length() > lowest.tan() * normal.y)
        .collect();
    assert!(steep.len() > 1_000, "only {} steep corners", steep.len());
    for time in every_minute() {
        let to_sun = light_at(time).to_sun;
        assert!(to_sun.y > lowest.sin(), "the sun is too low for this test at {}", time.hours());
        let least = steep.iter().map(|normal| normal.dot(to_sun)).fold(f32::INFINITY, f32::min);
        assert!(least > 0.0, "a slope turns black at {} h: {least}", time.hours());
    }
}

/// The rule of #84, a test in `view.rs`, which looks at one hour only.
#[test]
fn the_far_wall_of_a_pothole_stays_half_as_bright_again_as_the_near_one_at_night() {
    let mut app = street(13.0);
    let ground = ground(&mut app);
    let hole = street::hole(1.6, -35.0);
    let eye = Vec3::new(0.0, 4.5, hole.z + 16.0);
    let corners = seen_around(&ground, Vec3::new(hole.x, 0.0, hole.z), Vec2::splat(1.0), eye);
    let wall = |towards: f32| {
        let wanted = Vec2::new(hole.x, hole.z + towards * hole.half_length / 2.0);
        let distance = |corner: &Corner| corner.at.xz().distance(wanted);
        let nearest = corners.iter().min_by(|a, b| distance(a).total_cmp(&distance(b)));
        let Some(&corner) = nearest else { unreachable!("an empty ground") };
        Corner { colour: Vec3::ONE, ..corner }
    };
    let (near, far) = (wall(1.0), wall(-1.0));
    for time in evening() {
        let light = light_at(time);
        // As in `view.rs`: a Lambert sun and the whole sky, here with their colours.
        let seen = |corner: Corner| {
            let linear = |colour: Color| colour.to_linear().to_vec3();
            let sun = light.illuminance * corner.normal.dot(light.to_sun).max(0.0) / PI;
            luminance(
                linear(light.sun_color) * sun + linear(light.sky_color) * light.sky_brightness,
            )
        };
        let ratio = seen(far) / seen(near);
        assert!(ratio > 1.5, "{ratio} at {} h", time.hours());
    }
}

fn bike_pose(app: &mut App) -> (Transform, Vec3) {
    let world = app.world_mut();
    let mut bikes =
        world.query_filtered::<(&Transform, &avian3d::prelude::LinearVelocity), With<Bike>>();
    let Ok((transform, velocity)) = bikes.single(world) else { unreachable!("not one bike") };
    (*transform, velocity.0)
}

/// Where the bike goes: its forward direction without its pitch.
fn heading(bike: &Transform) -> Vec3 {
    Vec3::Y.cross(*bike.right())
}

/// The speed of the real bike at 30 % throttle, and how far it goes until it stands, with
/// `throttle`.
fn stopping(throttle: f32) -> (f32, f32) {
    let mut app = street(13.0);
    app.insert_resource(Controls { throttle: 0.3, steer: 0.0 });
    for _ in 0..180 {
        app.update();
    }
    let (start, velocity) = bike_pose(&mut app);
    let speed = velocity.dot(heading(&start));
    app.insert_resource(Controls { throttle, steer: 0.0 });
    for _ in 0..600 {
        app.update();
        let (now, velocity) = bike_pose(&mut app);
        if velocity.dot(heading(&now)) <= 0.01 {
            return (speed, now.translation.xz().distance(start.translation.xz()));
        }
    }
    unreachable!("the bike never stops")
}

/// Puts the bike in the middle of the street at `z`, heading the way of `sign`, with the camera
/// behind it, and draws one frame without any physics.
fn put_the_bike(app: &mut App, z: f32, sign: f32) -> Vec3 {
    app.world_mut().resource_mut::<Time<Virtual>>().pause();
    let relief = app.world().resource::<Shape>().0.clone();
    let height = relief.height(0.0, z) + bike::SIZE.y / 2.0;
    let eye = camera_before(&relief, z, 0.0, sign);
    let turned = if sign > 0.0 { 0.0 } else { PI };
    let world = app.world_mut();
    let mut bikes = world.query_filtered::<(
        &mut Transform,
        &mut avian3d::prelude::Position,
        &mut avian3d::prelude::Rotation,
    ), With<Bike>>();
    for (mut transform, mut position, mut rotation) in bikes.iter_mut(world) {
        *transform =
            Transform::from_xyz(0.0, height, z).with_rotation(Quat::from_rotation_y(turned));
        position.0 = transform.translation;
        *rotation = avian3d::prelude::Rotation::from(transform.rotation);
    }
    let mut cameras = world.query_filtered::<&mut Transform, With<Camera3d>>();
    for mut camera in cameras.iter_mut(world) {
        camera.translation = eye;
    }
    app.update();
    eye
}

/// With no street lamp and no shadow, as on the weakest phone.
#[test]
fn a_pothole_shows_in_time_to_brake_under_the_moon_and_the_headlamp() {
    let [braking, coasting] = [-1.0, 0.0].map(|throttle| {
        let (speed, distance) = stopping(throttle);
        assert!((speed - 4.2).abs() < 0.15, "{speed} m/s at 30 % throttle");
        println!(
            "throttle {throttle}: {distance} m to stop, {} m with reaction",
            distance + REACTION * speed
        );
        distance + REACTION * speed
    });
    assert!(braking < coasting && coasting < 9.0, "{braking} m, {coasting} m");
    let mut app = street(22.0);
    let mut settings = app.world_mut().resource_mut::<LightSettings>();
    settings.street_lamps = 0;
    settings.shadows = false;
    let ground = ground(&mut app);
    let holes = places::<Pothole>(&mut app);
    assert_eq!(holes.len(), 5);
    let mut worst = [f32::INFINITY; 2];
    let mut alone = [f32::INFINITY; 2];
    for hole in holes {
        for (way, sign) in WAYS {
            for ahead in [braking, coasting, 9.0, 12.0, 15.0] {
                let eye = put_the_bike(&mut app, hole.z + sign * ahead, sign);
                let spots = lamps::<Headlamp>(&mut app);
                assert!(spots.len() == 1 && spots[0].light.intensity > 0.0, "no headlamp");
                assert!(
                    lamps::<StreetLamp>(&mut app).iter().all(|lamp| lamp.light.intensity == 0.0)
                );
                let light = light_at(TimeOfDay::new(22.0));
                let corners = seen_around(&ground, hole, Vec2::new(0.6, 0.8), eye);
                assert!(corners.len() >= 6, "{} corners in a hole", corners.len());
                let linear: Vec<Vec3> =
                    corners.iter().map(|&corner| lit(&light, &spots, corner, eye)).collect();
                let [dark, bright] = sides(linear.iter().map(|&it| luminance(it)).collect());
                let [low, high] = sides(linear.iter().map(|&it| lightness(it)).collect());
                let at = hole.z;
                assert!(
                    bright / dark >= SIDES_APART,
                    "{} at {at}, {ahead} m, {way}",
                    bright / dark
                );
                assert!(high - low >= LIGHTNESS_APART, "{low} to {high} at {at}, {ahead} m, {way}");
                worst = [worst[0].min(bright / dark), worst[1].min(high - low)];
                // The moon alone passes the bounds above, so this asks something of the headlamp
                // itself: in the shadow of the bike, where no moon reaches, a pothole that the
                // rider must brake for still has a light side. Its lightness stays under the bound.
                if ahead == braking || ahead == coasting {
                    let no_moon = Light { illuminance: 0.0, ..light };
                    let linear: Vec<Vec3> =
                        corners.iter().map(|&corner| lit(&no_moon, &spots, corner, eye)).collect();
                    let [dark, bright] = sides(linear.iter().map(|&it| luminance(it)).collect());
                    let [low, high] = sides(linear.iter().map(|&it| lightness(it)).collect());
                    assert!(
                        bright / dark >= SIDES_APART,
                        "{} without the moon at {at}, {ahead} m, {way}",
                        bright / dark
                    );
                    alone = [alone[0].min(bright / dark), alone[1].min(high - low)];
                }
            }
        }
    }
    println!("sides at least {} times and {} of L* apart", worst[0], worst[1]);
    println!("without the moon, at least {} times and {} of L* apart", alone[0], alone[1]);
}

#[test]
fn the_headlamp_stays_level_and_looks_where_the_bike_heads() {
    let mut app = street(22.0);
    let pose = |app: &mut App| {
        let (bike, _) = bike_pose(app);
        let spot = lamps::<Headlamp>(app)[0];
        let ahead = heading(&bike);
        let beam = spot.place.forward();
        let from_bike = spot.place.translation() - bike.translation;
        let turned = beam.xz().normalize().distance(ahead.xz().normalize());
        let offset = Vec2::new(from_bike.dot(ahead), from_bike.y);
        (beam.y, turned, offset, bike.rotation.to_euler(EulerRot::YXZ))
    };
    app.update();
    let (down, _, offset, _) = pose(&mut app);
    assert!((-0.2..-0.02).contains(&down), "the beam falls by {down}");
    let mut steepest = 0.0f32;
    // Out, over potholes and bumps, then around a turn.
    for (frames, steer) in [(1_400, 0.0), (100, 1.0), (200, 0.0)] {
        app.insert_resource(Controls { throttle: 0.6, steer });
        for _ in 0..frames {
            app.update();
            let (y, turned, now, (_, pitch, _)) = pose(&mut app);
            steepest = steepest.max(pitch.abs());
            assert!((y - down).abs() < 1e-4, "the beam falls by {y}, not {down}");
            assert!(turned < 1e-3, "the beam looks {turned} aside");
            assert!(now.distance(offset) < 1e-3, "the headlamp lags: {now}, not {offset}");
        }
    }
    let (_, _, _, (yaw, ..)) = pose(&mut app);
    assert!(yaw.abs() > 1.0, "the bike did not turn: {yaw}");
    assert!(steepest > 0.02, "the bike did not pitch: {steepest}");
}

#[test]
fn no_lamp_casts_shadows_and_no_lamp_pops() {
    let mut app = street(22.0);
    app.world_mut().resource_mut::<Time<Virtual>>().pause();
    let mut full = 0.0f32;
    for allowed in [0, 1, 2, 3, 6, 10] {
        app.world_mut().resource_mut::<LightSettings>().street_lamps = allowed;
        let mut before: Option<Vec<f32>> = None;
        let mut most = 0;
        for step in 0..=1_300u16 {
            let z = 30.0 - f32::from(step) * 0.25;
            let world = app.world_mut();
            let mut cameras = world.query_filtered::<&mut Transform, With<Camera3d>>();
            for mut camera in cameras.iter_mut(world) {
                camera.translation = Vec3::new(0.0, 4.5, z);
            }
            app.update();
            let spots: Vec<Spot> =
                [lamps::<StreetLamp>(&mut app), lamps::<Headlamp>(&mut app)].concat();
            assert_eq!(spots.len(), 7);
            assert!(
                spots.iter().all(|spot| !spot.light.shadow_maps_enabled),
                "a lamp casts shadows"
            );
            assert!(spots[6].light.intensity > 0.0, "the headlamp is off with {allowed}");
            let now: Vec<f32> = spots[..6].iter().map(|spot| spot.light.intensity).collect();
            most = most.max(now.iter().filter(|&&it| it > 0.0).count());
            full = now.iter().copied().fold(full, f32::max);
            if let Some(before) = before {
                for (one, other) in before.iter().zip(&now) {
                    assert!((one - other).abs() <= 0.05 * full, "{one} then {other} at {z}");
                }
            }
            before = Some(now);
        }
        assert!(most <= allowed, "{most} lamps light, {allowed} allowed");
        assert_eq!(most > 0, allowed > 0, "{most} lamps light, {allowed} allowed");
    }
    assert!(full > 0.0);
}

/// Whatever the number of lamps, the head of each post glows at night.
#[test]
fn the_heads_glow_at_night_only_and_stay_matte() {
    for (time, glows) in [(13.0, false), (22.0, true)] {
        let mut app = street(time);
        app.world_mut().resource_mut::<LightSettings>().street_lamps = 0;
        app.update();
        app.update();
        let materials = app.world().resource::<Assets<StandardMaterial>>();
        let glowing: Vec<_> = materials
            .iter()
            .filter(|(_, material)| material.emissive.to_vec3() != Vec3::ZERO)
            .collect();
        assert_eq!(glowing.len(), usize::from(glows), "at {time} h");
        assert!(glowing.iter().all(|(_, material)| material.reflectance == 0.0));
        let dark = lamps::<StreetLamp>(&mut app);
        assert!(dark.len() == 6 && dark.iter().all(|lamp| lamp.light.intensity == 0.0));
    }
}

/// Otherwise the lamps light the roadside and not the road.
#[test]
fn a_street_lamp_lights_the_middle_of_the_road_as_much_as_the_night_does() {
    let mut app = street(22.0);
    let relief = app.world().resource::<Shape>().0.clone();
    let posts = places::<benskin::props::LampPost>(&mut app);
    let night = light_at(TimeOfDay::new(22.0));
    let no_sky = Light { illuminance: 0.0, sky_brightness: 0.0, ..night };
    assert_eq!(posts.len(), 6);
    let mut least = f32::INFINITY;
    for post in posts {
        let eye = put_the_bike(&mut app, post.z + 12.0, 1.0);
        let at = Vec3::new(0.0, relief.height(0.0, post.z), post.z);
        let level = Corner { at, normal: Vec3::Y, colour: DUST.to_linear().to_vec3() };
        let lamp: Vec<Spot> = lamps::<StreetLamp>(&mut app)
            .into_iter()
            .filter(|spot| (spot.place.translation().z - post.z).abs() < 0.1)
            .collect();
        assert!(lamp.len() == 1 && lamp[0].light.intensity > 0.0, "the lamp at {post} is dark");
        let share =
            luminance(lit(&no_sky, &lamp, level, eye)) / luminance(lit(&night, &[], level, eye));
        assert!(share >= 1.0, "the lamp at {post} gives {share} of the night");
        least = least.min(share);
    }
    println!("across the road a lamp gives at least {least} of the moon and the night sky");
}

/// A thin shadow across the road looks like a crack.
#[test]
fn no_part_of_a_lamp_post_casts_a_shadow() {
    let mut app = street(13.0);
    let world = app.world_mut();
    let mut posts = world.query_filtered::<Entity, With<benskin::props::LampPost>>();
    let posts: Vec<Entity> = posts.iter(world).collect();
    let mut children = world.query::<&Children>();
    let mut drawn = world.query_filtered::<Has<NotShadowCaster>, With<Mesh3d>>();
    let children = children.query(world);
    for post in posts {
        let parts: Vec<bool> = std::iter::once(post)
            .chain(children.iter_descendants(post))
            .filter_map(|part| drawn.get(world, part).ok())
            .collect();
        assert_eq!(parts, [true; 3], "the post, the arm and the head");
    }
}

/// The game with the model of its bike, but no window and no graphics card.
fn game_with_the_model() -> App {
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
        BikeViewPlugin,
    ))
    .insert_resource(TimeOfDay::new(22.0));
    app.finish();
    app.cleanup();
    app
}

/// The corners of the glass of the headlamp of the model, once it is there.
fn glass(app: &mut App) -> Vec<Vec3> {
    let start = Instant::now();
    while start.elapsed() < Duration::from_secs(20) {
        app.update();
        let world = app.world_mut();
        let mut names = world.query::<(&Name, &Children)>();
        let parts: Vec<Entity> = names
            .iter(world)
            .filter(|(name, _)| name.as_str() == "headlamp_glass")
            .flat_map(|(_, children)| children.iter())
            .collect();
        let mut drawn = world.query::<(&Mesh3d, &GlobalTransform)>();
        let meshes = world.resource::<Assets<Mesh>>();
        let corners: Vec<Vec3> = parts
            .iter()
            .filter_map(|&part| drawn.get(world, part).ok())
            .filter_map(|(mesh, place)| {
                let points =
                    meshes.get(&mesh.0)?.attribute(Mesh::ATTRIBUTE_POSITION)?.as_float3()?;
                Some(points.iter().map(|&at| place.transform_point(at.into())).collect::<Vec<_>>())
            })
            .flatten()
            .collect();
        if !corners.is_empty() {
            return corners;
        }
        std::thread::sleep(Duration::from_millis(5));
    }
    unreachable!("the model of the bike never shows")
}

#[test]
fn the_beam_starts_at_the_headlamp_of_the_model_and_the_bike_is_matte() {
    let mut app = game_with_the_model();
    let corners = glass(&mut app);
    app.update();
    app.update();
    let middle = corners.iter().sum::<Vec3>() / corners.len() as f32;
    let (bike, _) = bike_pose(&mut app);
    let ahead = heading(&bike);
    let lamp = lamps::<Headlamp>(&mut app)[0].place.translation();
    // The bike pitches a little on the ground, and the lamp does not.
    let from_glass = (lamp - middle).dot(ahead);
    assert!((0.0..0.15).contains(&from_glass), "the beam starts {from_glass} m ahead of the glass");
    assert!((lamp - middle - ahead * from_glass).length() < 0.05, "{lamp} is not at {middle}");
    let materials = app.world().resource::<Assets<StandardMaterial>>();
    assert!(materials.iter().any(|(_, material)| material.base_color_texture.is_some()));
    assert!(materials.iter().all(|(_, material)| material.reflectance == 0.0), "the bike shines");
}

/// The share of the contrast that moon and headlamp alone give a bump or a pothole, which it keeps
/// with the street lamps on. A lamp beside a hazard lights the side that the moon leaves dark, and
/// evens the two out: 0.7 still leaves well over half of the difference between them.
const KEPT_UNDER_LAMPS: f32 = 0.7;

/// The corners of the top of each speed bump that stick out of the ground, without its two ends.
fn bumps(app: &mut App) -> Vec<(f32, Vec<Corner>)> {
    let world = app.world_mut();
    let mut bumps = world.query_filtered::<(&Transform, &Mesh3d), With<Bump>>();
    let meshes = world.resource::<Assets<Mesh>>();
    bumps
        .iter(world)
        .map(|(place, mesh)| {
            let Some(mesh) = meshes.get(&mesh.0) else { unreachable!("a mesh without asset") };
            let read = |id| mesh.attribute(id).and_then(|values| values.as_float3());
            let (Some(points), Some(normals)) =
                (read(Mesh::ATTRIBUTE_POSITION), read(Mesh::ATTRIBUTE_NORMAL))
            else {
                unreachable!("a mesh without places or normals")
            };
            // What sticks out of the ground: 10 cm at the top.
            let top = place.translation.y + street::BUMP_RADIUS - 0.1;
            let shown = points
                .iter()
                .zip(normals)
                .map(|(&point, &normal)| Corner {
                    at: place.transform_point(Vec3::from(point)),
                    normal: place.rotation * Vec3::from(normal),
                    colour: DUST.to_linear().to_vec3(),
                })
                .filter(|corner| corner.at.y > top && corner.normal.x.abs() < 0.5)
                .collect();
            (place.translation.z, shown)
        })
        .collect()
}

/// How many times the lighter side of a bump at `z` is lighter than the other one.
fn bump_contrast(z: f32, corners: &[Corner], light: &Light, spots: &[Spot], eye: Vec3) -> f32 {
    let [plus, minus] = [1.0, -1.0].map(|side| {
        let values: Vec<f32> = corners
            .iter()
            .filter(|corner| (corner.at.z - z) * side > 0.01)
            .map(|&corner| luminance(lit(light, spots, corner, eye)))
            .collect();
        assert!(!values.is_empty(), "a side of the bump does not show");
        values.iter().sum::<f32>() / values.len() as f32
    });
    (plus / minus).max(minus / plus)
}

#[test]
fn the_street_lamps_do_not_wash_out_a_bump_or_a_pothole() {
    let mut app = street(21.0);
    app.world_mut().resource_mut::<LightSettings>().street_lamps = 6;
    let ground = ground(&mut app);
    let bumps = bumps(&mut app);
    let holes = places::<Pothole>(&mut app);
    assert_eq!((bumps.len(), holes.len()), (3, 5));
    let light = light_at(TimeOfDay::new(21.0));
    let mut worst = f32::INFINITY;
    let mut weak = Vec::new();
    let mut lit_lamps = 0;
    for (way, sign) in WAYS {
        let mut check = |app: &mut App, z: f32, contrast: &dyn Fn(&[Spot], Vec3) -> f32| {
            let eye = put_the_bike(app, z + sign * 8.0, sign);
            let headlamp = lamps::<Headlamp>(app);
            let street = lamps::<StreetLamp>(app);
            lit_lamps += street.iter().filter(|lamp| lamp.light.intensity > 0.0).count();
            let alone = contrast(&headlamp, eye);
            let share = contrast(&[headlamp, street].concat(), eye) / alone;
            worst = worst.min(share);
            if share < KEPT_UNDER_LAMPS {
                weak.push(format!("{share} of {alone} at {z}, {way}"));
            }
        };
        for (z, corners) in &bumps {
            check(&mut app, *z, &|spots, eye| bump_contrast(*z, corners, &light, spots, eye));
        }
        for &hole in &holes {
            check(&mut app, hole.z, &|spots, eye| {
                let corners = seen_around(&ground, hole, Vec2::new(0.6, 0.8), eye);
                assert!(corners.len() >= 6, "{} corners in a hole", corners.len());
                let dust = DUST.to_linear().to_vec3();
                let values = corners.iter().map(|&corner| {
                    luminance(lit(&light, spots, Corner { colour: dust, ..corner }, eye))
                });
                let [dark, bright] = sides(values.collect());
                bright / dark
            });
        }
    }
    assert!(lit_lamps > 16, "the street lamps are dark: {lit_lamps}");
    println!("with the street lamps, at least {worst} of the contrast stays");
    assert!(weak.is_empty(), "{weak:#?}");
}

/// A second camera, such as one for a map or a menu, must not leave the street dark.
#[test]
fn the_street_lamps_still_light_with_a_second_camera() {
    let mut app = street(22.0);
    app.world_mut().resource_mut::<Time<Virtual>>().pause();
    let lit = |app: &mut App| {
        lamps::<StreetLamp>(app).iter().filter(|lamp| lamp.light.intensity > 0.0).count()
    };
    app.world_mut().resource_mut::<LightSettings>().street_lamps = 0;
    app.update();
    assert_eq!(lit(&mut app), 0);
    app.world_mut().spawn((Camera3d::default(), Transform::from_xyz(0.0, 4.5, 1_000.0)));
    app.world_mut().resource_mut::<LightSettings>().street_lamps = 3;
    app.update();
    assert!(lit(&mut app) > 0, "the lamps stay dark with two cameras");
}

/// Spawned among the street in `Startup`, a light changes the order in which the street spawns,
/// and with it the path of the ride of the bench.
#[test]
fn the_lights_spawn_after_the_street() {
    let mut app = street(22.0);
    let world = app.world_mut();
    let street: Vec<Entity> =
        world.query_filtered::<Entity, With<avian3d::prelude::Collider>>().iter(world).collect();
    let mut lights =
        world.query_filtered::<Entity, Or<(With<DirectionalLight>, With<SpotLight>)>>();
    let first = lights.iter(world).map(|light| light.index_u32()).min().unwrap();
    let last = street.iter().map(|thing| thing.index_u32()).max().unwrap();
    assert!(first > last, "a light spawns at {first}, before the street ends at {last}");
}

/// Bevy clusters every light that the camera sees, whatever its strength, and each one costs time
/// on the graphics chip. So a lamp that gives no light is hidden.
#[test]
fn only_a_lamp_that_gives_light_reaches_the_renderer() {
    let mut app = game_with_the_model();
    app.insert_resource(TimeUpdateStrategy::ManualDuration(FRAME));
    app.update();
    app.world_mut().resource_mut::<Time<Virtual>>().pause();
    // Day, night with every number of lamps, and day again, so that lamps come and go.
    let steps = [(13.0, 3), (22.0, 0), (22.0, 1), (22.0, 3), (22.0, 6), (22.0, 0), (13.0, 3)];
    for (time, allowed) in steps {
        app.insert_resource(TimeOfDay::new(time));
        app.world_mut().resource_mut::<LightSettings>().street_lamps = allowed;
        for z in [10.0, -40.0, -130.0, -230.0] {
            let world = app.world_mut();
            let mut cameras = world.query_filtered::<&mut Transform, With<Camera3d>>();
            for mut camera in cameras.iter_mut(world) {
                camera.translation = Vec3::new(0.0, 4.5, z);
            }
            // One frame, or a lamp would come or go a frame late.
            app.update();
            let world = app.world_mut();
            let mut lamps =
                world.query::<(&SpotLight, &InheritedVisibility, &ViewVisibility, Has<Headlamp>)>();
            let mut seen = [0, 0];
            let mut count = 0;
            for (light, inherited, view, is_headlamp) in lamps.iter(world) {
                count += 1;
                let gives_light = light.intensity > 0.0;
                assert_eq!(inherited.get(), gives_light, "at {time} h, {allowed} lamps, z {z}");
                assert_eq!(view.get(), gives_light, "at {time} h, {allowed} lamps, z {z}");
                seen[usize::from(is_headlamp)] += usize::from(view.get());
            }
            assert_eq!(count, 7);
            let night = usize::from(time > 17.0);
            assert_eq!(seen[1], night, "the headlamp at {time} h");
            assert!(seen[0] <= allowed * night, "{} street lamps at {time} h", seen[0]);
            assert_eq!(seen[0] > 0, allowed * night > 0, "{} street lamps at {time} h", seen[0]);
        }
    }
    // The posts themselves stay.
    let world = app.world_mut();
    let mut posts = world.query_filtered::<&InheritedVisibility, With<benskin::props::LampPost>>();
    assert_eq!(posts.iter(world).filter(|it| it.get()).count(), 6);
}

#[test]
fn a_lamp_post_stands_on_the_ground_beside_the_road() {
    let mut app = street(13.0);
    let relief = app.world().resource::<Shape>().0.clone();
    let posts = places::<benskin::props::LampPost>(&mut app);
    assert!((4..=6).contains(&posts.len()), "{} posts", posts.len());
    let mut sides = posts.clone();
    sides.sort_by(|one, other| other.z.total_cmp(&one.z));
    assert!(sides.windows(2).all(|pair| pair[0].x * pair[1].x < 0.0), "{sides:?}");
    let hazards: Vec<Vec3> =
        places::<Pothole>(&mut app).into_iter().chain(places::<Bump>(&mut app)).collect();
    assert_eq!(hazards.len(), 8);
    for post in posts {
        // A lamp beside a hazard evens its two sides out.
        assert!(hazards.iter().all(|hazard| (hazard.z - post.z).abs() >= 8.0), "a post at {post}");
        // Goats turn back 5 m from the middle.
        assert!((post.x.abs() - 6.5).abs() < 0.01, "a post at {post}");
        let gap = post.y - relief.height(post.x, post.z);
        assert!((-0.1..0.01).contains(&gap), "a post is {gap} m above the ground");
    }
}

/// By day, a few slopes of dust that face the low sun are already above 1. So the rule is: a lamp
/// never takes dust above 1, and at night nothing is above 1.
#[test]
fn no_lamp_burns_out_the_dust_near_the_bike_or_under_a_lamp() {
    let mut app = street(17.0);
    app.world_mut().resource_mut::<LightSettings>().street_lamps = 6;
    let ground = ground(&mut app);
    let dust = DUST.to_linear().to_vec3();
    let posts = places::<benskin::props::LampPost>(&mut app);
    let (mut most_at_night, mut most_of_a_lamp) = (0.0f32, 0.0f32);
    for time in evening() {
        app.insert_resource(time);
        let light = light_at(time);
        for post in &posts {
            // The bike well before the lamp, just before it, and under it.
            for ahead in [12.0, 6.0, 0.0] {
                let eye = put_the_bike(&mut app, post.z + ahead, 1.0);
                let spots: Vec<Spot> =
                    [lamps::<StreetLamp>(&mut app), lamps::<Headlamp>(&mut app)].concat();
                let middle = Vec3::new(0.0, 0.0, post.z);
                let mut near = 0;
                for corner in seen_around(&ground, middle, Vec2::new(8.0, 20.0), eye) {
                    if corner.colour.distance(dust) < 1e-4 {
                        let shown = lit(&light, &spots, corner, eye).max_element();
                        let without = lit(&light, &[], corner, eye).max_element();
                        assert!(shown <= without.max(1.0), "{without} to {shown} at {}", corner.at);
                        if shown > without {
                            most_of_a_lamp = most_of_a_lamp.max(shown);
                        }
                        if time.hours() >= 19.0 {
                            assert!(shown <= 1.0, "{shown} at night at {}", corner.at);
                            most_at_night = most_at_night.max(shown);
                        }
                        near += 1;
                    }
                }
                assert!(near > 100, "only {near} corners of dust");
            }
        }
    }
    println!("brightest dust at night {most_at_night}, brightest dust of a lamp {most_of_a_lamp}");
    assert!(most_of_a_lamp > 0.3, "no lamp shows: {most_of_a_lamp}");
}
