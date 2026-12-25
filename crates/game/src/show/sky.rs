//! What the player sees of the weather: light, clouds, wind, rain and the wet ground.

use benskin_sim::{clouds::Clouds, fog};
use bevy::{
    light::{CascadeShadowConfig, CascadeShadowConfigBuilder, DirectionalLightShadowMap},
    prelude::*,
};

use crate::{
    bindings::fixed,
    bounce,
    daylight::{Daylight, MORNING, SKY_DAY},
    dome::{self, DomePlugin},
    glow::GlowPlugin,
    ground::Town,
    horizon::{self, HorizonPlugin},
    lamps::LampsViewPlugin,
    quality::{self, QualityChoice},
    show::beams::BeamsPlugin,
    travel::Stays,
    view::{self, DRY_ROUGHNESS, Earth},
    weather::{Day, Wetness},
    wet::{Sheet, Wet},
};

mod air;
mod moving;

pub(crate) use air::Air;
use moving::{is_seen, move_showers, spawn_showers, thicken_the_rain};

pub(crate) const LATERITE_DUST: Color = Color::srgb_u8(0xc9, 0x8b, 0x5e);
/// Drops in the air and on the ground, under the clouds: lighter than the sheet metal of the roofs.
pub(crate) const SKY_WATER: Color = Color::srgb_u8(0xd4, 0xde, 0xe2);
const SOAKED_ROUGHNESS: f32 = 0.45;
/// How much soaked ground mirrors: what Bevy gives a material by default. Dry ground is matte.
const SOAKED_REFLECTANCE: f32 = 0.5;
/// How far the hard shadows of a strong sun or of the evening reach, in metres.
pub(crate) const SHADOW_DISTANCE: f32 = 25.0;
/// Shadows that reach less far are not drawn, in metres: they would end before the bike.
const SHORTEST_SHADOWS: f32 = 1.0;
/// Share of that distance that the most detailed step covers.
const FIRST_CASCADE: f32 = 0.4;
const SHADOW_MAP: usize = 1024;

/// What the hour and the weather give together.
#[derive(Resource, Debug, Clone, Copy, PartialEq)]
pub(crate) struct StreetLight {
    /// The colour of the sky overhead.
    pub(crate) sky: LinearRgba,
    /// The colour of the sky just above the ground.
    pub(crate) horizon: LinearRgba,
    /// The same two before the clouds of the rain came, and the colour of those clouds.
    pub(crate) before_the_storm: [LinearRgba; 2],
    pub(crate) storm: LinearRgba,
    /// The colour that a white thing on level ground has, without any lamp.
    level: LinearRgba,
    /// How far the lamps are turned up, from 0 by day to 1 at night.
    pub(crate) lamps: f32,
}

impl StreetLight {
    pub(super) fn of(light: &Daylight, air: &Air) -> Self {
        let clear = air.without_the_storm();
        let sun = light.sun * (light.sunlight * air.through(light));
        let glow = light.glow * (light.skylight * air.sky_light);
        Self {
            sky: air.sky(light),
            horizon: air.horizon(light),
            before_the_storm: [clear.sky(light), clear.horizon(light)],
            storm: Air::under_the_storm(light),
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

/// Shows the weather.
pub struct SkyPlugin;

impl Plugin for SkyPlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(Air::dry())
            .insert_resource(StreetLight::of(&Daylight::at(MORNING), &Air::dry()))
            .add_plugins((
                LampsViewPlugin,
                GlowPlugin,
                BeamsPlugin,
                DomePlugin,
                HorizonPlugin,
                bounce::MirrorsTheStreet,
            ))
            .insert_resource(ClearColor(SKY_DAY))
            .init_resource::<GlobalAmbientLight>()
            .insert_resource(DirectionalLightShadowMap { size: SHADOW_MAP })
            .add_systems(Startup, (spawn_the_sun, spawn_showers, bounce::make))
            .add_systems(
                Update,
                (
                    change_the_air,
                    light_the_street,
                    (
                        haze,
                        dome::color,
                        horizon::color,
                        bounce::light_from_below,
                        wet_the_ground,
                        thicken_the_rain,
                        move_showers,
                    ),
                )
                    .chain()
                    .after(view::follow)
                    .after(quality::apply_quality),
            );
        app.register_required_components_with::<Camera3d, _>(|| Air::dry().fog(SKY_DAY.into()));
        // Rain is five minutes away, and the night twenty: whoever tries something can wait less.
        if cfg!(feature = "demo") {
            app.add_systems(Update, skip_ahead.before(change_the_air));
        }
    }
}

/// It is the moon too: the two never shine together. `light_the_street` places it.
fn spawn_the_sun(mut commands: Commands) {
    commands.spawn((Name::new("Sun"), Stays, DirectionalLight::default(), Transform::default()));
}

fn skip_ahead(keys: Res<ButtonInput<KeyCode>>, mut day: ResMut<Day>) {
    if keys.just_pressed(fixed::NEXT_WEATHER) {
        day.skip_to_the_next_warning();
    }
    if keys.just_pressed(fixed::NEXT_HOUR) {
        day.skip_an_hour();
    }
}

fn change_the_air(time: Res<Time>, day: Res<Day>, town: Option<Res<Town>>, mut air: ResMut<Air>) {
    let clouds = Clouds::at(day.weather(), day.hour(), day.second() as f32);
    let fog = town.map_or(0.0, |town| fog::thickness(town.0.region, day.hour()));
    let target = Air::towards(day.weather(), day.coming())
        .under(clouds)
        .in_the_wind(day.wind())
        .in_the_fog(fog);
    *air = air.next(target, time.delta_secs());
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
        ground.base.perceptual_roughness = share(DRY_ROUGHNESS, SOAKED_ROUGHNESS);
        ground.base.reflectance = share(0.0, SOAKED_REFLECTANCE);
    }
}

#[cfg(test)]
mod tests;
