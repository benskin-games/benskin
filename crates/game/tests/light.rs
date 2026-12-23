//! Checks the light of the day without a window.

use std::{
    f32::consts::PI,
    time::{Duration, Instant},
};

use benskin::{
    SimulationPlugin,
    ground::Ground,
    light::{
        Light, LightPlugin, LightSettings, TimeOfDay, exaggerate, exaggerate_mesh, light_at, matte,
        start_time,
    },
    props::PropsViewPlugin,
    street::{self, Bump},
    view::ViewPlugin,
};
use benskin_sim::tariffs::Tariffs;
use bevy::{
    input::InputPlugin,
    light::{CascadeShadowConfig, DirectionalLightShadowMap, GlobalAmbientLight},
    log::LogPlugin,
    mesh::VertexAttributeValues,
    prelude::*,
    render::{RenderPlugin, settings::WgpuSettings},
    time::TimeUpdateStrategy,
    winit::WinitPlugin,
};

/// Below the longest step that the clock of the game accepts.
const FRAME: Duration = Duration::from_millis(200);
/// The rider must tell the two sides of a bump apart at least this well.
const READABLE: f32 = 1.3;

/// `sky_day` of the approved palette.
const SKY_DAY: Color = Color::srgb_u8(0x9e, 0xc7, 0xe0);

/// Every quarter of an hour of daylight.
fn quarters() -> impl Iterator<Item = TimeOfDay> {
    (28..=68u8).map(|quarter| TimeOfDay::new(f32::from(quarter) / 4.0))
}

/// The share of the sky's light that a matte surface gives back.
///
/// Bevy 0.20.1, `bevy_pbr/src/render/pbr_ambient.wesl`, multiplies the ambient light by
/// `EnvBRDFApprox(diffuse_color, F_AB(1.0, NdotV))`. Without the `dfg_lut` feature, which the game
/// leaves off, the factor of the colour in it is this constant for every `NdotV`.
const SKY_SHARE: f32 = 0.452;

/// Brightness of a surface with this normal, out of any shadow: a Lambert sun and the sky.
fn brightness(light: &Light, normal: Vec3) -> f32 {
    let sunlight = light.illuminance * normal.dot(light.to_sun).max(0.0) / PI;
    sunlight + SKY_SHARE * light.sky_brightness
}

/// How much two sides of a bump differ: 5 degrees towards the rider, and 5 degrees away.
fn contrast(light: &Light, shade: impl Fn(Vec3) -> Vec3) -> f32 {
    let (sine, cosine) = 5.0_f32.to_radians().sin_cos();
    // The rider looks towards -z.
    let [facing, away] = [sine, -sine].map(|z| brightness(light, shade(Vec3::new(0.0, cosine, z))));
    facing.max(away) / facing.min(away)
}

#[test]
fn a_time_in_hours_and_minutes_is_read() {
    let read = ["13:00", "8:30", "00:00", "23:59"]
        .map(|text| TimeOfDay::parse(text).map(TimeOfDay::hours));
    assert_eq!(read, [Some(13.0), Some(8.5), Some(0.0), Some(23.0 + 59.0 / 60.0)]);
}

#[test]
fn a_text_that_is_not_a_time_is_refused() {
    for text in ["25:00", "24:00", "12:75", "noon", "", "13", "13:0", "+8:00", "8:30:00", ":30"] {
        assert_eq!(TimeOfDay::parse(text), None, "{text:?} was read");
    }
}

#[test]
fn a_game_without_a_chosen_time_starts_at_eight() {
    let arguments = ["benskin", "--velopack-first-run"].map(String::from);
    assert_eq!(start_time(arguments, None).map(TimeOfDay::hours), Ok(8.0));
}

#[test]
fn the_time_option_wins_over_the_time_built_in() {
    let arguments = ["benskin", "--other", "--time", "13:00"].map(String::from);
    assert_eq!(start_time(arguments, Some("9:00")).map(TimeOfDay::hours), Ok(13.0));
}

#[test]
fn a_time_can_be_built_in_for_a_browser() {
    assert_eq!(start_time([], Some("15:30")).map(TimeOfDay::hours), Ok(15.5));
}

