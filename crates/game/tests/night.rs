//! Checks the sunset, the night and the lamps without a window.
//!
//! The model of the shading is the one of `light.rs`, with colours, and with the spot lights of
//! Bevy 0.20.1: `bevy_pbr/src/render/pbr_lighting.wesl`, `point_light` and `spot_light`.

mod common;

use common::{SKY_SHARE, WAYS, burley, camera_before};

use std::{
    f32::consts::PI,
    time::{Duration, Instant},
};

use avian3d::prelude::{Collider, RigidBody, Sensor};
use benskin::{
    SimulationPlugin,
    bike::{self, Bike, Controls},
    bike_view::{BikeBoxes, BikeViewPlugin, Driver},
    ground::Shape,
    hazard::Pothole,
    lamps::{Headlamp, StreetLamp, headlamp_share, street_lamp_share},
    light::{Light, LightSettings, TimeOfDay, light_at},
    look::LookInput,
    props::{LampPost, POST_SIZE},
    street::{self, Bump},
    view::ViewPlugin,
    weather::{self, Day, Wetness},
};
use benskin_sim::weather::{Sky, Weather};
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
/// The colour of dust, `surface_color` in `view.rs`.
const DUST: Color = Color::srgb_u8(0xc9, 0x8b, 0x5e);

/// How many times lighter the light side of `corners` is than the dark one, and how far apart
/// their L* are.
fn contrast_of(corners: impl Iterator<Item = Vec3>) -> [f32; 2] {
    let shown: Vec<Vec3> = corners.collect();
    let [dark, bright] = sides(shown.iter().map(|&it| luminance(it)).collect());
    let [low, high] = sides(shown.iter().map(|&it| lightness(it)).collect());
    [bright / dark, high - low]
}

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
/// Full night while the game runs: the night starts at 19:00 and the clock stops at 22:00. The turn
/// of the moon changes through it, and so do the potholes that are hardest to see.
const NIGHT_HOURS: [f32; 4] = [19.0, 20.0, 21.0, 22.0];
/// The bound on L* for ground that is still soaked while the air is dry again. This short moment is
/// under the usual bar of [`LIGHTNESS_APART`], on purpose: the ground is still as dark and as shiny
/// as in the rain, while the light is already that of a dry night, and in the model of these tests
/// that shows the least. It is over in under two minutes, as the street dries, and only a game that
/// starts late has a shower so close to the night.
const SOAKED_LIGHTNESS_APART: f32 = 4.0;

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

fn places<Body: Component>(app: &mut App) -> Vec<Vec3> {
    let world = app.world_mut();
    let mut bodies = world.query_filtered::<&Transform, With<Body>>();
    bodies.iter(world).map(|transform| transform.translation).collect()
}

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
    let bumps = bumps(&mut app);
    assert_eq!(bumps.len(), 3);
    let mut worst = f32::INFINITY;
    for (z, corners) in bumps {
        for (way, sign) in WAYS {
            let eye = camera_before(&relief, z, 8.0, sign);
            let contrast = |time: TimeOfDay| bump_contrast(z, &corners, &light_at(time), &[], eye);
            let by_day = contrast(TimeOfDay::new(13.0));
            for time in evening() {
                let share = contrast(time) / by_day;
                assert!(share >= KEPT, "{share} of {by_day} at {z}, {} h, {way}", time.hours());
                worst = worst.min(share);
            }
        }
    }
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

