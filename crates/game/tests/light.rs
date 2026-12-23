//! Checks the light of the day without a window.

use std::{
    f32::consts::PI,
    time::{Duration, Instant},
};

use benskin::{
    SimulationPlugin, bike,
    ground::{Ground, Shape},
    hazard::Pothole,
    light::{
        Light, LightPlugin, LightSettings, TimeOfDay, WeatherLight, exaggerate, exaggerate_mesh,
        light_at, matte, show_slope, start_time,
    },
    props::PropsViewPlugin,
    street::{self, Bump},
    view::ViewPlugin,
};
use benskin_sim::{relief::Relief, tariffs::Tariffs};
use bevy::{
    camera::{Exposure, visibility::VisibilityRange},
    input::InputPlugin,
    light::{CascadeShadowConfig, DirectionalLightShadowMap, GlobalAmbientLight, NotShadowCaster},
    log::LogPlugin,
    mesh::VertexAttributeValues,
    prelude::*,
    render::{RenderPlugin, settings::WgpuSettings},
    time::TimeUpdateStrategy,
    winit::WinitPlugin,
};

/// Below the longest step that the clock of the game accepts.
const FRAME: Duration = Duration::from_millis(200);
/// The fixed light of #84: from the ground to its sun, then the sunlight in lux and the sky in
/// cd/m².
const FIXED_TO_SUN: Vec3 = Vec3::new(18.0, 18.0, 28.0);
const FIXED_SUNLIGHT: f32 = 4_900.0;
const FIXED_SKY: f32 = 250.0;
/// The roughness of the ground and of the speed bump with that light.
const FIXED_GROUND_ROUGHNESS: f32 = 1.0;
const FIXED_BUMP_ROUGHNESS: f32 = 0.5;
/// The share of the sky's light that a matte surface gives back. Bevy 0.20.1,
/// `bevy_pbr/src/render/pbr_ambient.wesl`, multiplies the ambient light by
/// `EnvBRDFApprox(diffuse_color, F_AB(1.0, NdotV))`. Without the `dfg_lut` feature, which the game
/// leaves off, the factor of the colour in it is this constant.
const SKY_SHARE: f32 = 0.452;

/// `sky_day` of the approved palette.
const SKY_DAY: Color = Color::srgb_u8(0x9e, 0xc7, 0xe0);

/// Every quarter of an hour of daylight.
fn quarters() -> impl Iterator<Item = TimeOfDay> {
    (28..=68u8).map(|quarter| TimeOfDay::new(f32::from(quarter) / 4.0))
}

/// How bright the camera sees ground that faces along `normal`, in the measure of #84: at 1, in
/// its own colour.
fn seen(light: &Light, normal: Vec3) -> f32 {
    let sunlight = light.illuminance * normal.dot(light.to_sun).max(0.0) / PI;
    (sunlight + light.sky_brightness) * Exposure::default().exposure()
}