#[test]
fn a_wrong_start_time_is_refused_with_its_text() {
    let arguments = ["benskin", "--time", "noon"].map(String::from);
    assert_eq!(start_time(arguments, None), Err("noon".into()));
}

#[test]
fn the_time_option_without_a_value_is_refused() {
    let arguments = ["benskin", "--time"].map(String::from);
    assert_eq!(start_time(arguments, Some("9:00")), Err(String::new()));
    assert_eq!(start_time(["--time".into(), "9".into()], None), Err("9".into()));
}

#[test]
fn the_time_option_takes_its_value_after_an_equals_sign() {
    let arguments = ["benskin", "--time=13:00"].map(String::from);
    assert_eq!(start_time(arguments, Some("9:00")).map(TimeOfDay::hours), Ok(13.0));
}

#[test]
fn an_empty_built_in_time_is_not_set() {
    assert_eq!(start_time([], Some("")).map(TimeOfDay::hours), Ok(8.0));
}

#[test]
fn an_option_that_only_starts_like_the_time_option_is_ignored() {
    let arguments = ["benskin", "--timeout", "noon"].map(String::from);
    assert_eq!(start_time(arguments, None).map(TimeOfDay::hours), Ok(8.0));
}

#[test]
fn the_day_passes_without_a_jump() {
    let minutes: Vec<_> = (7 * 60..=17 * 60u16)
        .map(|minute| light_at(TimeOfDay::new(f32::from(minute) / 60.0)))
        .collect();
    let (first, last) = (minutes[0], minutes[minutes.len() - 1]);
    assert!(first.to_sun.distance(last.to_sun) > 1.0, "the sun does not move");
    for pair in minutes.windows(2) {
        let [before, after] = [pair[0], pair[1]];
        assert!((after.to_sun.length() - 1.0).abs() < 1e-4);
        assert!(before.to_sun.distance(after.to_sun) < 0.01);
        assert!((after.illuminance / before.illuminance - 1.0).abs() < 0.02);
        assert!((after.sky_brightness - before.sky_brightness).abs() < 5.0);
        for colour in [
            |light: Light| light.sky_color,
            |light: Light| light.sun_color,
            |light: Light| light.background,
        ] {
            let [before, after] = [before, after].map(|light| colour(light).to_linear().to_vec3());
            assert!(before.distance(after) < 0.01, "{before} then {after}");
        }
    }
}

#[test]
fn the_day_has_the_approved_sky_behind_and_a_neutral_sun() {
    for time in quarters() {
        let light = light_at(time);
        assert_eq!(light.background, SKY_DAY, "at {} h", time.hours());
        let sun = light.sun_color.to_linear();
        assert!(sun.red > 0.0 && sun.red == sun.green && sun.green == sun.blue, "{sun:?}");
    }
}

#[test]
fn the_sun_rises_on_the_right_stays_ahead_and_sets_on_the_left() {
    let [morning, noon, evening] =
        [7.0, 12.0, 17.0].map(|hours| light_at(TimeOfDay::new(hours)).to_sun);
    assert!(morning.x > 0.9 && evening.x < -0.9, "{morning} then {evening}");
    assert!(quarters().all(|time| light_at(time).to_sun.z < 0.0));
    assert!((noon.y - 30f32.to_radians().sin()).abs() < 1e-4, "noon sun at {noon}");
}

#[test]
fn the_light_holds_outside_the_day() {
    let at = |hours| light_at(TimeOfDay::new(hours));
    assert!(at(7.0).illuminance > 0.0);
    assert_eq!((at(0.0).to_sun, at(23.0).to_sun), (at(7.0).to_sun, at(17.0).to_sun));
}

#[test]
fn bumps_stay_readable_all_day_without_shadows() {
    for time in quarters() {
        let ratio = contrast(&light_at(time), exaggerate);
        assert!(ratio >= READABLE, "{ratio} at {} h", time.hours());
    }
}

/// The light and the shading before this change, which did not move with the time. For the same
/// two slopes of 5 degrees, towards the rider and away, they stay under the bar: the bar tells
/// them apart from the new ones. It says nothing about other slopes, shadows or shine.
#[test]
fn the_former_light_does_not_reach_the_readability_bar() {
    let former = Light {
        to_sun: Vec3::new(20.0, 40.0, 10.0).normalize(),
        sun_color: Color::WHITE,
        illuminance: 4_000.0,
        sky_color: Color::WHITE,
        sky_brightness: 400.0,
        background: Color::BLACK,
    };
    let ratio = contrast(&former, |normal| normal);
    assert!(ratio < READABLE, "{ratio}");
}

