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
    bounce,
    clouds::{FAIR, STORM},
    daylight::{Daylight, MORNING, SKY_DAY},
    dome,
    glow::GlowPlugin,
    lamps::LampsViewPlugin,
    quality::{self, QualityChoice},
    showers::Shower,
    view::{self, CREAM, DRY_ROUGHNESS, Earth, Pools},
    water::{Pool, Surface},
    weather::{Day, Wetness},
    wet::{FadesNear, InTheAir, Sheet, Wet},
};

// The approved colours, from `style/palette.toml` in the `benskin-assets` repository.
const SHEET_METAL: Color = Color::srgb_u8(0x9f, 0xa8, 0xab);
const ASPHALT: Color = Color::srgb_u8(0x4a, 0x4a, 0x4f);
pub(crate) const LATERITE_DUST: Color = Color::srgb_u8(0xc9, 0x8b, 0x5e);

/// Drops in the air and on the ground, under the clouds: lighter than the sheet metal of the roofs.
pub(crate) const SKY_WATER: Color = Color::srgb_u8(0xd4, 0xde, 0xe2);

/// Time in which the air closes two thirds of the gap to the next weather, in seconds.
const CHANGE: f32 = 7.0;

/// Turns the approved red earth into the approved wet earth, and darkens the rest alike.
const SOAKED_TINT: f32 = 0.38;
const SOAKED_ROUGHNESS: f32 = 0.45;
/// How much soaked ground mirrors: what Bevy gives a material by default. Dry ground is matte.
const SOAKED_REFLECTANCE: f32 = 0.5;

/// The share of what the weather does to the sun that it does to the moon. The moon is what shows
/// the road at night, so the rain leaves 0.75 of it, and not the 0.4 that it leaves of the sun.
const DONE_TO_THE_MOON: f32 = 5.0 / 12.0;

/// How much of the sky the dust of a strong sun hides.
const DUSTY_SKY: f32 = 0.3;

/// Share of its colour by day that the sky keeps under the clouds of the rain.
const UNDER_THE_CLOUDS: f32 = 0.6;

/// How far the colour of the sky at the horizon goes to the colour of the sun, on a dry day. Damp and
/// dust in the air scatter its light.
const PALE_HORIZON: f32 = 0.62;

/// How far the hard shadows of a strong sun or of the evening reach, in metres.
pub(crate) const SHADOW_DISTANCE: f32 = 25.0;
/// Shadows that reach less far are not drawn, in metres: they would end before the bike.
const SHORTEST_SHADOWS: f32 = 1.0;
/// Share of that distance that the most detailed step covers.
const FIRST_CASCADE: f32 = 0.4;
const SHADOW_MAP: usize = 1024;

/// How fast the clouds turn around the player, in radians per second.
const DRIFT: f32 = 0.004;

