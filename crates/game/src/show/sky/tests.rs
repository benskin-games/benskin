use std::time::Duration;

use benskin_sim::{
    quality::Platform,
    weather::{Sky, Weather},
};
use bevy::{input::InputPlugin, time::TimeUpdateStrategy};

use super::moving::Rain;
use super::*;
use crate::{
    SimulationPlugin,
    adapters::MemoryStore,
    daylight::NIGHT,
    quality::QualityPlugin,
    view::{Pools, ViewPlugin},
    water::{Pool, Surface},
    weather,
};

const STEP: f32 = 0.05;

/// The air after some seconds of a weather and its clues.
fn later(mut air: Air, weather: Weather, coming: Option<Weather>, seconds: f32) -> Air {
    for _ in 0..(seconds / STEP) as u32 {
        air = air.next(Air::towards(weather, coming), STEP);
    }
    air
}

#[test]
fn the_player_sees_dark_clouds_and_wind_in_the_first_half_of_the_warning() {
    let air = later(Air::dry(), Weather::Dry, Some(Weather::Rain), 20.0);
    assert!(air.sunlight < 0.5, "{air:?}");
    let sky = air.sky(&Daylight::at(MORNING));
    assert!(sky.luminance() < 0.7 * SKY_DAY.to_linear().luminance(), "{air:?}");
    assert!(air.wind > 0.8, "{air:?}");
    assert!(air.storm > 0.8, "{air:?}");
    assert_eq!(air.rain, 0.0);
}

#[test]
fn the_sun_grows_stronger_before_a_strong_sun() {
    let air = later(Air::dry(), Weather::Dry, Some(Weather::StrongSun), 20.0);
    assert!(air.sunlight > 1.1, "{air:?}");
}

#[test]
fn the_heaviest_rain_never_hides_the_road() {
    let air = later(Air::dry(), Weather::Rain, None, 600.0);
    // Four seconds ahead at full speed.
    let seen = |metres: f32| (-(metres * air.haze).powi(2)).exp();
    assert!(seen(56.0) > 0.7, "only {} of the road shows", seen(56.0));
    assert!(seen(200.0) < 0.1, "the view is not shorter than on a dry day");
}

#[test]
fn the_thickest_fog_never_hides_the_road_and_adds_nothing_to_the_rain() {
    let dry = Air::dry().in_the_fog(1.0);
    assert!((-(56.0 * dry.haze).powi(2)).exp() > 0.7, "{dry:?}");
    assert!(dry.haze > 2.0 * Air::dry().haze, "{dry:?}");
    let rain = Air::of(Weather::Rain);
    assert_eq!(rain.in_the_fog(1.0).haze, rain.haze);
}

#[test]
fn the_dust_of_a_strong_sun_never_hides_the_road() {
    let air = later(Air::dry(), Weather::StrongSun, None, 600.0);
    assert!((-(56.0 * air.haze).powi(2)).exp() > 0.9, "{air:?}");
    assert!(air.dust() > 0.99, "{air:?}");
}

#[test]
fn dust_makes_the_sky_of_a_strong_sun_paler_and_not_darker() {
    let light = Daylight::at(13.0);
    let (clear, dusty) = (Air::dry().sky(&light), Air::of(Weather::StrongSun).sky(&light));
    assert!(dusty.red > clear.red, "{dusty:?} against {clear:?}");
    assert!(dusty.luminance() > 0.97 * clear.luminance(), "{dusty:?} against {clear:?}");
}

/// The water in the ruts of the street, and that of the puddles.
fn sheets(app: &App) -> (Sheet, Surface) {
    let world = app.world();
    let wet = world.resource::<Assets<Wet>>();
    let street = wet.get(&world.resource::<Earth>().0).unwrap().extension.sheet;
    let pools = world.resource::<Assets<Pool>>();
    let puddle = pools.get(&world.resource::<Pools>().material).unwrap().extension.surface;
    (street, puddle)
}

#[test]
fn rain_covers_the_street_and_every_puddle_with_water_that_moves() {
    let (street, puddle) = sheets(&street_in(Weather::Rain, 1.0));
    assert_eq!(street.film, 1.0);
    assert!(street.rain > 0.95 && puddle.rain > 0.95, "{street:?}, {puddle:?}");
    let (street, puddle) = sheets(&street_in(Weather::Dry, 0.0));
    assert_eq!((street, puddle.rain), (Sheet::default(), 0.0));
}

#[test]
fn the_wind_reaches_all_water_before_the_rain_starts() {
    let mut app = street_in(Weather::Dry, 0.0);
    app.world_mut().resource_mut::<Air>().wind = 1.0;
    app.world_mut().run_schedule(Update);
    let (street, puddle) = sheets(&app);
    assert!(street.wind > 0.9 && puddle.wind > 0.9, "{street:?}, {puddle:?}");
    assert_eq!((street.rain, puddle.rain), (0.0, 0.0));
}