#[test]
fn shade_is_never_black() {
    for time in quarters() {
        let light = light_at(time);
        let sunlit = brightness(&light, Vec3::Y);
        // A surface that faces away from the sun gets the sky alone.
        let shade = brightness(&light, -light.to_sun);
        assert!(shade > 0.0);
        assert!(shade >= sunlit / 4.0, "{shade} against {sunlit} at {} h", time.hours());
    }
}

#[test]
fn level_ground_keeps_a_steady_brightness() {
    let level: Vec<f32> = quarters()
        .filter(|time| (8.0..=16.0).contains(&time.hours()))
        .map(|time| brightness(&light_at(time), Vec3::Y))
        .collect();
    assert_eq!(level.len(), 33, "not every quarter from 08:00 to 16:00");
    let darkest = level.iter().copied().fold(f32::INFINITY, f32::min);
    let brightest = level.iter().copied().fold(0.0, f32::max);
    assert!(darkest > 0.0 && brightest <= darkest * 1.05, "{darkest} to {brightest}");
}

#[test]
fn exaggeration_keeps_unit_length_and_a_vertical_normal() {
    assert_eq!(exaggerate(Vec3::Y), Vec3::Y);
    let slope = exaggerate(Vec3::new(0.3, 0.9, -0.2).normalize());
    assert!((slope.length() - 1.0).abs() < 1e-5, "{slope}");
}

#[test]
fn exaggeration_makes_a_slope_two_and_a_half_times_steeper() {
    let tilted = exaggerate(Vec3::new(0.1, 1.0, -0.2).normalize());
    assert!((tilted.x / tilted.y - 0.25).abs() < 1e-5, "{tilted}");
    assert!((tilted.z / tilted.y + 0.5).abs() < 1e-5, "{tilted}");
}

fn normals(mesh: &Mesh) -> Vec<Vec3> {
    let Some(VertexAttributeValues::Float32x3(normals)) = mesh.attribute(Mesh::ATTRIBUTE_NORMAL)
    else {
        unreachable!()
    };
    normals.iter().copied().map(Vec3::from).collect()
}

#[test]
fn a_turned_mesh_is_exaggerated_from_the_vertical_of_the_world() {
    let rotation = Quat::from_rotation_z(PI / 2.0);
    let plain = Mesh::from(Cylinder::new(3.0, 8.0));
    let shaded = exaggerate_mesh(plain.clone(), rotation);
    for (before, after) in normals(&plain).into_iter().zip(normals(&shaded)) {
        let wanted = exaggerate(rotation * before);
        assert!((rotation * after).distance(wanted) < 1e-4, "{before} became {after}");
    }
}

#[test]
fn a_matte_material_reflects_nothing() {
    let material = matte(Color::srgb(0.2, 0.4, 0.6));
    assert_eq!(
        (material.base_color, material.perceptual_roughness, material.reflectance),
        (Color::srgb(0.2, 0.4, 0.6), 1.0, 0.0)
    );
}

fn light_app(start: TimeOfDay) -> App {
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, LightPlugin))
        .insert_resource(TimeUpdateStrategy::ManualDuration(FRAME))
        .insert_resource(start);
    app.finish();
    app.cleanup();
    app.update();
    app
}

fn run(app: &mut App, frames: u32) {
    for _ in 0..frames {
        app.update();
    }
}

fn hours(app: &App) -> f32 {
    app.world().resource::<TimeOfDay>().hours()
}

/// The only directional light of the world.
fn sun(app: &mut App) -> (DirectionalLight, Transform, CascadeShadowConfig) {
    let world = app.world_mut();
    let mut suns = world.query::<(&DirectionalLight, &Transform, &CascadeShadowConfig)>();
    let Ok((light, transform, cascades)) = suns.single(world) else { unreachable!("not one sun") };
    (*light, *transform, cascades.clone())
}