/// The pothole in the middle of the street is behind the bike from nearer than 14 m, so a count
/// of what shows there counts nothing that the player sees.
fn hidden_by_the_bike(hole: Vec3, ahead: f32) -> bool {
    hole.x == 0.0 && ahead < 14.0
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
    // The headlamp gives all of its light at each of these hours, so one placing of the bike serves
    // them all, and only the moon differs.
    assert!(NIGHT_HOURS.iter().all(|&hours| headlamp_share(TimeOfDay::new(hours)) == 1.0));
    let mut worst = [[f32::INFINITY; 2]; 4];
    let mut alone = [f32::INFINITY; 2];
    let mut weak = Vec::new();
    for hole in holes {
        for (way, sign) in WAYS {
            for ahead in [braking, coasting, 9.0, 12.0, 15.0] {
                if hidden_by_the_bike(hole, ahead) {
                    continue;
                }
                let eye = put_the_bike(&mut app, hole.z + sign * ahead, sign);
                let spots = lamps::<Headlamp>(&mut app);
                assert!(spots.len() == 1 && spots[0].light.intensity > 0.0, "no headlamp");
                assert!(
                    lamps::<StreetLamp>(&mut app).iter().all(|lamp| lamp.light.intensity == 0.0)
                );
                let corners = seen_around(&ground, hole, Vec2::new(0.6, 0.8), eye);
                assert!(corners.len() >= 6, "{} corners in a hole", corners.len());
                let at = hole.z;
                for (hours, worst) in NIGHT_HOURS.into_iter().zip(&mut worst) {
                    let light = light_at(TimeOfDay::new(hours));
                    let [ratio, apart] =
                        contrast_of(corners.iter().map(|&corner| lit(&light, &spots, corner, eye)));
                    if ratio < SIDES_APART || apart < LIGHTNESS_APART {
                        weak.push(format!(
                            "{ratio} times, {apart} L* at {at}, {ahead} m, {way}, {hours} h"
                        ));
                    }
                    *worst = [worst[0].min(ratio), worst[1].min(apart)];
                    // The moon alone passes the bounds above, so this asks something of the
                    // headlamp itself: in the shadow of the bike, where no moon reaches, a pothole
                    // that the rider must brake for still has a light side. Its lightness stays
                    // under the bound.
                    if ahead == braking || ahead == coasting {
                        let no_moon = Light { illuminance: 0.0, ..light };
                        let [ratio, apart] = contrast_of(
                            corners.iter().map(|&corner| lit(&no_moon, &spots, corner, eye)),
                        );
                        assert!(
                            ratio >= SIDES_APART,
                            "{ratio} without the moon at {at}, {ahead} m, {way}, {hours} h"
                        );
                        alone = [alone[0].min(ratio), alone[1].min(apart)];
                    }
                }
            }
        }
    }
    for (hours, worst) in NIGHT_HOURS.into_iter().zip(worst) {
        println!("at {hours} h, sides at least {} times and {} of L* apart", worst[0], worst[1]);
    }
    println!("without the moon, at least {} times and {} of L* apart", alone[0], alone[1]);
    assert!(weak.is_empty(), "{weak:#?}");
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
        // The clouds show the sky behind them by their `emissive`.
        let world = app.world_mut();
        let mut named = world.query::<(&Name, &MeshMaterial3d<StandardMaterial>)>();
        let clouds: Vec<_> = named
            .iter(world)
            .filter(|(name, _)| name.ends_with("clouds"))
            .map(|(_, material)| material.id())
            .collect();
        let materials = app.world().resource::<Assets<StandardMaterial>>();
        let glowing: Vec<_> = materials
            .iter()
            .filter(|(id, material)| {
                !clouds.contains(id) && material.emissive.to_vec3() != Vec3::ZERO
            })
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
    let posts = places::<LampPost>(&mut app);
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
    let mut posts = world.query_filtered::<Entity, With<LampPost>>();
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

/// The boxes and the driver get plain materials, which shine until the light takes the shine off.
#[test]
fn the_boxes_of_the_bike_and_its_driver_are_matte() {
    // With no model to load, the boxes stay.
    let mut app = App::new();
    app.add_plugins((
        DefaultPlugins
            .set(AssetPlugin { file_path: "no-such-folder".into(), ..default() })
            .set(RenderPlugin {
                render_creation: WgpuSettings { backends: None, ..default() }.into(),
                ..default()
            })
            .disable::<WinitPlugin>()
            .disable::<LogPlugin>(),
        SimulationPlugin,
        ViewPlugin,
        BikeViewPlugin,
    ));
    app.finish();
    app.cleanup();
    for _ in 0..3 {
        app.update();
    }
    let world = app.world_mut();
    let boxes = world.query_filtered::<Entity, With<BikeBoxes>>().single(world).unwrap();
    let driver = world.query_filtered::<Entity, With<Driver>>().single(world).unwrap();
    let mut children = world.query::<&Children>();
    let mut drawn = world.query::<&MeshMaterial3d<StandardMaterial>>();
    let materials = world.resource::<Assets<StandardMaterial>>();
    let shine: Vec<f32> = children
        .query(world)
        .iter_descendants(boxes)
        .chain([driver])
        .filter_map(|part| drawn.get(world, part).ok())
        .map(|material| materials.get(&material.0).unwrap().reflectance)
        .collect();
    assert_eq!(shine, [0.0; 6], "frame, handlebar, two wheels, stand and driver");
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
        world.query_filtered::<Entity, With<Collider>>().iter(world).collect();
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
    let mut posts = world.query_filtered::<&InheritedVisibility, With<LampPost>>();
    assert_eq!(posts.iter(world).filter(|it| it.get()).count(), 6);
}

#[test]
fn a_lamp_post_stands_on_the_ground_beside_the_road() {
    let mut app = street(13.0);
    let relief = app.world().resource::<Shape>().0.clone();
    let posts = places::<LampPost>(&mut app);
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
    let posts = places::<LampPost>(&mut app);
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

/// The street after long enough in one weather for the air to be all of it, with the clock at
/// `time`. Virtual time then stands still.
fn street_in(time: f32, day: Day, wetness: f32) -> App {
    street_after(100, time, day, wetness)
}

fn street_after(seconds: u32, time: f32, day: Day, wetness: f32) -> App {
    let mut app = street(time);
    app.insert_resource(day).insert_resource(Wetness(wetness));
    app.insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(250)));
    for _ in 0..4 * seconds {
        app.update();
    }
    app.world_mut().resource_mut::<Time<Virtual>>().pause();
    app.insert_resource(TimeOfDay::new(time));
    app.update();
    app.update();
    app
}

fn under(weather: Weather) -> Day {
    Day::under(Sky::always(weather))
}

/// What the light module has written: the sun or moon, the sky and what shows behind.
fn written(app: &mut App) -> (DirectionalLight, GlobalAmbientLight, Color) {
    let world = app.world_mut();
    let mut suns = world.query::<&DirectionalLight>();
    let Ok(&sun) = suns.single(world) else { unreachable!("not one sun") };
    let sky = world.resource::<GlobalAmbientLight>().clone();
    (sun, sky, world.resource::<ClearColor>().0)
}

#[test]
fn a_dry_street_has_exactly_the_light_of_the_hour() {
    for time in [13.0, 18.25, 21.0] {
        let mut app = street(time);
        app.world_mut().resource_mut::<Time<Virtual>>().pause();
        app.insert_resource(TimeOfDay::new(time));
        app.update();
        assert_eq!(app.world().resource::<Day>().weather(), Weather::Dry);
        let (sun, sky, background) = written(&mut app);
        let wanted = light_at(TimeOfDay::new(time));
        assert_eq!((sun.illuminance, sun.color), (wanted.illuminance, wanted.sun_color));
        assert_eq!((sky.brightness, sky.color), (wanted.sky_brightness, wanted.sky_color));
        assert_eq!(background, wanted.background, "at {time} h");
    }
}