#[test]
fn clouds_close_the_sky_before_the_rain_and_leave_it_after() {
    let mut air = later(Air::dry(), Weather::Dry, Some(Weather::Rain), 30.0);
    assert!(air.storm > 0.95 && air.rain == 0.0, "{air:?}");
    air = later(air, Weather::Rain, None, 60.0);
    air = later(air, Weather::StrongSun, None, 30.0);
    assert!(air.storm < 0.05, "{air:?}");
}

#[test]
fn the_clouds_of_a_dry_day_come_and_go() {
    let mut app = street_in(Weather::Dry, 0.0);
    app.insert_resource(Day::under(Sky::of_day(weather::SEED + 2, 1_800)));
    let covers: Vec<_> = (0..240)
        .map(|_| {
            app.world_mut().run_schedule(Update);
            app.world_mut().run_schedule(FixedUpdate);
            app.world_mut().resource_mut::<Time>().advance_by(Duration::from_secs(1));
            app.world().resource::<Air>().low_clouds
        })
        .collect();
    let most = covers.iter().copied().fold(f32::MIN, f32::max);
    let least = covers.iter().copied().fold(f32::MAX, f32::min);
    assert!(most - least > 0.2, "from {least} to {most}");
    assert!(covers.windows(2).all(|pair| (pair[0] - pair[1]).abs() < 0.2));
}

#[test]
fn a_higher_tier_draws_more_rain() {
    let mut app = street_with_tiers(Weather::Rain, Platform::Phone);
    let mut drops = |key| {
        app.world_mut().resource_mut::<ButtonInput<KeyCode>>().press(key);
        app.world_mut().run_schedule(Update);
        app.world_mut().resource_mut::<ButtonInput<KeyCode>>().reset_all();
        let world = app.world_mut();
        let mesh = world.query_filtered::<&Mesh3d, With<Rain>>().single(world).unwrap().id();
        world.resource::<Assets<Mesh>>().get(mesh).unwrap().count_vertices()
    };
    let [low, medium, high] = [KeyCode::Digit1, KeyCode::Digit2, KeyCode::Digit3].map(&mut drops);
    assert!(low < medium && medium < high, "{low}, {medium}, {high}");
}

#[test]
fn only_the_lowest_tier_of_a_phone_draws_simple_water() {
    let mut app = street_with_tiers(Weather::Dry, Platform::Phone);
    let mut fine = |key| {
        app.world_mut().resource_mut::<ButtonInput<KeyCode>>().press(key);
        app.world_mut().run_schedule(Update);
        app.world_mut().resource_mut::<ButtonInput<KeyCode>>().reset_all();
        let pools = app.world().resource::<Assets<Pool>>();
        let pool = &app.world().resource::<Pools>().material;
        pools.get(pool).unwrap().extension.surface.fine
    };
    assert_eq!([KeyCode::Digit1, KeyCode::Digit2, KeyCode::Digit3].map(&mut fine), [0.0, 1.0, 1.0]);
}

fn street_in(weather: Weather, wetness: f32) -> App {
    settle(App::new(), weather, wetness)
}

fn street_with_tiers(weather: Weather, platform: Platform) -> App {
    let mut app = App::new();
    app.add_plugins(QualityPlugin::new(MemoryStore::default()).on(platform));
    settle(app, weather, 0.0)
}

fn settle(mut app: App, weather: Weather, wetness: f32) -> App {
    app.init_resource::<Assets<Mesh>>().init_resource::<Assets<StandardMaterial>>();
    app.add_plugins((MinimalPlugins, TransformPlugin, InputPlugin))
        .add_plugins((SimulationPlugin, ViewPlugin))
        .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(50)))
        .insert_resource(Day::under(Sky::always(weather)))
        .insert_resource(Wetness(wetness));
    app.finish();
    app.cleanup();
    app.update();
    half_a_minute(&mut app);
    app
}

fn half_a_minute(app: &mut App) {
    for _ in 0..600 {
        app.world_mut().run_schedule(Update);
        app.world_mut().resource_mut::<Time>().advance_by(Duration::from_millis(50));
    }
}

fn shown(app: &mut App) -> Vec<&'static str> {
    let world = app.world_mut();
    let mut parts = world.query::<(&Name, &Visibility)>();
    ["Rain", "Dust"]
        .into_iter()
        .filter(|wanted| {
            parts.iter(world).any(|(name, visibility)| {
                name.as_str() == *wanted && *visibility != Visibility::Hidden
            })
        })
        .collect()
}