#[test]
fn the_clock_moves_at_the_speed_of_the_working_day() {
    let mut app = light_app(TimeOfDay::new(8.0));
    let before = hours(&app);
    run(&mut app, 500);
    // The rules define only the length of a working day. The game shows it as 07:00 to 22:00.
    let day = Tariffs::shipped().unwrap().time.day as f32;
    let wanted = 500.0 * FRAME.as_secs_f32() * 15.0 / day;
    assert!((hours(&app) - before - wanted).abs() < 1e-3, "{}, not {wanted}", hours(&app) - before);
}

#[test]
fn the_light_moves_with_the_clock() {
    let mut app = light_app(TimeOfDay::new(8.0));
    // Two minutes of play: an hour on the street.
    run(&mut app, 600);
    let now = *app.world().resource::<TimeOfDay>();
    assert!(now.hours() > 8.9, "the clock is at {} h", now.hours());
    let wanted = light_at(now);
    let (light, transform, _) = sun(&mut app);
    assert!(transform.forward().distance(-wanted.to_sun) < 1e-4, "{:?}", transform.forward());
    assert_eq!(light.illuminance, wanted.illuminance);
}

#[test]
fn the_clock_stops_while_the_game_is_paused() {
    let mut app = light_app(TimeOfDay::new(8.0));
    run(&mut app, 10);
    app.world_mut().resource_mut::<Time<Virtual>>().pause();
    app.update();
    let paused_at = hours(&app);
    assert!(paused_at > 8.0, "the clock did not move");
    run(&mut app, 10);
    assert_eq!(hours(&app), paused_at);
}

#[test]
fn the_clock_stops_at_five_in_the_evening() {
    let mut app = light_app(TimeOfDay::new(16.999));
    run(&mut app, 100);
    assert_eq!(hours(&app), 17.0);
}

#[test]
fn a_later_chosen_time_stays() {
    let mut app = light_app(TimeOfDay::new(21.0));
    run(&mut app, 10);
    assert_eq!(hours(&app), 21.0);
    assert_eq!(sun(&mut app).0.illuminance, light_at(TimeOfDay::new(17.0)).illuminance);
}

#[test]
fn the_world_takes_the_light_of_the_chosen_time() {
    let mut app = light_app(TimeOfDay::new(13.0));
    let wanted = light_at(*app.world().resource::<TimeOfDay>());
    let (light, transform, _) = sun(&mut app);
    assert!(transform.forward().distance(-wanted.to_sun) < 1e-4, "{:?}", transform.forward());
    assert_eq!((light.illuminance, light.color), (wanted.illuminance, wanted.sun_color));
    let sky = app.world().resource::<GlobalAmbientLight>();
    assert_eq!((sky.brightness, sky.color), (wanted.sky_brightness, wanted.sky_color));
    assert_eq!(app.world().resource::<ClearColor>().0, wanted.background);
}

#[test]
fn shadows_start_at_their_default_quality() {
    let mut app = light_app(TimeOfDay::new(8.0));
    let (light, _, cascades) = sun(&mut app);
    assert!(light.shadow_maps_enabled);
    assert_eq!(cascades.bounds, [40.0]);
    assert_eq!(app.world().resource::<DirectionalLightShadowMap>().size, 2048);
}

#[test]
fn a_change_of_the_settings_reaches_the_light() {
    let mut app = light_app(TimeOfDay::new(8.0));
    let mut settings = app.world_mut().resource_mut::<LightSettings>();
    settings.shadows = false;
    settings.shadow_map_size = 1024;
    settings.shadow_distance = 25.0;
    app.update();
    let (light, _, cascades) = sun(&mut app);
    assert!(!light.shadow_maps_enabled);
    assert_eq!(cascades.bounds, [25.0]);
    assert_eq!(app.world().resource::<DirectionalLightShadowMap>().size, 1024);
}

#[test]
fn a_distance_of_nothing_does_not_stop_the_game() {
    let mut app = light_app(TimeOfDay::new(8.0));
    app.world_mut().resource_mut::<LightSettings>().shadow_distance = 0.0;
    app.update();
    assert!(sun(&mut app).2.bounds[0] > 0.0);
}

/// The street with everything that the player sees.
fn street() -> App {
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, AssetPlugin::default(), TransformPlugin, InputPlugin))
        .init_asset::<Mesh>()
        .init_asset::<StandardMaterial>()
        .add_plugins((SimulationPlugin, ViewPlugin));
    app.finish();
    app.cleanup();
    app.update();
    app.update();
    app
}