/// The fixed light of #84.
fn fixed_light() -> Light {
    Light {
        to_sun: FIXED_TO_SUN.normalize(),
        sun_color: Color::WHITE,
        illuminance: FIXED_SUNLIGHT,
        sky_color: Color::WHITE,
        sky_brightness: FIXED_SKY,
        background: Color::BLACK,
    }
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
fn a_wrong_built_in_time_starts_at_eight() {
    assert_eq!(start_time([], Some("noon")).map(TimeOfDay::hours), Ok(8.0));
}

#[test]
fn the_day_passes_without_a_jump() {
    let minutes: Vec<_> = (7 * 60..=17 * 60u16)
        .map(|minute| light_at(TimeOfDay::new(f32::from(minute) / 60.0)))
        .collect();
    let (first, last) = (minutes[0], minutes[minutes.len() - 1]);
    // The sun turns by 15 degrees from 07:00 to 17:00, on a circle as wide as its level part.
    let turned = 2.0 * first.to_sun.xz().length() * 7.5f32.to_radians().sin();
    let moved = first.to_sun.distance(last.to_sun);
    assert!((moved - turned).abs() < 1e-4, "the sun moves by {moved}, not {turned}");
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

/// Where the sun stands around the vertical: degrees to the right of straight behind a rider who
/// looks towards -z.
fn right_of_behind(to_sun: Vec3) -> f32 {
    to_sun.x.atan2(to_sun.z).to_degrees()
}

#[test]
fn the_sun_turns_from_forty_five_to_thirty_degrees_right_of_behind() {
    for time in quarters() {
        let wanted = 45.0 - 1.5 * (time.hours() - 7.0);
        let turned = right_of_behind(light_at(time).to_sun);
        assert!((turned - wanted).abs() < 1e-3, "{turned}, not {wanted}, at {} h", time.hours());
    }
}

#[test]
fn the_sun_keeps_the_height_and_the_strength_of_the_fixed_light() {
    let fixed = fixed_light();
    for time in quarters() {
        let light = light_at(time);
        assert!((light.to_sun.y - fixed.to_sun.y).abs() < 1e-6, "{}", light.to_sun);
        assert_eq!(
            (light.illuminance, light.sky_brightness),
            (fixed.illuminance, fixed.sky_brightness)
        );
    }
}

#[test]
fn the_light_goes_on_into_the_night() {
    let at = |hours| light_at(TimeOfDay::new(hours));
    assert!(at(22.0).illuminance > 0.0 && at(22.0).illuminance < at(17.0).illuminance / 2.0);
    // The moon comes back towards the side of the morning sun.
    assert!(right_of_behind(at(22.0).to_sun) > right_of_behind(at(17.0).to_sun));
    assert_eq!(at(22.0).background, Color::srgb_u8(0x1b, 0x23, 0x40));
}

/// In the simple measure of #84: a Lambert sun and the whole sky. The shader differs.
#[test]
fn level_ground_shows_its_colours_all_day() {
    for time in quarters() {
        let level = seen(&light_at(time), Vec3::Y);
        assert!((level - 1.0).abs() < 0.05, "{level} at {} h", time.hours());
    }
}

/// In the simple measure of #84: a Lambert sun and the whole sky. The shader differs.
#[test]
fn no_slope_turns_black_at_any_hour() {
    for time in quarters() {
        let light = light_at(time);
        // The steepest slope that the ground can show, turned away from the sun.
        let away = show_slope(-light.to_sun.xz().normalize() * 1_000.0);
        let darkest = seen(&light, away);
        assert!(darkest > 0.35, "{darkest} at {} h", time.hours());
    }
}

/// The sky alone gives about 0.13 of what level ground gets.
#[test]
fn shade_is_not_black() {
    for time in quarters() {
        let light = light_at(time);
        let sky = SKY_SHARE * light.sky_brightness;
        let level = light.illuminance * light.to_sun.y / PI + sky;
        assert!(sky > 0.1 * level, "{} at {} h", sky / level, time.hours());
    }
}

#[test]
fn exaggeration_keeps_unit_length_and_a_vertical_normal() {
    assert_eq!(exaggerate(Vec3::Y), Vec3::Y);
    let slope = exaggerate(Vec3::new(0.3, 0.9, -0.2).normalize());
    assert!((slope.length() - 1.0).abs() < 1e-5, "{slope}");
}

#[test]
fn a_gentle_slope_shows_about_eight_times_steeper() {
    let shown = show_slope(Vec2::new(0.0005, -0.001));
    assert!((shown.x / shown.y - 0.004).abs() < 1e-5, "{shown}");
    assert!((shown.z / shown.y + 0.008).abs() < 1e-5, "{shown}");
}

#[test]
fn no_slope_shows_steeper_than_the_limit() {
    let shown = show_slope(Vec2::new(3.0, -4.0));
    let steepness = shown.xz().length() / shown.y;
    assert!((steepness - 0.45).abs() < 1e-3, "{steepness}");
}

#[test]
fn a_face_of_a_shape_follows_the_rule_of_the_ground() {
    let real = Vec3::new(0.1, 1.0, -0.2);
    assert!(exaggerate(real.normalize()).distance(show_slope(Vec2::new(0.1, -0.2))) < 1e-6);
}

#[test]
fn a_wall_or_a_face_below_stays_as_it_is() {
    let faces = [
        Vec3::X,
        Vec3::Z,
        Vec3::NEG_Y,
        Vec3::new(1.0, 1e-7, 0.0),
        Vec3::new(1.0, -1e-7, 0.0),
        Vec3::new(0.1, -1.0, 0.1),
        // Steeper than any slope can show.
        Vec3::new(1.0, 1.0, 0.0),
    ];
    for face in faces.map(Vec3::normalize) {
        let shown = exaggerate(face);
        assert!(shown.distance(face) < 1e-6, "{face} became {shown}");
    }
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
        (Color::srgb(0.2, 0.4, 0.6), 0.5, 0.0)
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
fn the_clock_stops_at_ten_at_night() {
    let mut app = light_app(TimeOfDay::new(21.999));
    run(&mut app, 100);
    assert_eq!(hours(&app), 22.0);
}

#[test]
fn a_later_chosen_time_stays() {
    let mut app = light_app(TimeOfDay::new(23.0));
    run(&mut app, 10);
    assert_eq!(hours(&app), 23.0);
    assert_eq!(sun(&mut app).0.illuminance, light_at(TimeOfDay::new(23.0)).illuminance);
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

/// Only a strong sun casts them: they cost a second drawing of the street.
#[test]
fn shadows_start_at_their_default_quality() {
    let mut app = light_app(TimeOfDay::new(8.0));
    assert!(!sun(&mut app).0.shadow_maps_enabled, "shadows on an ordinary day");
    app.world_mut().resource_mut::<WeatherLight>().hard_shadows = true;
    app.update();
    let (light, _, cascades) = sun(&mut app);
    assert!(light.shadow_maps_enabled);
    assert_eq!(cascades.bounds, [25.0]);
    assert_eq!(app.world().resource::<DirectionalLightShadowMap>().size, 1024);
}

#[test]
fn a_change_of_the_settings_reaches_the_light() {
    let mut app = light_app(TimeOfDay::new(8.0));
    app.world_mut().resource_mut::<WeatherLight>().hard_shadows = true;
    let mut settings = app.world_mut().resource_mut::<LightSettings>();
    settings.shadows = false;
    settings.shadow_map_size = 2048;
    settings.shadow_distance = 40.0;
    app.update();
    let (light, _, cascades) = sun(&mut app);
    assert!(!light.shadow_maps_enabled, "a strong sun casts shadows that are not allowed");
    assert_eq!(cascades.bounds, [40.0]);
    assert_eq!(app.world().resource::<DirectionalLightShadowMap>().size, 2048);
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
        // Not the default of Bevy, which is what the game gives it.
        perceptual_roughness: 0.9,
        ..default()
    };
    let mut materials = app.world_mut().resource_mut::<Assets<StandardMaterial>>();
    let later = materials.add(loaded.clone());
    run(&mut app, 2);
    let materials = app.world().resource::<Assets<StandardMaterial>>();
    let shine: Vec<f32> = materials.iter().map(|(_, material)| material.reflectance).collect();
    // The ground, the client, the three kinds of thing on the road and the model, at least.
    assert!(shine.len() >= 6, "{} materials", shine.len());
    assert!(shine.iter().all(|&shine| shine == 0.0), "{shine:?}");
    let shown = materials.get(&later).unwrap();
    assert_eq!(shown.perceptual_roughness, 0.5);
    assert_eq!(
        (shown.base_color, &shown.base_color_texture),
        (loaded.base_color, &loaded.base_color_texture)
    );
}

#[test]
fn the_ground_is_rough_and_everything_else_half_rough() {
    let mut app = street();
    assert_eq!(roughness_of::<Ground>(&mut app), 1.0);
    // The clouds are as rough as `sky.rs` says, which is as rough as the ground.
    let world = app.world_mut();
    let mut named = world.query::<(&Name, &MeshMaterial3d<StandardMaterial>)>();
    let clouds: Vec<_> = named
        .iter(world)
        .filter(|(name, _)| name.ends_with("clouds"))
        .map(|(_, material)| material.id())
        .collect();
    assert_eq!(clouds.len(), 2);
    let materials = app.world().resource::<Assets<StandardMaterial>>();
    assert!(clouds.iter().all(|&id| materials.get(id).unwrap().perceptual_roughness == 1.0));
    let rough: Vec<f32> = materials
        .iter()
        .filter(|(id, _)| !clouds.contains(id))
        .map(|(_, material)| material.perceptual_roughness)
        .collect();
    assert_eq!(rough.iter().filter(|&&rough| rough == 1.0).count(), 1, "{rough:?}");
    assert!(rough.iter().all(|&rough| rough == 1.0 || rough == 0.5), "{rough:?}");
}

#[test]
fn a_new_material_without_shine_keeps_its_roughness() {
    let mut app = street();
    let dull = StandardMaterial { reflectance: 0.0, perceptual_roughness: 0.8, ..default() };
    let later = app.world_mut().resource_mut::<Assets<StandardMaterial>>().add(dull);
    run(&mut app, 2);
    let materials = app.world().resource::<Assets<StandardMaterial>>();
    assert_eq!(materials.get(&later).unwrap().perceptual_roughness, 0.8);
}

/// So the ground need not cast shadows: it cannot shade itself.
#[test]
fn the_ground_is_less_steep_than_the_sun_and_casts_no_shadow() {
    let mut app = street();
    let world = app.world_mut();
    let mut looks =
        world.query_filtered::<(&Mesh3d, Has<NotShadowCaster>), With<VisibilityRange>>();
    let meshes = world.resource::<Assets<Mesh>>();
    let (mut drawn, mut steepest) = (0, 0.0f32);
    for (mesh, casts_none) in looks.iter(world) {
        assert!(casts_none, "a mesh of the ground casts shadows");
        drawn += 1;
        for triangle in meshes.get(&mesh.0).unwrap().triangles().unwrap() {
            let face = triangle.normal().unwrap();
            // The hanging edges are vertical.
            if face.y > 0.1 {
                steepest = steepest.max(face.xz().length() / face.y);
            }
        }
    }
    assert!(drawn > 100, "only {drawn} meshes of the ground");
    let sun = fixed_light().to_sun;
    assert!(steepest > 0.0 && steepest < sun.y / sun.xz().length(), "a slope of {steepest}");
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
        textured.next().map(|(_, material)| (material.reflectance, material.perceptual_roughness))
    };
    let start = Instant::now();
    while model(&app).is_none() && start.elapsed() < Duration::from_secs(20) {
        app.update();
        std::thread::sleep(Duration::from_millis(5));
    }
    app.update();
    assert_eq!(model(&app), Some((0.0, 0.5)));
}

/// The slope rule of the ground: the slope between two places `reach` metres apart on each side,
/// `times` steeper, and at most 0.45. #84 has it with 4 times.
fn normal_by_the_rule(relief: &Relief, x: f32, z: f32, reach: f32, times: f32) -> Vec3 {
    let across = relief.height(x - reach, z) - relief.height(x + reach, z);
    let along = relief.height(x, z - reach) - relief.height(x, z + reach);
    let slope = Vec2::new(across, along) / (2.0 * reach) * times;
    let shown = slope / (1.0 + (slope / 0.45).length_squared()).sqrt();
    Vec3::new(shown.x, 1.0, shown.y).normalize()
}

/// A corner of a mesh of the ground: where it is in the world, and which way it seems to face.
type Corner = (Vec3, Vec3);

/// The corners of the meshes of the ground that the camera sees up to `until` metres.
fn drawn_corners(app: &mut App, until: f32) -> Vec<Corner> {
    let world = app.world_mut();
    let mut looks = world.query::<(&GlobalTransform, &Mesh3d, &VisibilityRange)>();
    let meshes = world.resource::<Assets<Mesh>>();
    let looks = looks.iter(world).filter(|(.., range)| range.end_margin.end == until);
    looks
        .flat_map(|(place, mesh, _)| {
            let Some(mesh) = meshes.get(&mesh.0) else { unreachable!("a mesh without asset") };
            let positions = mesh.attribute(Mesh::ATTRIBUTE_POSITION);
            let Some(places) = positions.and_then(|values| values.as_float3()) else {
                unreachable!("a mesh without positions")
            };
            let places = places.iter().map(|&at| Vec3::from(at) + place.translation());
            places.zip(normals(mesh)).collect::<Vec<_>>()
        })
        .collect()
}

#[test]
fn the_drawn_ground_shows_each_slope_eight_times_steeper() {
    let mut app = street();
    let relief = app.world().resource::<Shape>().0.clone();
    // The distance up to which the camera sees a mesh, and how far around a corner it looks.
    for (until, reach) in [(20.0, 0.125), (50.0, 0.33), (2_000.0, 2.5)] {
        let corners = drawn_corners(&mut app, until);
        assert!(corners.len() > 1_000, "only {} corners up to {until} m", corners.len());
        for (at, normal) in corners {
            let wanted = normal_by_the_rule(&relief, at.x, at.z, reach, 8.0);
            assert!(normal.distance(wanted) < 1e-6, "{normal}, not {wanted}, {until} m, at {at}");
        }
    }
}

/// Bevy 0.20.1, `bevy_pbr/src/render/pbr_lighting.wesl`, `Fd_Burley`, without its `1 / PI`.
fn burley(roughness: f32, n_v: f32, n_l: f32, l_h: f32) -> f32 {
    let f90 = 0.5 + 2.0 * roughness * l_h * l_h;
    let schlick = |cosine: f32| 1.0 + (f90 - 1.0) * (1.0 - cosine).powi(5);
    schlick(n_l) * schlick(n_v)
}

/// What the shader computes for a surface without shine, before its colour and the exposure, as
/// seen from `eye`.
fn shaded(light: &Light, perceptual_roughness: f32, (at, normal): Corner, eye: Vec3) -> f32 {
    let view = (eye - at).normalize();
    let half = (light.to_sun + view).normalize();
    // `perceptualRoughnessToRoughness`, in the same file.
    let roughness = perceptual_roughness.clamp(0.089, 1.0).powi(2);
    let n_l = normal.dot(light.to_sun).clamp(0.0, 1.0);
    let l_h = light.to_sun.dot(half).clamp(0.0, 1.0);
    let diffuse = burley(roughness, normal.dot(view).max(1e-4), n_l, l_h);
    light.illuminance * n_l / PI * diffuse + SKY_SHARE * light.sky_brightness
}

/// Riding out, towards -z, and riding back.
const WAYS: [(&str, f32); 2] = [("out", 1.0), ("back", -1.0)];

/// Where the camera of the player is when the bike, in the middle of the street, is `before`
/// metres before `z`, on the way whose sign is `way`.
fn camera_before(relief: &Relief, z: f32, before: f32, way: f32) -> Vec3 {
    let z = z + way * before;
    let bike = Vec3::new(0.0, relief.height(0.0, z) + bike::SIZE.y / 2.0, z);
    bike + Vec3::new(0.0, 4.0, way * 8.0)
}

/// The roughness of the material that the drawn things of `Body` share.
fn roughness_of<Body: Component>(app: &mut App) -> f32 {
    let world = app.world_mut();
    let mut looks = world.query_filtered::<&MeshMaterial3d<StandardMaterial>, With<Body>>();
    let materials = world.resource::<Assets<StandardMaterial>>();
    let mut found: Vec<f32> = looks
        .iter(world)
        .filter_map(|material| materials.get(&material.0))
        .map(|material| material.perceptual_roughness)
        .collect();
    found.dedup();
    assert_eq!(found.len(), 1, "{found:?}");
    found[0]
}

/// The ground of one pothole, and where the player looks at it from on each way.
struct Patch {
    hole: Vec3,
    eyes: [Vec3; 2],
    /// The corners as drawn.
    corners: Vec<Corner>,
    /// The same corners as #84 drew them.
    former: Vec<Corner>,
}

/// The nearby mesh of the ground, within each pothole of the street.
fn patches(app: &mut App) -> Vec<Patch> {
    let relief = app.world().resource::<Shape>().0.clone();
    let ground = drawn_corners(app, 20.0);
    let world = app.world_mut();
    let mut holes = world.query_filtered::<&Transform, With<Pothole>>();
    holes
        .iter(world)
        .map(|at| {
            let hole = at.translation;
            // The pothole in the middle hides behind the bike from nearer.
            let before = if hole.x == 0.0 { 14.0 } else { 8.0 };
            let inside =
                |(at, _): &&Corner| (at.x - hole.x).abs() <= 0.6 && (at.z - hole.z).abs() <= 0.8;
            let corners: Vec<Corner> = ground.iter().filter(inside).copied().collect();
            let former = corners
                .iter()
                .map(|&(at, _)| (at, normal_by_the_rule(&relief, at.x, at.z, 0.125, 4.0)))
                .collect();
            let eyes = WAYS.map(|(_, way)| camera_before(&relief, hole.z, before, way));
            Patch { hole, eyes, corners, former }
        })
        .collect()
}

/// The brightest tenth of a pothole against its darkest tenth.
fn spread(light: &Light, roughness: f32, corners: &[Corner], eye: Vec3) -> f32 {
    let mut values: Vec<f32> =
        corners.iter().map(|&corner| shaded(light, roughness, corner, eye)).collect();
    values.sort_by(f32::total_cmp);
    let tenth = (values.len() / 10).max(1);
    let darkest: f32 = values.iter().take(tenth).sum();
    let brightest: f32 = values.iter().rev().take(tenth).sum();
    brightest / darkest
}

/// A ratio to the fixed light, then the hour and the place along the street where it is found.
type Worst = (f32, f32, f32);

const NONE_YET: Worst = (f32::INFINITY, 0.0, 0.0);

fn keep_the_worst(worst: &mut Worst, found: Worst) {
    if found.0 < worst.0 {
        *worst = found;
    }
}

/// On each way, the worst ratio of the spread under `light_of` to the one of #84, over every
/// pothole and quarter hour.
fn weakest_pothole(app: &mut App, light_of: impl Fn(TimeOfDay) -> Light) -> [Worst; 2] {
    let roughness = roughness_of::<Ground>(app);
    let patches = patches(app);
    assert_eq!(patches.len(), 5);
    assert!(patches.iter().all(|patch| patch.corners.len() >= 20), "too few corners in a hole");
    let mut worst = [NONE_YET; 2];
    for time in quarters() {
        let light = light_of(time);
        for patch in &patches {
            for (way, &eye) in patch.eyes.iter().enumerate() {
                let former = spread(&fixed_light(), FIXED_GROUND_ROUGHNESS, &patch.former, eye);
                let ratio = spread(&light, roughness, &patch.corners, eye) / former;
                keep_the_worst(&mut worst[way], (ratio, time.hours(), patch.hole.z));
            }
        }
    }
    worst
}

/// The rule of `light_and_shade_show_a_pothole`, a test of #84 in `view.rs`, which looks at one
/// hour only.
#[test]
fn the_far_wall_of_a_pothole_is_half_as_bright_again_as_the_near_one_all_day() {
    let corners = drawn_corners(&mut street(), 20.0);
    // The first pothole of the street, as the player comes from +z.
    let hole = street::hole(1.6, -35.0);
    let wall = |towards: f32| {
        let wanted = Vec2::new(hole.x, hole.z + towards * hole.half_length / 2.0);
        let distance = |corner: &Corner| corner.0.xz().distance(wanted);
        let nearest = corners.iter().min_by(|a, b| distance(a).total_cmp(&distance(b)));
        let Some(&(_, normal)) = nearest else { unreachable!("an empty ground") };
        normal
    };
    let (near, far) = (wall(1.0), wall(-1.0));
    for time in quarters() {
        let light = light_at(time);
        let ratio = seen(&light, far) / seen(&light, near);
        assert!(ratio > 1.5, "{ratio} at {} h", time.hours());
    }
}

#[test]
fn every_pothole_shows_at_least_as_well_as_under_the_fixed_light_both_ways() {
    let worst = weakest_pothole(&mut street(), light_at);
    assert!(worst.iter().all(|worst| worst.0 >= 1.0), "{WAYS:?}: {worst:?}");
}

/// How much brighter the side of each speed bump towards +z is than its side towards -z, on each
/// way: first as drawn under `light_of`, then with its real shape under the fixed light.
fn bump_sides(app: &mut App, light_of: &Light) -> Vec<[[f32; 2]; 2]> {
    let relief = app.world().resource::<Shape>().0.clone();
    let roughness = roughness_of::<Bump>(app);
    let world = app.world_mut();
    let mut bumps = world.query_filtered::<(&Transform, &Mesh3d), With<Bump>>();
    let meshes = world.resource::<Assets<Mesh>>();
    let cylinder = Cylinder::new(street::BUMP_RADIUS, street::BUMP_LENGTH);
    let real = normals(&Mesh::from(cylinder.mesh().resolution(96)));
    bumps
        .iter(world)
        .map(|(place, mesh)| {
            let Some(mesh) = meshes.get(&mesh.0) else { unreachable!("a mesh without asset") };
            let positions = mesh.attribute(Mesh::ATTRIBUTE_POSITION);
            let Some(positions) = positions.and_then(|values| values.as_float3()) else {
                unreachable!("a mesh without positions")
            };
            let at = place.translation;
            // What sticks out of the ground: 10 cm at the top, without the two ends.
            let top = at.y + street::BUMP_RADIUS - 0.1;
            let shown: Vec<(Vec3, usize)> = positions
                .iter()
                .enumerate()
                .map(|(index, &point)| (place.transform_point(Vec3::from(point)), index))
                .filter(|&(point, index)| point.y > top && real[index].y.abs() < 0.5)
                .collect();
            let drawn = normals(mesh);
            let sides = |light: &Light, roughness: f32, normals: &[Vec3], eye: Vec3| {
                let [plus, minus] = [1.0, -1.0].map(|side| {
                    let values: Vec<f32> = shown
                        .iter()
                        .filter(|(point, _)| (point.z - at.z) * side > 0.01)
                        .map(|&(point, index)| {
                            let normal = place.rotation * normals[index];
                            shaded(light, roughness, (point, normal), eye)
                        })
                        .collect();
                    assert!(!values.is_empty(), "a side of the bump does not show");
                    values.iter().sum::<f32>() / values.len() as f32
                });
                plus / minus
            };
            WAYS.map(|(_, way)| {
                let eye = camera_before(&relief, at.z, 8.0, way);
                [
                    sides(light_of, roughness, &drawn, eye),
                    sides(&fixed_light(), FIXED_BUMP_ROUGHNESS, &real, eye),
                ]
            })
        })
        .collect()
}

#[test]
fn every_speed_bump_shows_at_least_as_well_as_under_the_fixed_light_both_ways() {
    let mut app = street();
    let mut worst = [NONE_YET; 2];
    for time in quarters() {
        let bumps = bump_sides(&mut app, &light_at(time));
        assert_eq!(bumps.len(), 3);
        for (bump, ways) in [60.0, 95.0, 130.0].into_iter().zip(bumps) {
            for (way, [shown, former]) in ways.into_iter().enumerate() {
                keep_the_worst(&mut worst[way], (shown / former, time.hours(), -bump));
            }
        }
    }
    assert!(worst.iter().all(|worst| worst.0 >= 1.0), "{WAYS:?}: {worst:?}");
}

/// The measure of the potholes tells a climbing sun apart from the one of the game.
#[test]
fn a_sun_that_climbs_hides_the_potholes() {
    let climbing = |time: TimeOfDay| {
        let light = light_at(time);
        // From the height at 07:00 up to 60 degrees at noon, and back.
        let low = fixed_light().to_sun.y.asin();
        let height = low + (60f32.to_radians() - low) * (1.0 - (time.hours() - 12.0).abs() / 5.0);
        let flat = light.to_sun.xz().normalize() * height.cos();
        Light { to_sun: Vec3::new(flat.x, height.sin(), flat.y), ..light }
    };
    let high = weakest_pothole(&mut street(), climbing);
    assert!(high.iter().any(|worst| worst.0 < 1.0), "{high:?}");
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
