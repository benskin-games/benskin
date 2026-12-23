//! What the player sees of the weather: light, clouds, wind, rain and the wet ground.

use benskin_sim::weather::Weather;
use bevy::{
    light::{
        CascadeShadowConfig, CascadeShadowConfigBuilder, DirectionalLightShadowMap,
        NotShadowCaster, NotShadowReceiver,
    },
    prelude::*,
};

use crate::{
    clouds::{FAIR, STORM},
    quality::{self, QualityChoice},
    showers::Shower,
    view::{self, CREAM, DRY_ROUGHNESS, Earth, SKY_LIGHT, SUNLIGHT},
    weather::{Day, Wetness},
};

// The approved colours, from `style/palette.toml` in the `benskin-assets` repository.
const SKY_DAY: Color = Color::srgb_u8(0x9e, 0xc7, 0xe0);
const SHEET_METAL: Color = Color::srgb_u8(0x9f, 0xa8, 0xab);
const ASPHALT: Color = Color::srgb_u8(0x4a, 0x4a, 0x4f);
const LATERITE_DUST: Color = Color::srgb_u8(0xc9, 0x8b, 0x5e);

/// Time in which the air closes two thirds of the gap to the next weather, in seconds.
const CHANGE: f32 = 7.0;

/// Turns the approved red earth into the approved wet earth, and darkens the rest alike.
const SOAKED_TINT: f32 = 0.38;
const SOAKED_ROUGHNESS: f32 = 0.45;

/// How far the hard shadows of a strong sun reach, in metres.
const SHADOW_DISTANCE: f32 = 25.0;
const SHADOW_MAP: usize = 1024;

/// How fast the clouds turn around the player, in radians per second.
const DRIFT: f32 = 0.004;

const RAIN: Shower = Shower {
    count: 50,
    tile: Vec3::new(8.0, 5.0, 8.0),
    layers: 2,
    length: 0.7,
    width: 0.02,
    velocity: Vec3::new(1.5, -13.0, 0.0),
};
/// Dust that the wind blows low across the street before the rain.
const DUST: Shower = Shower {
    count: 12,
    tile: Vec3::new(12.0, 2.5, 12.0),
    layers: 1,
    length: 0.7,
    width: 0.03,
    velocity: Vec3::new(8.0, 0.0, 1.0),
};

/// Nobody sees anything weaker than this, so it is not drawn.
const TOO_FAINT: f32 = 0.02;

/// What the air looks like. It moves slowly from one weather to the next.
#[derive(Resource, Debug, Clone, Copy, PartialEq)]
struct Air {
    sky: LinearRgba,
    sunlight: f32,
    sky_light: f32,
    /// Share of the view that a haze takes away. It grows with the square of the distance.
    haze: f32,
    /// How well the clouds of an ordinary day show, from 0 for a clear sky to 1.
    fair: f32,
    /// How well the dark clouds show, from 0 for none to 1.
    storm: f32,
    /// From 0 for none to 1 for the heaviest.
    rain: f32,
    /// From 0 for none to 1 for the strongest.
    wind: f32,
}

impl Air {
    fn dry() -> Self {
        Self {
            sky: SKY_DAY.to_linear(),
            sunlight: SUNLIGHT,
            sky_light: SKY_LIGHT,
            haze: 0.0,
            fair: 1.0,
            storm: 0.0,
            rain: 0.0,
            wind: 0.0,
        }
    }

    fn of(weather: Weather) -> Self {
        match weather {
            Weather::Dry => Self::dry(),
            Weather::StrongSun => Self { sunlight: 1.25 * SUNLIGHT, fair: 0.0, ..Self::dry() },
            Weather::Rain => Self {
                sky: SHEET_METAL.to_linear() * 0.6,
                sunlight: 0.4 * SUNLIGHT,
                sky_light: 1.6 * SKY_LIGHT,
                haze: 0.009,
                fair: 0.0,
                storm: 1.0,
                rain: 1.0,
                wind: 0.0,
            },
        }
    }

    fn fog(&self) -> DistanceFog {
        DistanceFog {
            color: self.sky.into(),
            falloff: FogFalloff::ExponentialSquared { density: self.haze },
            ..default()
        }
    }