#[test]
fn one_sun_lights_the_street() {
    let mut app = street();
    let world = app.world_mut();
    assert_eq!(world.query::<&DirectionalLight>().iter(world).count(), 1);
    assert!(world.get_resource::<LightSettings>().is_some(), "not the sun of the day");
}

#[test]
fn nothing_on_the_street_shines() {
    let mut app = street();
    // A loaded model brings its own material later, with the shine of Bevy.
    let loaded = StandardMaterial {
        base_color: Color::srgb(0.6, 0.4, 0.2),
        base_color_texture: Some(Handle::default()),
        ..default()
    };
    let mut materials = app.world_mut().resource_mut::<Assets<StandardMaterial>>();
    let later = materials.add(loaded.clone());
    run(&mut app, 2);
    let materials = app.world().resource::<Assets<StandardMaterial>>();
    let shine: Vec<(f32, f32)> = materials
        .iter()
        .map(|(_, material)| (material.reflectance, material.perceptual_roughness))
        .collect();
    // The ground, the client, the three kinds of thing on the road and the model, at least.
    assert!(shine.len() >= 6, "{} materials", shine.len());
    assert!(shine.iter().all(|&shine| shine == (0.0, 1.0)), "{shine:?}");
    let shown = materials.get(&later).unwrap();
    assert_eq!(
        (shown.base_color, &shown.base_color_texture),
        (loaded.base_color, &loaded.base_color_texture)
    );
}

/// Loads the real bench, with the plugins of Bevy but no window and no graphics card.
#[test]
fn the_bench_model_does_not_shine() {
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
        PropsViewPlugin,
        LightPlugin,
    ));
    app.finish();
    app.cleanup();
    // The textured material of the model, once it is loaded.
    let model = |app: &App| {
        let materials = app.world().resource::<Assets<StandardMaterial>>();
        let mut textured =
            materials.iter().filter(|(_, material)| material.base_color_texture.is_some());
        textured.next().map(|(_, material)| material.reflectance)
    };
    let start = Instant::now();
    while model(&app).is_none() && start.elapsed() < Duration::from_secs(20) {
        app.update();
        std::thread::sleep(Duration::from_millis(5));
    }
    app.update();
    assert_eq!(model(&app), Some(0.0));
}

#[test]
fn the_ground_is_shaded_as_if_it_were_steeper() {
    let mut app = street();
    let world = app.world_mut();
    let mut pieces = world.query_filtered::<&Mesh3d, With<Ground>>();
    let meshes = world.resource::<Assets<Mesh>>();
    let slope = |normal: Vec3| normal.xz().length() / normal.y;
    let (mut shaded, mut real) = (0.0, 0.0);
    for piece in pieces.iter(world) {
        let mesh = meshes.get(&piece.0).unwrap();
        let normals = normals(mesh);
        let indices: Vec<usize> = mesh.indices().unwrap().iter().collect();
        for (triangle, corners) in mesh.triangles().unwrap().zip(indices.chunks(3)) {
            let face = triangle.normal().unwrap();
            // The hanging edges are the only triangles that do not face up.
            if face.y > 0.5 {
                real += slope(*face);
                shaded += corners.iter().map(|&corner| slope(normals[corner])).sum::<f32>() / 3.0;
            }
        }
    }
    assert!(shaded > 2.0 * real && shaded < 3.0 * real, "{shaded} for {real}");
}

#[test]
fn the_speed_bump_is_shaded_as_if_it_were_steeper() {
    let mut app = street();
    let world = app.world_mut();
    let mut bumps = world.query_filtered::<&Mesh3d, With<Bump>>();
    let bump = bumps.iter(world).next().unwrap().0.clone();
    let shown = normals(world.resource::<Assets<Mesh>>().get(&bump).unwrap());
    let cylinder = Cylinder::new(street::BUMP_RADIUS, street::BUMP_LENGTH);
    let turned = Quat::from_rotation_z(PI / 2.0);
    let wanted = exaggerate_mesh(cylinder.mesh().resolution(96).into(), turned);
    assert_eq!(shown, normals(&wanted));
}