/// How wet the ground is drawn, and how rough.
fn wet_look(app: &App) -> (f32, f32) {
    let earth = app.world().resource::<Earth>();
    let ground = app.world().resource::<Assets<Wet>>().get(&earth.0).unwrap();
    (ground.extension.sheet.film, ground.base.perceptual_roughness)
}

fn casts_shadows(app: &mut App) -> bool {
    let world = app.world_mut();
    let mut suns = world.query::<&DirectionalLight>();
    suns.iter(world).any(|sun| sun.shadow_maps_enabled)
}

#[test]
fn each_weather_has_its_own_rain_and_shadows() {
    let shows = |weather, wetness| {
        let mut app = street_in(weather, wetness);
        (shown(&mut app), casts_shadows(&mut app))
    };
    assert_eq!(shows(Weather::Dry, 0.0), (vec![], false));
    assert_eq!(shows(Weather::StrongSun, 0.0), (vec![], true));
    assert_eq!(shows(Weather::Rain, 1.0), (vec!["Rain"], false));
}

#[test]
fn only_a_strong_sun_on_a_tier_with_shadows_casts_shadows() {
    for (weather, low, medium, high) in [
        (Weather::StrongSun, false, true, true),
        (Weather::Dry, false, false, false),
        (Weather::Rain, false, false, false),
    ] {
        let mut app = street_with_tiers(weather, Platform::Phone);
        for (key, expected) in
            [(KeyCode::Digit1, low), (KeyCode::Digit2, medium), (KeyCode::Digit3, high)]
        {
            app.world_mut().resource_mut::<ButtonInput<KeyCode>>().press(key);
            app.world_mut().run_schedule(Update);
            assert_eq!(casts_shadows(&mut app), expected, "{weather:?}, {key:?}");
            app.world_mut().resource_mut::<ButtonInput<KeyCode>>().reset_all();
            half_a_minute(&mut app);
            assert_eq!(casts_shadows(&mut app), expected, "{weather:?}, {key:?}, later");
        }
    }
}

#[test]
fn the_sun_of_every_dry_day_casts_shadows_on_the_highest_level() {
    for (key, expected) in [(KeyCode::Digit2, false), (KeyCode::Digit3, true)] {
        let mut app = street_with_tiers(Weather::Dry, Platform::Computer);
        app.world_mut().resource_mut::<ButtonInput<KeyCode>>().press(key);
        app.world_mut().run_schedule(Update);
        assert_eq!(casts_shadows(&mut app), expected, "{key:?}");
    }
}

#[test]
fn shadows_stay_near_the_player_and_reach_further_on_a_strong_computer() {
    for (platform, key, cascades, furthest) in [
        (Platform::Phone, KeyCode::Digit2, 2, SHADOW_DISTANCE),
        (Platform::Phone, KeyCode::Digit3, 4, 50.0),
        (Platform::Computer, KeyCode::Digit3, 4, 150.0),
    ] {
        let mut app = street_with_tiers(Weather::StrongSun, platform);
        app.world_mut().resource_mut::<ButtonInput<KeyCode>>().press(key);
        app.world_mut().run_schedule(Update);
        let world = app.world_mut();
        let shadows = world
            .query_filtered::<&CascadeShadowConfig, Without<Scattered>>()
            .single(world)
            .unwrap();
        assert_eq!(shadows.bounds.len(), cascades, "{key:?}");
        let reach = shadows.bounds.last().unwrap();
        assert!((reach - furthest).abs() < 0.01, "{platform:?} {key:?} reaches {reach} m");
    }
}

#[test]
fn wind_blows_dust_under_dark_clouds_before_the_rain() {
    let mut app = street_in(Weather::Dry, 0.0);
    let mut day = Day::under(Sky::of_day(weather::SEED, 1_800));
    day.skip_to_the_next_warning();
    assert_eq!(day.coming(), Some(Weather::Rain));
    app.insert_resource(day);
    half_a_minute(&mut app);
    assert_eq!(shown(&mut app), ["Dust"]);
}

#[test]
fn the_weather_leaves_no_trace_once_it_is_dry_again() {
    for weather in [Weather::StrongSun, Weather::Rain] {
        let mut app = street_in(weather, 1.0);
        assert_eq!(wet_look(&app), (1.0, SOAKED_ROUGHNESS));
        app.insert_resource(Day::under(Sky::always(Weather::Dry)));
        app.insert_resource(Wetness(0.0));
        half_a_minute(&mut app);
        half_a_minute(&mut app);
        assert_eq!((shown(&mut app), casts_shadows(&mut app)), (vec![], false));
        assert_eq!(wet_look(&app), (0.0, DRY_ROUGHNESS));
        let air = *app.world().resource::<Air>();
        assert!((air.sunlight - 1.0).abs() < 0.002, "{air:?}");
    }
}