/// The sky of `sky.rs` lights more under rain, as its light comes from everywhere. It stays so at
/// night, while the ground as a whole gets less.
#[test]
fn rain_at_night_is_a_darker_night_and_not_a_grey_day() {
    let [dry, rain] = [Weather::Dry, Weather::Rain]
        .map(|weather| written(&mut street_in(21.0, under(weather), 0.0)));
    assert!((rain.0.illuminance / dry.0.illuminance - 0.75).abs() < 0.001);
    assert!((rain.1.brightness / dry.1.brightness - 1.6).abs() < 0.001);
    let [behind_dry, behind_rain] = [dry.2, rain.2].map(|colour| colour.to_linear().luminance());
    assert!(behind_rain < 0.7 * behind_dry, "{behind_rain} behind, {behind_dry} when dry");
    let to_sun = light_at(TimeOfDay::new(21.0)).to_sun;
    let level = |light: &(DirectionalLight, GlobalAmbientLight, Color)| {
        light.0.illuminance * to_sun.y / PI + light.1.brightness * SKY_SHARE
    };
    assert!(level(&rain) < 0.9 * level(&dry), "{} in rain, {} dry", level(&rain), level(&dry));
}

#[test]
fn the_weather_changes_the_light_of_the_sunset_without_a_jump() {
    let mut app = street(18.0);
    let mut before = written(&mut app);
    let start = before.0.illuminance;
    app.insert_resource(under(Weather::Rain));
    for frame in 0..900 {
        app.update();
        let now = written(&mut app);
        let step = (now.0.illuminance - before.0.illuminance).abs();
        assert!(step < 12.0, "the sun jumps by {step} lux at frame {frame}");
        let step = (now.1.brightness - before.1.brightness).abs();
        assert!(step < 1.0, "the sky jumps by {step} at frame {frame}");
        let [one, other] = [before.2, now.2].map(|colour| colour.to_linear().to_vec3());
        assert!(one.distance(other) < 0.003, "{one} then {other} at frame {frame}");
        before = now;
    }
    assert!(before.0.illuminance < 0.7 * start, "the rain never came");
}

#[test]
fn only_a_strong_sun_casts_shadows_and_only_when_allowed() {
    for (weather, casts) in
        [(Weather::Dry, false), (Weather::Rain, false), (Weather::StrongSun, true)]
    {
        let mut app = street_in(13.0, under(weather), 0.0);
        assert_eq!(written(&mut app).0.shadow_maps_enabled, casts, "{weather:?}");
        app.world_mut().resource_mut::<LightSettings>().shadows = false;
        app.update();
        assert!(!written(&mut app).0.shadow_maps_enabled, "{weather:?}, not allowed");
    }
}

/// The material of the drawn ground.
fn earth(app: &mut App) -> StandardMaterial {
    let world = app.world_mut();
    let mut ground =
        world.query_filtered::<&MeshMaterial3d<StandardMaterial>, With<VisibilityRange>>();
    let Some(material) = ground.iter(world).next().map(|it| it.id()) else {
        unreachable!("no ground")
    };
    let materials = world.resource::<Assets<StandardMaterial>>();
    let Some(material) = materials.get(material) else { unreachable!("no material") };
    material.clone()
}

/// Also when it is wet from the first frame on, when the new material is still looked over.
#[test]
fn wet_ground_shines_and_dry_ground_does_not() {
    let mut app = street(13.0);
    let dry = earth(&mut app);
    assert_eq!((dry.reflectance, dry.perceptual_roughness), (0.0, 1.0));

    let mut app = App::new();
    app.add_plugins((MinimalPlugins, AssetPlugin::default(), TransformPlugin, InputPlugin))
        .init_asset::<Mesh>()
        .init_asset::<StandardMaterial>()
        .add_plugins((SimulationPlugin, ViewPlugin))
        .insert_resource(under(Weather::Rain))
        .insert_resource(Wetness(1.0));
    app.finish();
    app.cleanup();
    for _ in 0..3 {
        app.update();
    }
    let wet = earth(&mut app);
    assert_eq!((wet.reflectance, wet.perceptual_roughness), (0.5, 0.45));
}

/// The names of the drawn weather and the material of each.
fn weather_look(app: &mut App, name: &str) -> StandardMaterial {
    let world = app.world_mut();
    let mut named = world.query::<(&Name, &MeshMaterial3d<StandardMaterial>)>();
    let found = named.iter(world).find(|(it, _)| it.as_str() == name);
    let Some(id) = found.map(|(_, material)| material.id()) else { unreachable!("no {name}") };
    let materials = world.resource::<Assets<StandardMaterial>>();
    let Some(material) = materials.get(id) else { unreachable!("no material") };
    material.clone()
}

#[test]
fn the_haze_and_the_clouds_go_into_the_sky_of_the_hour() {
    for weather in [Weather::Dry, Weather::Rain] {
        let mut app = street_in(22.0, under(weather), 0.0);
        let behind = written(&mut app).2.to_linear();
        let world = app.world_mut();
        let Ok(haze) = world.query::<&DistanceFog>().single(world) else {
            unreachable!("no camera")
        };
        assert_eq!(haze.color.to_linear(), behind, "the horizon shines in {weather:?}");
        // The clouds that do not show keep nothing but what is behind them.
        for name in ["Fair clouds", "Dark clouds"] {
            let glow = weather_look(&mut app, name).emissive;
            let most = behind.to_vec3() + 1e-6;
            assert!(glow.to_vec3().cmple(most).all(), "{name} glow {glow:?} over {behind:?}");
        }
    }
}