    /// The air that this weather leads to, with the clues of the next one.
    fn towards(weather: Weather, coming: Option<Weather>) -> Self {
        let now = Self::of(weather);
        match (weather, coming) {
            (_, None) => now,
            // The rain itself never starts early.
            (_, Some(Weather::Rain)) => Self { rain: 0.0, wind: 1.0, ..Self::of(Weather::Rain) },
            (_, Some(next)) => now.mix(Self::of(next), 0.5),
        }
    }

    /// The air a moment later, on its way to `target`.
    fn next(self, target: Self, seconds: f32) -> Self {
        self.mix(target, 1.0 - (-seconds / CHANGE).exp())
    }

    fn mix(self, other: Self, share: f32) -> Self {
        let mix = |from: f32, to: f32| from + (to - from) * share;
        Self {
            sky: self.sky.mix(&other.sky, share),
            sunlight: mix(self.sunlight, other.sunlight),
            sky_light: mix(self.sky_light, other.sky_light),
            haze: mix(self.haze, other.haze),
            fair: mix(self.fair, other.fair),
            storm: mix(self.storm, other.storm),
            rain: mix(self.rain, other.rain),
            wind: mix(self.wind, other.wind),
        }
    }
}

/// A shower around the camera, and how strong it is in the air.
#[derive(Component)]
struct Falling {
    shower: &'static Shower,
    strength: fn(&Air) -> f32,
}

/// Clouds around the camera, their colour, and how well they show in the air.
#[derive(Component)]
struct Drifting {
    color: Color,
    strength: fn(&Air) -> f32,
}

/// Shows the weather.
pub struct SkyPlugin;

impl Plugin for SkyPlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(Air::dry())
            .insert_resource(ClearColor(SKY_DAY))
            .insert_resource(DirectionalLightShadowMap { size: SHADOW_MAP })
            .add_systems(Startup, (spawn_showers, spawn_clouds))
            .add_systems(
                Update,
                (
                    change_the_air,
                    (light_the_street, haze, wet_the_ground, move_showers, move_clouds),
                )
                    .chain()
                    .after(view::follow)
                    .after(quality::apply_quality),
            );
        app.register_required_components_with::<Camera3d, _>(|| Air::dry().fog());
        // Rain is five minutes away: whoever works on the game can wait less.
        if cfg!(debug_assertions) {
            app.add_systems(Update, skip_ahead.before(change_the_air));
        }
    }
}

fn spawn_showers(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let rain = Falling { shower: &RAIN, strength: |air| 0.45 * air.rain };
    let dust = Falling { shower: &DUST, strength: |air| 0.7 * air.wind };
    for (name, falling, color) in [("Rain", rain, SKY_DAY), ("Dust", dust, LATERITE_DUST)] {
        let material = StandardMaterial {
            base_color: color.with_alpha(0.0),
            alpha_mode: AlphaMode::Blend,
            unlit: true,
            cull_mode: None,
            ..default()
        };
        commands.spawn((
            Name::new(name),
            Mesh3d(meshes.add(falling.shower.mesh())),
            MeshMaterial3d(materials.add(material)),
            NotShadowCaster,
            Visibility::Hidden,
            falling,
        ));
    }
}

fn spawn_clouds(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let fair = Drifting { color: CREAM, strength: |air| air.fair };
    let storm = Drifting { color: ASPHALT, strength: |air| air.storm };
    for (name, clouds, drifting) in [("Fair clouds", &FAIR, fair), ("Dark clouds", &STORM, storm)] {
        let material = StandardMaterial {
            perceptual_roughness: 1.0,
            // The clouds are further away than the haze lets anything show.
            fog_enabled: false,
            // From below, the inside of a cloud passes for its bottom.
            cull_mode: None,
            ..default()
        };
        commands.spawn((
            Name::new(name),
            Mesh3d(meshes.add(clouds.mesh())),
            MeshMaterial3d(materials.add(material)),
            NotShadowCaster,
            NotShadowReceiver,
            Visibility::Hidden,
            drifting,
        ));
    }
}

fn skip_ahead(keys: Res<ButtonInput<KeyCode>>, mut day: ResMut<Day>) {
    if keys.just_pressed(KeyCode::KeyN) {
        day.skip_to_the_next_warning();
    }
}

fn change_the_air(time: Res<Time>, day: Res<Day>, mut air: ResMut<Air>) {
    *air = air.next(Air::towards(day.weather(), day.coming()), time.delta_secs());
}