const RAIN: Shower = Shower {
    // Each tier changes it.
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

/// What the weather does to the light of the hour. It moves slowly from one weather to the next.
#[derive(Resource, Debug, Clone, Copy, PartialEq)]
pub(crate) struct Air {
    /// Share of the sunlight, or of the moonlight, that comes through.
    sunlight: f32,
    /// Share of the light from the sky.
    sky_light: f32,
    /// How hard the shadows of the sun are, from 0 for none to 1.
    shadows: f32,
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
    /// How much dust hangs in the air, from 0 for none to 1.
    dust: f32,
}

impl Air {
    fn dry() -> Self {
        Self {
            sunlight: 1.0,
            sky_light: 1.0,
            shadows: 0.0,
            haze: 0.0022,
            fair: 1.0,
            storm: 0.0,
            rain: 0.0,
            wind: 0.0,
            dust: 0.0,
        }
    }

    /// From 0 for none to 1 for the heaviest.
    pub(crate) fn rain(&self) -> f32 {
        self.rain
    }

    /// How much dust hangs in the air, from 0 for none to 1.
    pub(crate) fn dust(&self) -> f32 {
        self.dust
    }

    fn of(weather: Weather) -> Self {
        match weather {
            Weather::Dry => Self::dry(),
            Weather::StrongSun => Self {
                sunlight: 1.25,
                // Its dust scatters the light, so a shadow is not black.
                sky_light: 1.5,
                shadows: 1.0,
                haze: 0.0035,
                fair: 0.0,
                dust: 1.0,
                ..Self::dry()
            },
            Weather::Rain => Self {
                sunlight: 0.4,
                sky_light: 1.6,
                shadows: 0.0,
                haze: 0.009,
                fair: 0.0,
                storm: 1.0,
                rain: 1.0,
                wind: 0.0,
                dust: 0.0,
            },
        }
    }

    /// Share of the light of the sun or the moon that comes through at this hour.
    fn through(&self, light: &Daylight) -> f32 {
        let moon = 1.0 + (self.sunlight - 1.0) * DONE_TO_THE_MOON;
        moon + (self.sunlight - moon) * light.sun_is_up
    }

    /// The colour of the sky at this hour. Clouds of the rain hide the colours of the evening, and
    /// dust in a strong sun makes it paler.
    fn sky(&self, light: &Daylight) -> LinearRgba {
        // Squared: seen from the lit street, the sky darkens sooner than the ground.
        let level = UNDER_THE_CLOUDS * light.level().powi(2);
        let clouds = SHEET_METAL.to_linear().to_vec3() * light.glow.to_vec3() * level;
        let dust = LATERITE_DUST.mix(&CREAM, 0.8).to_linear().to_vec3() * light.level().powi(2);
        light
            .sky
            .mix(&LinearRgba::from_vec3(dust), DUSTY_SKY * self.dust)
            .mix(&LinearRgba::from_vec3(clouds), self.storm)
            .with_alpha(1.0)
    }

    /// The colour of the sky just above the ground, and of all that fades into the distance. Under
    /// the clouds of the rain and at night, it is the colour of the whole sky.
    fn horizon(&self, light: &Daylight) -> LinearRgba {
        let pale = light.sun.to_vec3() * light.level().powi(2);
        let share = PALE_HORIZON * light.sun_is_up * (1.0 - self.storm);
        self.sky(light).mix(&LinearRgba::from_vec3(pale), share).with_alpha(1.0)
    }

    /// How far the shadows of the sun reach at this hour, from 0 to 1 for as far as the level
    /// draws them. They grow out of nothing, so that none of them appears at once.
    fn shadow_reach(&self, light: &Daylight) -> f32 {
        let hardest = self.shadows.max(light.evening) * light.sun_is_up * (1.0 - self.storm);
        // The air never quite reaches the next weather.
        (1.25 * hardest).min(1.0)
    }

    fn fog(&self, horizon: LinearRgba) -> DistanceFog {
        DistanceFog {
            color: horizon.into(),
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
            sunlight: mix(self.sunlight, other.sunlight),
            sky_light: mix(self.sky_light, other.sky_light),
            shadows: mix(self.shadows, other.shadows),
            haze: mix(self.haze, other.haze),
            fair: mix(self.fair, other.fair),
            storm: mix(self.storm, other.storm),
            rain: mix(self.rain, other.rain),
            wind: mix(self.wind, other.wind),
            dust: mix(self.dust, other.dust),
        }
    }
}

/// What the hour and the weather give together.
#[derive(Resource, Debug, Clone, Copy, PartialEq)]
pub(crate) struct StreetLight {
    /// The colour of the sky overhead.
    pub(crate) sky: LinearRgba,
    /// The colour of the sky just above the ground.
    pub(crate) horizon: LinearRgba,
    /// The colour that a white thing on level ground has, without any lamp.
    level: LinearRgba,
    /// How far the lamps are turned up, from 0 by day to 1 at night.
    pub(crate) lamps: f32,
}

impl StreetLight {
    fn of(light: &Daylight, air: &Air) -> Self {
        let sun = light.sun * (light.sunlight * air.through(light));
        let glow = light.glow * (light.skylight * air.sky_light);
        Self {
            sky: air.sky(light),
            horizon: air.horizon(light),
            level: (sun + glow).with_alpha(1.0),
            lamps: light.lamps,
        }
    }

    /// How bright level ground is, without any lamp.
    pub(crate) fn brightness(&self) -> f32 {
        self.level.luminance()
    }

    /// The colour that a white thing on level ground has, without any lamp.
    pub(crate) fn level(&self) -> Vec3 {
        self.level.to_vec3()
    }
}

/// A shower around the camera, its colour by day, and how strong it is in the air.
#[derive(Component)]
struct Falling {
    shower: &'static Shower,
    color: Color,
    strength: fn(&Air) -> f32,
}

/// The shower whose drops each tier counts.
#[derive(Component)]
struct Rain;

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
            .insert_resource(StreetLight::of(&Daylight::at(MORNING), &Air::dry()))
            .add_plugins((LampsViewPlugin, GlowPlugin))
            .insert_resource(ClearColor(SKY_DAY))
            .init_resource::<GlobalAmbientLight>()
            .insert_resource(DirectionalLightShadowMap { size: SHADOW_MAP })
            .add_systems(
                Startup,
                (spawn_the_sun, spawn_showers, spawn_clouds, bounce::make, dome::spawn),
            )
            .add_systems(
                Update,
                (
                    change_the_air,
                    light_the_street,
                    (
                        haze,
                        dome::color,
                        bounce::light_from_below,
                        wet_the_ground,
                        stir_the_puddles,
                        thicken_the_rain,
                        move_showers,
                        move_clouds,
                    ),
                )
                    .chain()
                    .after(view::follow)
                    .after(quality::apply_quality),
            );
        app.register_required_components_with::<Camera3d, _>(|| Air::dry().fog(SKY_DAY.into()));
        // Rain is five minutes away, and the night twenty: whoever works on the game can wait less.
        if cfg!(debug_assertions) {
            app.add_systems(Update, skip_ahead.before(change_the_air));
        }
    }
}