/// Nothing lights them, so they would glow at night.
#[test]
fn rain_and_dust_are_as_dim_as_the_hour() {
    let mut blown = Day::under(Sky::of_day(weather::SEED, 1_800));
    blown.skip_to_the_next_warning();
    // The colours of `sky.rs`. The warning of the rain, with its dust, lasts under a minute.
    for (name, seconds, day, approved) in [
        ("Rain", 100, under(Weather::Rain), Color::srgb_u8(0x9e, 0xc7, 0xe0)),
        ("Dust", 20, blown, Color::srgb_u8(0xc9, 0x8b, 0x5e)),
    ] {
        let colour = |time: f32| {
            let mut app = street_after(seconds, time, day.clone(), 0.0);
            weather_look(&mut app, name).base_color.to_linear()
        };
        let (noon, night) = (colour(13.0), colour(22.0));
        assert_eq!(noon.to_vec3(), approved.to_linear().to_vec3(), "{name} by day");
        let share = night.luminance() / noon.luminance();
        assert!((0.2..0.35).contains(&share), "{name} keeps {share} of its light");
        assert!(night.alpha > 0.1, "{name} does not show");
    }
}

/// The clock of the street and the day of the weather are two, and both wait for the game.
#[test]
fn both_clocks_stand_still_while_the_game_is_paused() {
    let mut app = street(8.0);
    let read = |app: &App| {
        let day = app.world().resource::<Day>();
        (format!("{day:?}"), app.world().resource::<TimeOfDay>().hours())
    };
    let started = read(&app);
    for _ in 0..30 {
        app.update();
    }
    assert!(read(&app).0 != started.0 && read(&app).1 > started.1, "a clock does not run");
    app.world_mut().resource_mut::<Time<Virtual>>().pause();
    app.update();
    let paused = read(&app);
    for _ in 0..30 {
        app.update();
    }
    assert_eq!(read(&app), paused);
}

/// What draws the wet road: the light as written, the material of the ground and the haze.
#[derive(Clone, Copy)]
struct Scene {
    to_sun: Vec3,
    sun: Vec3,
    sky: Vec3,
    tint: Vec3,
    roughness: f32,
    reflectance: f32,
    haze_colour: Vec3,
    haze: f32,
}

fn scene(app: &mut App) -> Scene {
    let (sun, sky, _) = written(app);
    let ground = earth(app);
    let world = app.world_mut();
    let Ok(fog) = world.query::<&DistanceFog>().single(world) else { unreachable!("no camera") };
    let FogFalloff::ExponentialSquared { density } = fog.falloff else {
        unreachable!("another haze")
    };
    Scene {
        to_sun: light_at(*world.resource::<TimeOfDay>()).to_sun,
        sun: sun.color.to_linear().to_vec3() * sun.illuminance,
        sky: sky.color.to_linear().to_vec3() * sky.brightness,
        tint: ground.base_color.to_linear().to_vec3(),
        roughness: ground.perceptual_roughness,
        reflectance: ground.reflectance,
        haze_colour: fog.color.to_linear().to_vec3(),
        haze: density,
    }
}

/// Bevy 0.20.1, `F_AB`, the form without a lookup texture.
fn f_ab(roughness: f32, n_v: f32) -> Vec2 {
    let r =
        roughness * Vec4::new(-1.0, -0.0275, -0.572, 0.022) + Vec4::new(1.0, 0.0425, 1.04, -0.04);
    let a = (r.x * r.x).min((-9.28 * n_v).exp2()) * r.x + r.y;
    (Vec2::new(-1.04, 1.04) * a + Vec2::new(r.z, r.w)).max(Vec2::splat(0.000_05))
}

/// What the screen shows of the ground at `corner` with its shine, as `pbr_lighting.wesl`,
/// `pbr_ambient.wesl` and `fog.wesl` of Bevy 0.20.1 do.
fn shining(scene: &Scene, spots: &[Spot], corner: Corner, eye: Vec3) -> Vec3 {
    let Corner { at, normal, colour } = corner;
    let diffuse = colour * scene.tint;
    let view = (eye - at).normalize();
    let n_v = normal.dot(view).max(1e-4);
    let alpha = scene.roughness.clamp(0.089, 1.0).powi(2);
    let f0 = 0.16 * scene.reflectance * scene.reflectance;
    let ab = f_ab(scene.roughness, n_v);
    let from = |to_light: Vec3| {
        let half = (to_light + view).normalize();
        let n_l = normal.dot(to_light).clamp(0.0, 1.0);
        let n_h = normal.dot(half).clamp(0.0, 1.0);
        let l_h = to_light.dot(half).clamp(0.0, 1.0);
        if n_l == 0.0 {
            return Vec3::ZERO;
        }
        let k = alpha / (1.0 - n_h * n_h + (n_h * alpha).powi(2));
        let a2 = alpha * alpha;
        let lambda = |one: f32, other: f32| one * ((other - a2 * other) * other + a2).sqrt();
        let visible = 0.5 / (lambda(n_l, n_v) + lambda(n_v, n_l));
        let f90 = (f0 * 50.0 * 0.33 * 3.0).clamp(0.0, 1.0);
        let fresnel = f0 + (f90 - f0) * (1.0 - l_h).powi(5);
        let shine = k * k / PI * visible * fresnel * (1.0 + f0 * (1.0 / (ab.x + ab.y) - 1.0));
        (diffuse * burley(alpha, n_v, n_l, l_h) / PI + Vec3::splat(shine)) * n_l
    };
    let around = f_ab(1.0, n_v);
    let mirrored = (f0 * ab.x + ab.y) * (f0 * 50.0 * 0.33 * 3.0).clamp(0.0, 1.0);
    let mut total =
        scene.sun * from(scene.to_sun) + (diffuse * around.x + around.y + mirrored) * scene.sky;
    for spot in spots {
        let towards = spot.place.translation() - at;
        let square = towards.length_squared();
        let fade = (1.0 - (square / spot.light.range.powi(2)).powi(2)).clamp(0.0, 1.0).powi(2);
        let (inner, outer) = (spot.light.inner_angle.cos(), spot.light.outer_angle.cos());
        let along = spot.place.forward().dot(-towards.normalize());
        let cone = ((along - outer) / (inner - outer).max(1e-4)).clamp(0.0, 1.0).powi(2);
        let candela = spot.light.intensity / (4.0 * PI);
        total += spot.light.color.to_linear().to_vec3() * candela * fade * cone / square.max(1e-4)
            * from(towards.normalize());
    }
    let clear = (-((eye.distance(at) * scene.haze).powi(2))).exp();
    scene.haze_colour.lerp(total * Exposure::default().exposure(), clear).min(Vec3::ONE)
}

