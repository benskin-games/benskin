//! What the player sees of the weather: light, clouds, wind, rain and the wet ground.

use benskin_sim::{clouds::Clouds, country::Laid, fog};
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
    show::needless_shadows::NeedlessShadowsPlugin,
    show::sun_map::SunMapPlugin,
    travel::{SkyTurn, Stays},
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
/// Nobody sees shadows paler than this, from 0 to 1, so they are not drawn.
const PALEST_SHADOWS: f32 = 0.02;
/// Share of that distance that the most detailed step covers.
const FIRST_CASCADE: f32 = 0.4;
const SHADOW_MAP: usize = 1024;
/// In how many steps of detail the shadows of a day without a strong sun lie. Each one draws the town again.
const EVERYDAY_CASCADES: usize = 2;
/// The sharpest shadows reach this far at most, in metres, however far the others do.
const SHARPEST_SHADOWS: f32 = 24.0;

/// For a picture without a map.
const NOWHERE: Laid = Laid { at: (0.0, 0.0), turn: 0.0 };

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
                (SunMapPlugin, NeedlessShadowsPlugin),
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
                    reach_of_the_shadows,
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
        app.register_required_components_with::<Camera3d, _>(|| {
            Air::dry().fog(SKY_DAY.into(), NOWHERE)
        });
        // Rain is five minutes away, and the night twenty: whoever tries something can wait less.
        if cfg!(feature = "demo") {
            app.add_systems(Update, skip_ahead.before(change_the_air));
        }
    }
}

/// The part of the sunlight that comes through thin air so scattered that nothing keeps it out. The
/// engine has only black shadows: the more light this part has, the paler they are.
#[derive(Component)]
pub(crate) struct Scattered;

/// It is the moon too: the two never shine together. `light_the_street` places it.
fn spawn_the_sun(mut commands: Commands) {
    let near = near_shadows(1, SHADOW_DISTANCE);
    commands.spawn((
        Name::new("Sun"),
        Stays,
        DirectionalLight::default(),
        Transform::default(),
        near,
    ));
    commands.spawn((
        Name::new("Scattered sun"),
        Scattered,
        Stays,
        DirectionalLight { illuminance: 0.0, ..default() },
        Transform::default(),
        Visibility::Hidden,
    ));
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
        .raining(day.rainfall())
        .under(clouds)
        .in_the_wind(day.wind())
        .in_the_fog(fog);
    *air = air.next(target, time.delta_secs());
}

pub(crate) fn light_the_street(
    (day, air, sky_turn): (Res<Day>, Res<Air>, Option<Res<SkyTurn>>),
    mut street: ResMut<StreetLight>,
    mut sky: ResMut<ClearColor>,
    mut sky_light: ResMut<GlobalAmbientLight>,
    tier: Option<Res<QualityChoice>>,
    mut suns: Query<(&mut DirectionalLight, &mut Transform, &mut Visibility, Has<Scattered>)>,
) {
    let hour = Daylight::at(day.hour());
    let now = StreetLight::of(&hour, &air);
    sky.0 = now.sky.into();
    street.set_if_neq(now);
    sky_light.color = hour.glow.into();
    sky_light.brightness = hour.sky_brightness() * air.sky_light;

    // Only a strong sun and the evening cast sharp shadows, and only on a tier that can pay for a
    // second drawing of the street. The two highest ones of a computer cast them whenever there is
    // a shade at all.
    let tier = tier.map(|choice| choice.settings());
    let every_day = tier.as_ref().is_some_and(|tier| tier.everyday_shadow_distance.is_some());
    let usual = if every_day { air.shade(&hour) } else { 0.0 };
    let turn = sky_turn.map_or(Quat::IDENTITY, |it| it.turn());
    let strength = air.shadow_strength(&hour).max(usual);
    let has_shadows = strength > PALEST_SHADOWS && tier.is_none_or(|tier| tier.shadows);
    for (mut light, mut place, mut visibility, is_scattered) in &mut suns {
        let hard = if has_shadows { strength } else { 1.0 };
        let share = if is_scattered { 1.0 - hard } else { hard };
        let shadows = has_shadows && !is_scattered;
        light.color = hour.sun.into();
        light.illuminance = hour.illuminance() * air.through(&hour) * share;
        place.look_to(turn * -hour.to_the_sun, Vec3::Y);
        let shown = if share > 0.0 { Visibility::Inherited } else { Visibility::Hidden };
        visibility.set_if_neq(shown);
        if light.shadow_maps_enabled != shadows {
            light.shadow_maps_enabled = shadows;
        }
    }
}

/// A strong sun and the evening draw long shadows, which must reach far. On other days the soft shade of
/// the sun map is enough far away, and a short reach draws the town fewer times.
pub(crate) fn reach_of_the_shadows(
    day: Res<Day>,
    air: Res<Air>,
    tier: Option<Res<QualityChoice>>,
    mut suns: Query<&mut CascadeShadowConfig, Without<Scattered>>,
) {
    let Some(settings) = tier.map(|choice| choice.settings()) else { return };
    let Some(everyday) = settings.everyday_shadow_distance else { return };
    let is_hard = air.shadow_strength(&Daylight::at(day.hour())) > PALEST_SHADOWS;
    let reach = f32::from(if is_hard { settings.shadow_distance } else { everyday });
    let steps = if is_hard { settings.cascades } else { EVERYDAY_CASCADES };
    let steps = match std::env::var("BENSKIN_PROBE").as_deref() {
        Ok("one") => 1,
        Ok("four") => 4,
        _ => steps,
    };
    let wanted = near_shadows(steps, reach);
    for mut shadows in &mut suns {
        // The reach can be the same on both kinds of day.
        if shadows.bounds != wanted.bounds {
            *shadows = wanted.clone();
        }
    }
}

/// Shadows of the street up to `reach` metres from the player, in `cascades` steps of detail.
pub(crate) fn near_shadows(cascades: usize, reach: f32) -> CascadeShadowConfig {
    CascadeShadowConfigBuilder {
        // The browser keeps one cascade. This dates from WebGL2, which could not draw more.
        num_cascades: if cfg!(target_arch = "wasm32") { cascades.min(1) } else { cascades },
        first_cascade_far_bound: (reach * FIRST_CASCADE).min(SHARPEST_SHADOWS),
        maximum_distance: reach,
        ..default()
    }
    .build()
}

fn haze(
    (air, light): (Res<Air>, Res<StreetLight>),
    town: Option<Res<Town>>,
    mut views: Query<&mut DistanceFog>,
) {
    let laid = town.map_or(NOWHERE, |town| town.0.region.laid());
    for mut view in &mut views {
        *view = air.fog(light.horizon, laid);
    }
}

/// Changes the water on a material, unless nobody would see it.
fn flood(materials: &mut Assets<Wet>, id: AssetId<Wet>, sheet: Sheet) -> bool {
    let Some(now) = materials.get(id).map(|wet| wet.extension.sheet) else { return false };
    let changes = [(now.film, sheet.film), (now.rain, sheet.rain), (now.wind, sheet.wind)];
    if !changes.into_iter().any(|(now, next)| is_seen(now, next)) {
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
    let sheet = Sheet { film: wetness.0, rain: air.rain, wind: air.wind, ..default() };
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