/// It is the moon too: the two never shine together. `light_the_street` places it.
fn spawn_the_sun(mut commands: Commands) {
    commands.spawn((Name::new("Sun"), DirectionalLight::default(), Transform::default()));
}

fn spawn_showers(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<InTheAir>>,
) {
    let rain = Falling { shower: &RAIN, color: SKY_DAY, strength: |air| 0.45 * air.rain };
    let dust = Falling { shower: &DUST, color: LATERITE_DUST, strength: |air| 0.7 * air.wind };
    for (name, falling) in [("Rain", rain), ("Dust", dust)] {
        let base = StandardMaterial {
            base_color: falling.color.with_alpha(0.0),
            alpha_mode: AlphaMode::Blend,
            unlit: true,
            cull_mode: None,
            ..default()
        };
        let mut shower = commands.spawn((
            Name::new(name),
            Mesh3d(meshes.add(falling.shower.mesh())),
            MeshMaterial3d(materials.add(InTheAir { base, extension: FadesNear {} })),
            NotShadowCaster,
            Visibility::Hidden,
            falling,
        ));
        if name == "Rain" {
            shower.insert(Rain);
        }
    }
}

/// `CloudsViewPlugin` gives them their shapes.
fn spawn_clouds(mut commands: Commands, mut materials: ResMut<Assets<StandardMaterial>>) {
    // One kind goes back into the sky before the other comes out: both at once would cost the
    // triangles of 30 clouds more.
    let fair = Drifting { color: CREAM, strength: |air| air.fair - air.storm };
    let storm = Drifting { color: ASPHALT, strength: |air| air.storm - air.fair };
    for (name, clouds, drifting) in [("Fair clouds", FAIR, fair), ("Dark clouds", STORM, storm)] {
        let material = StandardMaterial {
            perceptual_roughness: 1.0,
            // The clouds are further away than the haze lets anything show.
            fog_enabled: false,
            ..default()
        };
        commands.spawn((
            Name::new(name),
            clouds,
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
    if keys.just_pressed(KeyCode::KeyH) {
        day.skip_an_hour();
    }
}

fn change_the_air(time: Res<Time>, day: Res<Day>, mut air: ResMut<Air>) {
    *air = air.next(Air::towards(day.weather(), day.coming()), time.delta_secs());
}

pub(crate) fn light_the_street(
    day: Res<Day>,
    air: Res<Air>,
    mut street: ResMut<StreetLight>,
    mut sky: ResMut<ClearColor>,
    mut sky_light: ResMut<GlobalAmbientLight>,
    tier: Option<Res<QualityChoice>>,
    mut suns: Query<(&mut DirectionalLight, &mut Transform, &mut CascadeShadowConfig)>,
) {
    let hour = Daylight::at(day.hour());
    let now = StreetLight::of(&hour, &air);
    sky.0 = now.sky.into();
    street.set_if_neq(now);
    sky_light.color = hour.glow.into();
    sky_light.brightness = hour.sky_brightness() * air.sky_light;

    // Only a strong sun and the evening cast shadows, and only on a tier that can pay for a second
    // drawing of the street.
    let tier = tier.map(|choice| choice.level().settings());
    let furthest = tier.map_or(SHADOW_DISTANCE, |tier| f32::from(tier.shadow_distance));
    let reach = furthest * air.shadow_reach(&hour);
    let shadows = reach > SHORTEST_SHADOWS && tier.is_none_or(|tier| tier.shadows);
    for (mut light, mut place, mut cascades) in &mut suns {
        light.color = hour.sun.into();
        light.illuminance = hour.illuminance() * air.through(&hour);
        place.look_to(-hour.to_the_sun, Vec3::Y);
        if light.shadow_maps_enabled != shadows {
            light.shadow_maps_enabled = shadows;
        }
        if shadows {
            *cascades = near_shadows(tier.map_or(1, |tier| tier.cascades), reach);
        }
    }
}

/// Shadows of the street up to `reach` metres from the player, in `cascades` steps of detail.
pub(crate) fn near_shadows(cascades: usize, reach: f32) -> CascadeShadowConfig {
    CascadeShadowConfigBuilder {
        // The browser keeps one cascade. This dates from WebGL2, which could not draw more.
        num_cascades: if cfg!(target_arch = "wasm32") { cascades.min(1) } else { cascades },
        first_cascade_far_bound: (reach * FIRST_CASCADE).max(SHORTEST_SHADOWS / 2.0),
        maximum_distance: reach,
        ..default()
    }
    .build()
}

fn haze(air: Res<Air>, light: Res<StreetLight>, mut views: Query<&mut DistanceFog>) {
    for mut view in &mut views {
        *view = air.fog(light.horizon);
    }
}

/// A smaller change of the water is not seen, and costs an upload.
const SMALLEST_CHANGE: f32 = 0.004;

/// Changes the water on a material, unless nobody would see it.
fn flood(materials: &mut Assets<Wet>, id: AssetId<Wet>, sheet: Sheet) -> bool {
    let Some(now) = materials.get(id).map(|wet| wet.extension.sheet) else { return false };
    if !is_seen(now.film, sheet.film) && !is_seen(now.rain, sheet.rain) {
        return false;
    }
    if let Some(mut wet) = materials.get_mut(id) {
        wet.extension.sheet = sheet;
    }
    true
}

/// Whether a change of the water is worth a new copy of its material.
fn is_seen(now: f32, next: f32) -> bool {
    (now - next).abs() > SMALLEST_CHANGE || (now != next && (next == 0.0 || next == 1.0))
}

fn wet_the_ground(
    wetness: Res<Wetness>,
    air: Res<Air>,
    earth: Res<Earth>,
    mut materials: ResMut<Assets<Wet>>,
) {
    let sheet = Sheet { film: wetness.0, rain: air.rain, ..default() };
    if !flood(&mut materials, earth.0.id(), sheet) {
        return;
    }
    if let Some(mut ground) = materials.get_mut(&earth.0) {
        let share = |dry: f32, soaked: f32| dry + (soaked - dry) * wetness.0;
        let tint = share(1.0, SOAKED_TINT);
        ground.base.base_color = LinearRgba::rgb(tint, tint, tint).into();
        ground.base.perceptual_roughness = share(DRY_ROUGHNESS, SOAKED_ROUGHNESS);
        ground.base.reflectance = share(0.0, SOAKED_REFLECTANCE);
    }
}

/// Moves the water of the puddles as the weather and the tier ask for.
fn stir_the_puddles(
    air: Res<Air>,
    tier: Option<Res<QualityChoice>>,
    pools: Res<Pools>,
    mut materials: ResMut<Assets<Pool>>,
) {
    let is_fine = tier.is_some_and(|tier| !tier.level().is_light());
    let fine = if is_fine { 1.0 } else { 0.0 };
    let next = Surface { rain: air.rain, wind: air.wind, fine, ..default() };
    let Some(now) = materials.get(&pools.material).map(|pool| pool.extension.surface) else {
        return;
    };
    let changes = [(now.rain, next.rain), (now.wind, next.wind), (now.fine, next.fine)];
    if changes.into_iter().any(|(now, next)| is_seen(now, next))
        && let Some(mut pool) = materials.get_mut(&pools.material)
    {
        pool.extension.surface = next;
    }
}

/// Gives the rain as many drops as the tier can pay for.
fn thicken_the_rain(
    tier: Option<Res<QualityChoice>>,
    mut meshes: ResMut<Assets<Mesh>>,
    rain: Query<&Mesh3d, With<Rain>>,
) {
    let Some(tier) = tier.filter(DetectChanges::is_changed) else { return };
    for mesh in &rain {
        let shower = Shower { count: tier.level().settings().rain, ..RAIN };
        // The handle is ours, so the mesh is always there.
        let _ = meshes.insert(mesh.id(), shower.mesh());
    }
}

fn move_showers(
    time: Res<Time>,
    air: Res<Air>,
    light: Res<StreetLight>,
    camera: Single<&Transform, (With<Camera3d>, Without<Falling>)>,
    mut materials: ResMut<Assets<InTheAir>>,
    mut showers: Query<(&Falling, &MeshMaterial3d<InTheAir>, &mut Transform, &mut Visibility)>,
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
            // Nothing lights these thin lines, so they take the light of the street from here.
            let color = falling.color.to_linear().to_vec3() * light.level();
            material.base.base_color = LinearRgba::from_vec3(color).with_alpha(strength).into();
        }
    }
}

/// Clouds come out of the colour of the sky, and go back into it.
fn move_clouds(
    time: Res<Time>,
    air: Res<Air>,
    light: Res<StreetLight>,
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
            material.emissive = light.sky * (1.0 - strength);
        }
    }
}