/// Soaked ground under `weather`, at each hour of the night, with no street lamp, as on the weakest
/// phone, and with the lamps of the default settings.
fn soaked_potholes_show(weather: Weather, lightness_apart: f32) {
    let [braking, coasting] = [-1.0, 0.0].map(|throttle| {
        let (speed, distance) = stopping(throttle);
        distance + REACTION * speed
    });
    // In dry air, any step of the weather would start to dry the ground.
    let seconds = if weather == Weather::Dry { 0 } else { 100 };
    let mut app = street_after(seconds, NIGHT_HOURS[0], under(weather), 1.0);
    assert_eq!(app.world().resource::<Day>().weather(), weather);
    assert_eq!(app.world().resource::<Wetness>().0, 1.0);
    let ground = ground(&mut app);
    let holes = places::<Pothole>(&mut app);
    assert_eq!(holes.len(), 5);
    let default = LightSettings::default().street_lamps;
    assert_eq!(default, 3);
    let mut weak = Vec::new();
    for hours in NIGHT_HOURS {
        app.insert_resource(TimeOfDay::new(hours));
        for allowed in [0, 1, default] {
            app.world_mut().resource_mut::<LightSettings>().street_lamps = allowed;
            let mut worst = [f32::INFINITY; 2];
            for &hole in &holes {
                for (way, sign) in WAYS {
                    for ahead in [braking, coasting, 15.0] {
                        if hidden_by_the_bike(hole, ahead) {
                            continue;
                        }
                        let eye = put_the_bike(&mut app, hole.z + sign * ahead, sign);
                        let headlamp = lamps::<Headlamp>(&mut app);
                        assert!(headlamp[0].light.intensity > 0.0, "no headlamp");
                        let spots = [headlamp, lamps::<StreetLamp>(&mut app)].concat();
                        let scene = scene(&mut app);
                        assert!(scene.reflectance == 0.5, "not soaked");
                        assert_eq!(scene.haze > 0.008, weather == Weather::Rain, "{}", scene.haze);
                        let corners = seen_around(&ground, hole, Vec2::new(0.6, 0.8), eye);
                        assert!(corners.len() >= 6, "{} corners in a hole", corners.len());
                        let [ratio, apart] =
                            contrast_of(corners.iter().map(|&it| shining(&scene, &spots, it, eye)));
                        if ratio < SIDES_APART || apart < lightness_apart {
                            weak.push(format!(
                                "{ratio} times, {apart} L* at {}, {ahead} m, {way}, {hours} h, \
                                 {allowed} lamps",
                                hole.z
                            ));
                        }
                        worst = [worst[0].min(ratio), worst[1].min(apart)];
                    }
                }
            }
            println!(
                "soaked, {weather:?}, {hours} h, {allowed} lamps: at least {} times and {} of L* \
                 apart",
                worst[0], worst[1]
            );
        }
    }
    assert!(weak.is_empty(), "{weak:#?}");
}

/// #72: rain at night never hides the road.
#[test]
fn a_pothole_shows_in_time_to_brake_in_the_rain_at_night() {
    soaked_potholes_show(Weather::Rain, LIGHTNESS_APART);
}

/// Just after a shower, the air is dry again and the ground is still soaked. This short moment is
/// under the usual bar of 5 L*: see [`SOAKED_LIGHTNESS_APART`].
#[test]
fn a_pothole_still_shows_on_soaked_ground_in_dry_air_at_night() {
    soaked_potholes_show(Weather::Dry, SOAKED_LIGHTNESS_APART);
}

/// A speed bump is yellow and never wet, so it shows against the road beside it.
#[test]
fn every_speed_bump_stands_out_from_the_road_beside_it_at_night() {
    let mut weak = Vec::new();
    for (weather, wetness) in [(Weather::Dry, 0.0), (Weather::Rain, 1.0)] {
        let mut app = street_in(22.0, under(weather), wetness);
        let ground = ground(&mut app);
        let bumps = bumps(&mut app);
        assert_eq!(bumps.len(), 3);
        let world = app.world_mut();
        let mut look = world.query_filtered::<&MeshMaterial3d<StandardMaterial>, With<Bump>>();
        let id = look.iter(world).next().map(|material| material.id()).unwrap();
        let paint = world.resource::<Assets<StandardMaterial>>().get(id).unwrap().clone();
        for allowed in [0, 1, LightSettings::default().street_lamps] {
            app.world_mut().resource_mut::<LightSettings>().street_lamps = allowed;
            let mut least = f32::INFINITY;
            for (z, corners) in &bumps {
                for (way, sign) in WAYS {
                    let eye = put_the_bike(&mut app, z + sign * 8.0, sign);
                    let spots =
                        [lamps::<Headlamp>(&mut app), lamps::<StreetLamp>(&mut app)].concat();
                    let road = scene(&mut app);
                    let bump = Scene {
                        tint: paint.base_color.to_linear().to_vec3(),
                        roughness: paint.perceptual_roughness,
                        reflectance: paint.reflectance,
                        ..road
                    };
                    let mean = |scene: &Scene, corners: Vec<Corner>| {
                        assert!(corners.len() >= 6, "{} corners at {z}", corners.len());
                        let all = corners.iter();
                        let seen = all.map(|&it| lightness(shining(scene, &spots, it, eye)));
                        seen.sum::<f32>() / corners.len() as f32
                    };
                    // The mesh of a bump has corners at its two ends only, and it is the same all
                    // along: take each of them in the lane too.
                    let towards_the_eye: Vec<Corner> = corners
                        .iter()
                        .flat_map(|&it| {
                            [-1.5, -0.75, 0.75, 1.5].map(move |x| Corner {
                                at: it.at.with_x(x),
                                colour: Vec3::ONE,
                                ..it
                            })
                        })
                        .filter(|it| it.normal.dot(eye - it.at) > 0.0)
                        .collect();
                    // Only the top 10 cm of the round bump stick out: this far to each side.
                    let radius = street::BUMP_RADIUS;
                    let half = (radius.powi(2) - (radius - 0.1).powi(2)).sqrt();
                    let middle = Vec3::new(0.0, 0.0, *z);
                    let beside: Vec<Corner> =
                        seen_around(&ground, middle, Vec2::new(1.5, half + 1.0), eye)
                            .into_iter()
                            .filter(|it| (it.at.z - z).abs() > half)
                            .collect();
                    let apart = (mean(&bump, towards_the_eye) - mean(&road, beside)).abs();
                    least = least.min(apart);
                    if apart < LIGHTNESS_APART {
                        weak.push(format!("{apart} at {z} {way}, {weather:?}, {allowed} lamps"));
                    }
                }
            }
            println!("bumps, {weather:?}, {allowed} lamps: at least {least} of L* from the road");
        }
    }
    assert!(weak.is_empty(), "{weak:#?}");
}