#[test]
fn the_evening_casts_shadows_that_darken_slowly_and_the_night_casts_none() {
    let strength = |hour| Air::dry().shadow_strength(&Daylight::at(hour));
    assert_eq!((strength(12.0), strength(17.5), strength(21.0)), (0.0, 1.0, 0.0));
    let steps: Vec<_> = (0..=200u8).map(|step| strength(16.0 + f32::from(step) / 100.0)).collect();
    assert!(steps.windows(2).all(|pair| (pair[0] - pair[1]).abs() < 0.02), "{steps:?}");
}

#[test]
fn pale_shadows_reach_as_far_as_dark_ones_and_take_no_light_from_the_street() {
    let mut app = street_with_tiers(Weather::Dry, Platform::Computer);
    let mut last = None;
    for shadows in [0.0, 0.3, 0.7, 1.0] {
        let mut air = Air::dry();
        air.shadows = shadows;
        app.insert_resource(air);
        app.world_mut().run_system_cached(light_the_street).unwrap();
        let world = app.world_mut();
        let mut suns = world.query::<(&DirectionalLight, &CascadeShadowConfig, Has<Scattered>)>();
        let light: f32 = suns.iter(world).map(|(sun, ..)| sun.illuminance).sum();
        let (sun, reach, _) = suns.iter(world).find(|it| !it.2).unwrap();
        let dark = sun.illuminance / light;
        assert!(shadows == 0.0 || (dark - (1.25 * shadows).min(1.0)).abs() < 0.01, "{dark}");
        let now = (light.round(), reach.bounds.clone());
        assert_eq!(*last.get_or_insert_with(|| now.clone()), now);
    }
}

#[test]
fn white_clouds_take_a_little_of_the_sun() {
    let noon = Daylight::at(12.0);
    let under = |low| Air::dry().under(Clouds { low, high: 0.5 }).through(&noon);
    assert_eq!((under(0.0), under(0.3)), (1.0, 1.0));
    assert!((0.7..0.95).contains(&under(0.8)), "{}", under(0.8));
}

#[test]
fn rain_hides_the_colours_of_the_evening() {
    let sky = Air::of(Weather::Rain).sky(&Daylight::at(18.0));
    assert!(sky.red < 1.2 * sky.blue, "{sky:?}");
}

#[test]
fn rain_at_night_keeps_the_road_in_sight() {
    let light = StreetLight::of(&Daylight::at(NIGHT), &Air::of(Weather::Rain));
    assert!(light.level.luminance() > 0.15, "{light:?}");
}

#[test]
fn rain_takes_less_of_the_moon_than_of_the_sun() {
    let rain = Air::of(Weather::Rain);
    assert!((rain.through(&Daylight::at(12.0)) - rain.sunlight).abs() < 1e-6);
    assert!((rain.through(&Daylight::at(NIGHT)) - 0.75).abs() < 1e-3);
}

#[test]
fn only_wet_ground_shines() {
    for (weather, wetness, shine) in
        [(Weather::Dry, 0.0, 0.0), (Weather::Rain, 1.0, SOAKED_REFLECTANCE)]
    {
        let app = street_in(weather, wetness);
        let earth = app.world().resource::<Earth>().0.clone();
        let ground = app.world().resource::<Assets<Wet>>().get(&earth).unwrap();
        let ground = &ground.base;
        assert!((ground.reflectance - shine).abs() < 0.05, "{weather:?}: {}", ground.reflectance);
    }
}

#[test]
fn rain_is_darker_at_night_than_by_day() {
    let level =
        |hour| StreetLight::of(&Daylight::at(hour), &Air::of(Weather::Rain)).level.luminance();
    assert!(level(NIGHT) < 0.5 * level(12.0));
}

#[test]
fn a_light_rain_beats_the_water_less_and_hides_less_of_the_street() {
    let mut app = street_in(Weather::Rain, 1.0);
    let heavy = *app.world().resource::<Air>();
    app.insert_resource(Day::under(Sky::always_raining(0.3)));
    half_a_minute(&mut app);
    let light = *app.world().resource::<Air>();
    assert!((light.rain - 0.3).abs() < 0.02 && heavy.rain > 0.95, "{light:?}, {heavy:?}");
    assert!(light.haze < heavy.haze && light.sunlight > heavy.sunlight, "{light:?}");
    assert!((sheets(&app).1.rain - light.rain).abs() < 0.01);
    assert_eq!(shown(&mut app), ["Rain"]);
}