fn light_the_street(
    mut commands: Commands,
    air: Res<Air>,
    mut sky: ResMut<ClearColor>,
    mut sky_light: ResMut<GlobalAmbientLight>,
    tier: Option<Res<QualityChoice>>,
    mut suns: Query<(Entity, &mut DirectionalLight)>,
) {
    sky.0 = air.sky.into();
    sky_light.brightness = air.sky_light;
    // Only a strong sun casts shadows, and only on a tier that can pay for a second drawing of
    // the street.
    let tier = tier.map(|choice| choice.0.settings());
    let shadows = air.sunlight > 1.18 * SUNLIGHT && tier.is_none_or(|tier| tier.shadows);
    for (sun, mut light) in &mut suns {
        light.illuminance = air.sunlight;
        if light.shadow_maps_enabled != shadows {
            light.shadow_maps_enabled = shadows;
            if shadows {
                let cascades = tier.map_or(1, |tier| tier.cascades);
                commands.entity(sun).insert(near_shadows(cascades));
            }
        }
    }
}

/// Shadows of the street near the player, in `cascades` steps of detail.
pub(crate) fn near_shadows(cascades: usize) -> CascadeShadowConfig {
    CascadeShadowConfigBuilder {
        // The browser keeps one cascade. This dates from WebGL2, which could not draw more.
        num_cascades: if cfg!(target_arch = "wasm32") { cascades.min(1) } else { cascades },
        maximum_distance: SHADOW_DISTANCE,
        ..default()
    }
    .build()
}

fn haze(air: Res<Air>, mut views: Query<&mut DistanceFog>) {
    for mut view in &mut views {
        *view = air.fog();
    }
}

fn wet_the_ground(
    wetness: Res<Wetness>,
    earth: Res<Earth>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    if !wetness.is_changed() {
        return;
    }
    if let Some(mut ground) = materials.get_mut(&earth.0) {
        let share = |dry: f32, soaked: f32| dry + (soaked - dry) * wetness.0;
        let tint = share(1.0, SOAKED_TINT);
        ground.base_color = LinearRgba::rgb(tint, tint, tint).into();
        ground.perceptual_roughness = share(DRY_ROUGHNESS, SOAKED_ROUGHNESS);
    }
}

fn move_showers(
    time: Res<Time>,
    air: Res<Air>,
    camera: Single<&Transform, (With<Camera3d>, Without<Falling>)>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut showers: Query<(
        &Falling,
        &MeshMaterial3d<StandardMaterial>,
        &mut Transform,
        &mut Visibility,
    )>,
) {
    for (falling, material, mut place, mut visibility) in &mut showers {
        let strength = (falling.strength)(&air);
        if strength < TOO_FAINT {
            visibility.set_if_neq(Visibility::Hidden);
            continue;
        }
        visibility.set_if_neq(Visibility::Inherited);
        // The camera only sees what is ahead of it.
        let middle = camera.translation + *camera.forward() * falling.shower.tile.x;
        place.translation = falling.shower.place(middle, time.elapsed_secs());
        if let Some(mut material) = materials.get_mut(&material.0) {
            material.base_color.set_alpha(strength);
        }
    }
}