/// The clock stops at 22:00 and the weather goes on. Nothing else then changes the light.
#[test]
fn a_stopped_clock_keeps_the_light_of_the_hour_and_still_takes_the_weather() {
    let mut app = street(22.0);
    for _ in 0..5 {
        app.update();
    }
    let wanted = light_at(TimeOfDay::new(22.0));
    let (sun, sky, background) = written(&mut app);
    assert_eq!(
        (sun.illuminance, sky.brightness, background),
        (wanted.illuminance, wanted.sky_brightness, wanted.background)
    );
    app.insert_resource(under(Weather::Rain));
    // In the frame in which the air changes.
    app.update();
    let (sun, sky, background) = written(&mut app);
    assert!(sun.illuminance < wanted.illuminance, "{} lux", sun.illuminance);
    assert!(sky.brightness > wanted.sky_brightness, "{} cd/m2", sky.brightness);
    assert_ne!(background, wanted.background);
}

/// Without it, each post warns when its lamp hangs on it.
#[test]
fn every_lamp_post_can_hold_its_lamp_from_the_first_frame() {
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, TransformPlugin, SimulationPlugin));
    app.finish();
    app.cleanup();
    app.update();
    let world = app.world_mut();
    let mut posts = world.query_filtered::<Has<InheritedVisibility>, With<LampPost>>();
    let shown: Vec<bool> = posts.iter(world).collect();
    assert_eq!(shown, [true; 6]);
}

/// Rain dims the sun much, and the moon less: the moon is what shows the road at night.
#[test]
fn the_weather_takes_less_of_the_moon_than_of_the_sun() {
    for (weather, by_day, at_night) in
        [(Weather::Rain, 0.4, 0.75), (Weather::StrongSun, 1.25, 1.104_25)]
    {
        let mut app = street_in(13.0, under(weather), 0.0);
        let mut share = |time: f32| {
            app.insert_resource(TimeOfDay::new(time));
            app.update();
            written(&mut app).0.illuminance / light_at(TimeOfDay::new(time)).illuminance
        };
        for time in [7.0, 13.0, 17.0] {
            assert!((share(time) - by_day).abs() < 1e-3, "{weather:?}: {}", share(time));
        }
        for time in [19.0, 22.0, 3.0] {
            assert!((share(time) - at_night).abs() < 0.001, "{weather:?}: {}", share(time));
        }
        let mut before = share(17.0);
        for minute in 1..=120u8 {
            let now = share(17.0 + f32::from(minute) / 60.0);
            assert!((now - before).abs() < 0.006, "{before} then {now}");
            before = now;
        }
    }
}

/// Or they are a bright grey against the night sky.
#[test]
fn the_clouds_of_a_fair_day_fade_into_the_night() {
    // The colours of `sky.rs`.
    let cream = Color::srgb_u8(0xea, 0xdf, 0xc8).to_linear().to_vec3();
    let asphalt = Color::srgb_u8(0x4a, 0x4a, 0x4f).to_linear().to_vec3();
    for (weather, name, colour, time, strength) in [
        (Weather::Dry, "Fair clouds", cream, 13.0, 1.0),
        (Weather::Dry, "Fair clouds", cream, 22.0, 0.45),
        (Weather::Rain, "Dark clouds", asphalt, 13.0, 1.0),
        (Weather::Rain, "Dark clouds", asphalt, 22.0, 1.0),
    ] {
        let mut app = street_in(time, under(weather), 0.0);
        let behind = written(&mut app).2.to_linear().to_vec3();
        let cloud = weather_look(&mut app, name);
        let drawn = cloud.base_color.to_linear().to_vec3();
        assert!(drawn.distance(colour * strength) < 1e-5, "{name} at {time} h is {drawn}");
        let glow = cloud.emissive.to_vec3();
        assert!(glow.distance(behind * (1.0 - strength)) < 1e-5, "{name} glows {glow}");
        let world = app.world_mut();
        let mut named = world.query::<(&Name, &Visibility)>();
        let mut shown = named.iter(world).filter(|(it, _)| it.as_str() == name);
        assert!(shown.next().is_some_and(|(_, it)| *it != Visibility::Hidden), "{name}");
    }
}