#[cfg(test)]
mod tests {
    use std::{collections::BTreeSet, time::Duration};

    use benskin_sim::{quality::Platform, weather::Sky};
    use bevy::{input::InputPlugin, time::TimeUpdateStrategy};

    use super::*;
    use crate::{
        SimulationPlugin,
        daylight::NIGHT,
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

    #[test]
    fn rain_covers_the_street_and_every_puddle_with_water_that_moves() {
        let sheets = |app: &App| {
            let world = app.world();
            let wet = world.resource::<Assets<Wet>>();
            let street = wet.get(&world.resource::<Earth>().0).unwrap().extension.sheet;
            let pools = world.resource::<Assets<Pool>>();
            let puddle = pools.get(&world.resource::<Pools>().material).unwrap().extension.surface;
            (street, puddle)
        };
        let (street, puddle) = sheets(&street_in(Weather::Rain, 1.0));
        assert_eq!(street.film, 1.0);
        assert!(street.rain > 0.95 && puddle.rain > 0.95, "{street:?}, {puddle:?}");
        let (street, puddle) = sheets(&street_in(Weather::Dry, 0.0));
        assert_eq!((street, puddle.rain), (Sheet::default(), 0.0));
    }

    #[test]
    fn fair_and_dark_clouds_never_show_at_the_same_time() {
        let mut app = street_in(Weather::Dry, 0.0);
        app.insert_resource(Day::under(Sky::always(Weather::Rain)));
        let mut seen = BTreeSet::new();
        for _ in 0..600 {
            app.world_mut().run_schedule(Update);
            app.world_mut().resource_mut::<Time>().advance_by(Duration::from_millis(50));
            let clouds: Vec<_> =
                shown(&mut app).into_iter().filter(|name| name.contains("clouds")).collect();
            assert!(clouds.len() < 2, "{clouds:?}");
            seen.extend(clouds);
        }
        assert_eq!(seen.len(), 2, "{seen:?}");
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
        let [low, medium, high] =
            [KeyCode::Digit1, KeyCode::Digit2, KeyCode::Digit3].map(&mut drops);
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
        assert_eq!(
            [KeyCode::Digit1, KeyCode::Digit2, KeyCode::Digit3].map(&mut fine),
            [0.0, 1.0, 1.0]
        );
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

    fn street_with_tiers(weather: Weather, platform: Platform) -> App {
        let mut app = App::new();
        app.add_plugins(QualityPlugin::new(MemoryQualityStore::default()).on(platform));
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
        let materials = app.world().resource::<Assets<Wet>>();
        materials.get(&earth.0).unwrap().base.base_color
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
    fn shadows_stay_near_the_player_and_reach_further_on_a_strong_computer() {
        for (platform, key, cascades, furthest) in [
            (Platform::Phone, KeyCode::Digit2, 2, SHADOW_DISTANCE),
            (Platform::Phone, KeyCode::Digit3, 4, SHADOW_DISTANCE),
            (Platform::Computer, KeyCode::Digit3, 4, 60.0),
        ] {
            let mut app = street_with_tiers(Weather::StrongSun, platform);
            app.world_mut().resource_mut::<ButtonInput<KeyCode>>().press(key);
            app.world_mut().run_schedule(Update);
            let world = app.world_mut();
            let shadows = world.query::<&CascadeShadowConfig>().single(world).unwrap();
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
            assert!((air.sunlight - 1.0).abs() < 0.002, "{air:?}");
        }
    }

    #[test]
    fn the_evening_casts_shadows_that_grow_from_nothing_and_the_night_casts_none() {
        let reach = |hour| SHADOW_DISTANCE * Air::dry().shadow_reach(&Daylight::at(hour));
        assert_eq!((reach(12.0), reach(17.5), reach(21.0)), (0.0, SHADOW_DISTANCE, 0.0));
        let steps: Vec<_> = (0..=200u8).map(|step| reach(16.0 + f32::from(step) / 100.0)).collect();
        assert!(steps.windows(2).all(|pair| (pair[0] - pair[1]).abs() < 0.5), "{steps:?}");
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
            assert!(
                (ground.reflectance - shine).abs() < 0.05,
                "{weather:?}: {}",
                ground.reflectance
            );
        }
    }

    #[test]
    fn rain_is_darker_at_night_than_by_day() {
        let level =
            |hour| StreetLight::of(&Daylight::at(hour), &Air::of(Weather::Rain)).level.luminance();
        assert!(level(NIGHT) < 0.5 * level(12.0));
    }
}