/// Clouds come out of the colour of the sky, and go back into it.
fn move_clouds(
    time: Res<Time>,
    air: Res<Air>,
    camera: Single<&Transform, (With<Camera3d>, Without<Drifting>)>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut clouds: Query<(
        &Drifting,
        &MeshMaterial3d<StandardMaterial>,
        &mut Transform,
        &mut Visibility,
    )>,
) {
    for (drifting, material, mut place, mut visibility) in &mut clouds {
        let strength = (drifting.strength)(&air);
        let shown = if strength < TOO_FAINT { Visibility::Hidden } else { Visibility::Inherited };
        visibility.set_if_neq(shown);
        place.translation = camera.translation;
        place.rotate_y(DRIFT * time.delta_secs());
        if let Some(mut material) = materials.get_mut(&material.0) {
            material.base_color = (drifting.color.to_linear() * strength).with_alpha(1.0).into();
            material.emissive = air.sky * (1.0 - strength);
        }
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use benskin_sim::weather::Sky;
    use bevy::{input::InputPlugin, time::TimeUpdateStrategy};

    use super::*;
    use crate::{
        SimulationPlugin,
        quality::{MemoryQualityStore, QualityPlugin},
        view::ViewPlugin,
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
        assert!(air.sunlight < 0.5 * SUNLIGHT, "{air:?}");
        assert!(air.sky.luminance() < 0.7 * SKY_DAY.to_linear().luminance(), "{air:?}");
        assert!(air.wind > 0.8, "{air:?}");
        assert!(air.storm > 0.8, "{air:?}");
        assert_eq!(air.rain, 0.0);
    }

    #[test]
    fn the_sun_grows_stronger_before_a_strong_sun() {
        let air = later(Air::dry(), Weather::Dry, Some(Weather::StrongSun), 20.0);
        assert!(air.sunlight > 1.1 * SUNLIGHT, "{air:?}");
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
    fn soaked_red_earth_has_the_approved_colour_of_wet_earth() {
        let red = Color::srgb_u8(0xa8, 0x53, 0x2b).to_linear() * SOAKED_TINT;
        let wet = Color::srgb_u8(0x6b, 0x32, 0x19).to_linear();
        for (red, wet) in red.to_vec3().to_array().into_iter().zip(wet.to_vec3().to_array()) {
            assert!((red - wet).abs() < 0.01, "{red} is not {wet}");
        }
    }

    fn street_in(weather: Weather, wetness: f32) -> App {
        settle(App::new(), weather, wetness)
    }

    fn street_with_tiers(weather: Weather) -> App {
        let mut app = App::new();
        app.add_plugins(QualityPlugin::new(MemoryQualityStore::default()));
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
        ["Rain", "Dust", "Fair clouds", "Dark clouds"]
            .into_iter()
            .filter(|wanted| {
                parts.iter(world).any(|(name, visibility)| {
                    name.as_str() == *wanted && *visibility != Visibility::Hidden
                })
            })
            .collect()
    }

    fn ground_colour(app: &App) -> Color {
        let earth = app.world().resource::<Earth>();
        let materials = app.world().resource::<Assets<StandardMaterial>>();
        materials.get(&earth.0).unwrap().base_color
    }

    fn casts_shadows(app: &mut App) -> bool {
        let world = app.world_mut();
        world.query::<&DirectionalLight>().single(world).unwrap().shadow_maps_enabled
    }

    #[test]
    fn each_weather_has_its_own_clouds_rain_and_shadows() {
        let shows = |weather, wetness| {
            let mut app = street_in(weather, wetness);
            (shown(&mut app), casts_shadows(&mut app))
        };
        assert_eq!(shows(Weather::Dry, 0.0), (vec!["Fair clouds"], false));
        assert_eq!(shows(Weather::StrongSun, 0.0), (vec![], true));
        assert_eq!(shows(Weather::Rain, 1.0), (vec!["Rain", "Dark clouds"], false));
    }

    #[test]
    fn only_a_strong_sun_on_a_tier_with_shadows_casts_shadows() {
        for (weather, low, medium, high) in [
            (Weather::StrongSun, false, true, true),
            (Weather::Dry, false, false, false),
            (Weather::Rain, false, false, false),
        ] {
            let mut app = street_with_tiers(weather);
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
    fn shadows_stay_near_the_player_on_every_tier() {
        for (key, cascades) in [(KeyCode::Digit2, 2), (KeyCode::Digit3, 4)] {
            let mut app = street_with_tiers(Weather::StrongSun);
            app.world_mut().resource_mut::<ButtonInput<KeyCode>>().press(key);
            app.world_mut().run_schedule(Update);
            let world = app.world_mut();
            let shadows = world.query::<&CascadeShadowConfig>().single(world).unwrap();
            assert_eq!(shadows.bounds.len(), cascades, "{key:?}");
            let reach = shadows.bounds.last().unwrap();
            assert!((reach - SHADOW_DISTANCE).abs() < 0.01, "{key:?} reaches {reach} m");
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
        assert_eq!(shown(&mut app), ["Dust", "Dark clouds"]);
    }

    #[test]
    fn the_weather_leaves_no_trace_once_it_is_dry_again() {
        for weather in [Weather::StrongSun, Weather::Rain] {
            let mut app = street_in(weather, 1.0);
            assert_ne!(ground_colour(&app), Color::WHITE);
            app.insert_resource(Day::under(Sky::always(Weather::Dry)));
            app.insert_resource(Wetness(0.0));
            half_a_minute(&mut app);
            half_a_minute(&mut app);
            assert_eq!((shown(&mut app), casts_shadows(&mut app)), (vec!["Fair clouds"], false));
            assert_eq!(ground_colour(&app), Color::WHITE);
            let air = *app.world().resource::<Air>();
            assert!((air.sunlight - SUNLIGHT).abs() < 10.0, "{air:?}");
        }
    }
}