/// By day the lamps cost nothing, and they are there in the frame in which the time asks for them.
#[test]
fn by_day_the_headlamp_stays_where_it_is_and_still_follows_the_time() {
    let mut app = street(13.0);
    let headlamp = |app: &mut App| lamps::<Headlamp>(app)[0];
    let place = headlamp(&mut app).place.translation();
    let started = bike_pose(&mut app).0.translation;
    app.insert_resource(Controls { throttle: 1.0, steer: 0.0 });
    for _ in 0..180 {
        app.update();
    }
    let bike = bike_pose(&mut app).0.translation;
    assert!(bike.distance(started) > 2.0, "the bike did not move from {started} to {bike}");
    assert_eq!(headlamp(&mut app).place.translation(), place, "it works by day");
    for (time, lit) in [(22.0, true), (13.0, false), (22.0, true)] {
        app.insert_resource(TimeOfDay::new(time));
        app.update();
        let lamp = headlamp(&mut app);
        assert_eq!(lamp.light.intensity > 0.0, lit, "at {time} h");
        if lit {
            let ahead = lamp.place.translation().distance(bike_pose(&mut app).0.translation);
            assert!(ahead < 1.0, "the headlamp is {ahead} m from the bike");
        }
        let posts = lamps::<StreetLamp>(&mut app);
        assert_eq!(posts.iter().any(|it| it.light.intensity > 0.0), lit, "at {time} h");
    }
}

/// A camera that draws nothing, such as one of a closed menu, chooses no lamp.
#[test]
fn a_camera_that_does_not_draw_chooses_no_lamp() {
    let mut app = street(22.0);
    app.world_mut().resource_mut::<Time<Virtual>>().pause();
    app.update();
    let far = |app: &mut App| {
        let lamp =
            lamps::<StreetLamp>(app).into_iter().find(|it| it.place.translation().z < -240.0);
        lamp.unwrap().light.intensity
    };
    assert_eq!(far(&mut app), 0.0);
    let camera = Camera { is_active: false, ..default() };
    let at = Transform::from_xyz(0.0, 4.5, -250.0);
    app.world_mut().spawn((Camera3d::default(), camera, at));
    app.update();
    assert_eq!(far(&mut app), 0.0, "a camera that is off lights a lamp");
}

#[test]
fn the_arm_and_the_head_of_each_post_reach_towards_the_road() {
    let mut app = street(13.0);
    let world = app.world_mut();
    let mut posts = world.query_filtered::<(Entity, &Transform), With<LampPost>>();
    let posts: Vec<(Entity, f32)> =
        posts.iter(world).map(|(it, at)| (it, at.translation.x)).collect();
    assert_eq!(posts.len(), 6);
    for (post, x) in posts {
        let children: Vec<Entity> = world.get::<Children>(post).unwrap().iter().collect();
        let parts: Vec<f32> = children
            .iter()
            .filter(|&&child| world.get::<Mesh3d>(child).is_some())
            .map(|&child| world.get::<Transform>(child).unwrap().translation.x)
            .collect();
        assert_eq!(parts.len(), 2, "the arm and the head");
        assert!(parts.iter().all(|&part| part * x < 0.0), "a post at {x} reaches to {parts:?}");
    }
}

/// A `Sensor`, or a shape away from the post, would let the bike ride through it.
#[test]
fn a_lamp_post_stops_what_rides_into_it() {
    let mut app = street(13.0);
    let world = app.world_mut();
    let mut posts =
        world.query_filtered::<(Has<Collider>, Has<Sensor>, &RigidBody), With<LampPost>>();
    let solid: Vec<_> =
        posts.iter(world).map(|(shape, sensor, body)| (shape, sensor, *body)).collect();
    assert_eq!(solid, [(true, false, RigidBody::Static); 6]);
    let post = places::<LampPost>(&mut app)[0];
    let relief = app.world().resource::<Shape>().0.clone();
    // Straight before the post, heading towards it.
    let z = post.z + 6.0;
    let start = Vec3::new(post.x, relief.height(post.x, z) + bike::SIZE.y / 2.0 + 0.05, z);
    let world = app.world_mut();
    let mut bikes =
        world.query_filtered::<(&mut Transform, &mut avian3d::prelude::Position), With<Bike>>();
    let Ok((mut transform, mut position)) = bikes.single_mut(world) else {
        unreachable!("not one bike")
    };
    transform.translation = start;
    position.0 = start;
    app.insert_resource(Controls { throttle: 0.3, steer: 0.0 });
    let mut fastest = 0.0f32;
    // Long enough to go far past the post, with the throttle still open.
    for _ in 0..600 {
        app.update();
        let (bike, velocity) = bike_pose(&mut app);
        fastest = fastest.max(velocity.dot(heading(&bike)));
    }
    assert!(fastest > 2.0, "the bike only reached {fastest} m/s");
    let (bike, _) = bike_pose(&mut app);
    // Its front touches the post.
    let touching = (bike::SIZE.z + POST_SIZE.z) / 2.0;
    let gap = bike.translation.z - post.z;
    assert!((touching - 0.1..touching + 0.1).contains(&gap), "the bike is {gap} m from the post");
    assert!((bike.translation.x - post.x).abs() < 0.2, "the bike went around: {bike:?}");
}

/// A post is thinner than the bike: a camera that treats it as a wall jumps in front of it.
#[test]
fn the_camera_does_not_jump_at_a_lamp_post_while_the_player_looks_aside() {
    for side in [1.0, -1.0] {
        let mut app = street(13.0);
        let look = |app: &mut App, pixels: f32| {
            app.world_mut().resource_mut::<LookInput>().mouse = Vec2::new(pixels, 0.0);
            app.update();
        };
        // About a quarter turn. A mouse that trembles then keeps the camera there.
        look(&mut app, side * 630.0);
        app.insert_resource(Controls { throttle: 0.6, steer: 0.0 });
        let mut before = None;
        let (mut step, mut aside) = (0.0f32, f32::INFINITY);
        for frame in 0..1_000 {
            look(&mut app, if frame % 2 == 0 { 0.1 } else { -0.1 });
            let (bike, _) = bike_pose(&mut app);
            let world = app.world_mut();
            let mut cameras = world.query_filtered::<&Transform, With<Camera3d>>();
            let Ok(camera) = cameras.single(world) else { unreachable!("not one camera") };
            let seen = camera.translation - bike.translation;
            // The camera needs a moment to turn.
            if frame > 200 {
                aside = aside.min(seen.x.abs());
                step = step.max(before.map_or(0.0, |before: Vec3| seen.distance(before)));
            }
            before = Some(seen);
        }
        let (bike, _) = bike_pose(&mut app);
        let posts = places::<LampPost>(&mut app);
        let passed = posts.iter().filter(|post| post.z > bike.translation.z).count();
        assert!(passed >= 2, "the bike only came to {}", bike.translation);
        assert!(aside > 5.0, "the camera looks aside from only {aside} m");
        assert!(step < 0.5, "the camera jumps {step} m in one frame, on side {side}");
    }
}

/// Or every lamp counts as changed in every frame, and Bevy extracts it again.
#[test]
fn by_day_no_lamp_is_written() {
    let mut app = street(13.0);
    let written = |app: &mut App| {
        let world = app.world_mut();
        let mut lamps = world.query::<(Entity, Ref<SpotLight>, Ref<Visibility>)>();
        let mut ticks: Vec<_> = lamps
            .iter(world)
            .map(|(lamp, light, seen)| (lamp, light.last_changed(), seen.last_changed()))
            .collect();
        ticks.sort_by_key(|&(lamp, ..)| lamp);
        ticks
    };
    let before = written(&mut app);
    assert_eq!(before.len(), 7);
    app.insert_resource(Controls { throttle: 1.0, steer: 0.0 });
    for _ in 0..30 {
        app.update();
        assert_eq!(written(&mut app), before, "a lamp was written by day");
    }
}

/// What is left of a shower counts as none, or a dry street would stay a little off for ever.
#[test]
fn after_the_rain_the_light_is_exactly_that_of_the_hour_again() {
    let mut app = street_in(13.0, under(Weather::Rain), 1.0);
    app.world_mut().resource_mut::<Time<Virtual>>().unpause();
    app.insert_resource(under(Weather::Dry));
    for _ in 0..4 * 150 {
        app.update();
    }
    app.world_mut().resource_mut::<Time<Virtual>>().pause();
    app.insert_resource(TimeOfDay::new(13.0));
    app.update();
    let wanted = light_at(TimeOfDay::new(13.0));
    let (sun, sky, background) = written(&mut app);
    assert_eq!(
        (sun.illuminance, sky.brightness, background),
        (wanted.illuminance, wanted.sky_brightness, wanted.background)
    );
}

/// The haze and the clouds take the light of the same frame, and not of the one before.
#[test]
fn the_haze_and_the_clouds_follow_the_light_in_the_same_frame() {
    let mut app = street_in(22.0, under(Weather::Rain), 1.0);
    app.insert_resource(TimeOfDay::new(13.0));
    app.update();
    let behind = written(&mut app).2.to_linear();
    let world = app.world_mut();
    let haze = world.query::<&DistanceFog>().single(world).unwrap().color.to_linear();
    assert_eq!(haze, behind, "the haze is a frame late");
    let cloud = weather_look(&mut app, "Fair clouds").emissive.to_vec3();
    // No fair cloud shows in the rain, so it glows as what is behind it.
    assert!(cloud.distance(behind.to_vec3()) < 1e-5, "{cloud}: the clouds are a frame late");
}

/// The rain takes the hour of the same frame, while the clock runs.
#[test]
fn the_rain_follows_the_clock_in_the_same_frame() {
    let mut app = street_in(18.5, under(Weather::Rain), 1.0);
    app.world_mut().resource_mut::<Time<Virtual>>().unpause();
    for _ in 0..3 {
        app.update();
    }
    let now = app.world().resource::<TimeOfDay>().hours();
    assert!(now > 18.5, "the clock does not run");
    let running = weather_look(&mut app, "Rain").base_color.to_linear().to_vec3();
    app.world_mut().resource_mut::<Time<Virtual>>().pause();
    app.insert_resource(TimeOfDay::new(now));
    app.update();
    let stopped = weather_look(&mut app, "Rain").base_color.to_linear().to_vec3();
    assert_eq!(running, stopped);
}

/// The other bounds on the headlamp are ratios, which a weak lamp passes too.
#[test]
fn the_headlamp_adds_its_share_to_the_road_at_the_braking_distance() {
    let mut app = street(22.0);
    let relief = app.world().resource::<Shape>().0.clone();
    let eye = put_the_bike(&mut app, -20.0 - 150.0, 1.0);
    let headlamp = lamps::<Headlamp>(&mut app);
    let night = light_at(TimeOfDay::new(22.0));
    // In the lane beside the driver, who hides the middle.
    let z = -170.0 - 7.0;
    let at = Vec3::new(1.0, relief.height(1.0, z), z);
    let road = Corner { at, normal: Vec3::Y, colour: DUST.to_linear().to_vec3() };
    let adds =
        luminance(lit(&night, &headlamp, road, eye)) / luminance(lit(&night, &[], road, eye)) - 1.0;
    println!("the headlamp adds {adds} of the night to the road 7 m ahead");
    assert!(adds > HEADLAMP_ADDS, "only {adds}");
}

/// The headlamp adds 0.231 of the night there. About 0.7 of that is the least that passes.
const HEADLAMP_ADDS: f32 = 0.16;
