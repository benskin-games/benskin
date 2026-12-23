//! The light of day and night: one time drives the sun or moon, the sky, the shadows and the lamps.
//!
//! One directional light is the sun by day and the moon by night. The browser draws with WebGPU,
//! which would allow a second one, but each one costs time on a phone, and every platform, OpenGL
//! phones included, then shows the same.
//!
//! Only this module writes that light, the light of the sky, the background and the shadows. What
//! else changes them, such as the weather, says so in [`WeatherLight`].

use benskin_sim::tariffs::Tariffs;
use bevy::{
    asset::AssetEventSystems,
    light::{
        CascadeShadowConfig, CascadeShadowConfigBuilder, DirectionalLightShadowMap,
        GlobalAmbientLight,
    },
    mesh::VertexAttributeValues,
    prelude::*,
};

use crate::{lamps::LampsPlugin, view::Earth};

/// The daylight starts at this hour.
const FIRST_DAYLIGHT: f32 = 7.0;
/// The last hour of daylight.
const LAST_DAYLIGHT: f32 = 17.0;
/// 15 hours on the clock of the game are one working day of the rules. The game starts at 08:00,
/// and the clock stops at 22:00. From an earlier chosen time it also runs to 22:00.
const WORKING_DAY_HOURS: f32 = 15.0;
/// The working day ends, and the clock stops, here.
const END_OF_WORK: f32 = FIRST_DAYLIGHT + WORKING_DAY_HOURS;
/// The hours from the last daylight to the first one of the next day.
const DARK_HOURS: f32 = 24.0 - (LAST_DAYLIGHT - FIRST_DAYLIGHT);
const DEFAULT_START: f32 = 8.0;

// On level ground, sun and sky add up to 1 for the camera in the simple measure: a Lambert sun and
// the whole sky. The shader gives back only 0.452 of the sky, so on screen level ground is not
// exactly the approved colour.
pub(crate) const SUNLIGHT: f32 = 4_900.0;
pub(crate) const SKY_LIGHT: f32 = 250.0;
/// From the ground to the sun of #84: low, on the right and behind the player. The sun of the day
/// keeps its height. A sun that climbs would flatten the holes.
const TO_THE_SUN: Vec3 = Vec3::new(18.0, 18.0, 28.0);
// How far to the right of straight behind a player who rides towards -z the sun stands, in
// degrees, at the first and last hour of daylight. It never stands on the left: the ground tilts
// sideways under some potholes of this street, and on the mirrored path they would show worse than
// under #84, down to 0.98 of it riding out and 0.81 riding back in the model of the tests. This fits
// this street: check it again if the potholes move. It never stands straight behind either, where
// ruts would vanish. Nor far to the side: #84 asks the far wall of a pothole to be 1.5 times as
// bright as the near one.
const MORNING_TURN: f32 = 45.0;
const EVENING_TURN: f32 = 30.0;
/// `sky_day` of the approved palette.
pub(crate) const DAY_SKY: Color = Color::srgb_u8(0x9e, 0xc7, 0xe0);
/// `sky_night` of the approved palette.
const NIGHT_SKY: Color = Color::srgb_u8(0x1b, 0x23, 0x40);

/// The light at one stage of the evening, `after` hours past the last daylight. Dawn goes through
/// the same stages the other way round.
struct Stage {
    after: f32,
    sun_color: Color,
    illuminance: f32,
    sky_color: Color,
    sky_brightness: f32,
    background: Color,
}

const DAY: Stage = Stage {
    after: 0.0,
    sun_color: Color::WHITE,
    illuminance: SUNLIGHT,
    sky_color: Color::WHITE,
    sky_brightness: SKY_LIGHT,
    background: DAY_SKY,
};
// 18:15 and 05:45. The sun is warm, towards `street_lamp` of the palette.
const SUNSET: Stage = Stage {
    after: 1.25,
    sun_color: Color::srgb_u8(0xff, 0xc4, 0x8a),
    illuminance: 3_800.0,
    sky_color: Color::srgb_u8(0xe8, 0xd0, 0xe0),
    sky_brightness: 220.0,
    background: Color::srgb_u8(0xe8, 0xa5, 0x7c),
};
// From 19:00 to 05:00. Moon and night sky each give a little over a quarter of the luminance of
// their day light, or asphalt cannot be told from the dark around it. Their pale blue keeps asphalt
// from looking like the water of a puddle. Both shrink about alike from the day, so the relief keeps
// the contrast that it has by day. A weaker moon loses the first pothole on the way back at 19:00,
// where its L* is nearest to the bound of the tests.
const NIGHT: Stage = Stage {
    after: 2.0,
    sun_color: Color::srgb_u8(0xc8, 0xd4, 0xf0),
    illuminance: 2_150.0,
    sky_color: Color::srgb_u8(0xb8, 0xc6, 0xec),
    sky_brightness: 128.0,
    background: NIGHT_SKY,
};
/// The sun sinks to this height at [`SUNSET`], then rises again as the moon. In degrees.
///
/// It sinks no lower, for long shadows would cost a road that is easy to read. A slope of the
/// ground shows up to [`STEEPEST_SHOWN`], which is 24.2 degrees: under a lower sun, ordinary dips
/// get no sunlight and become black patches that look like holes.
const LOWEST_HEIGHT: f32 = 25.0;

/// The light sees each slope of the ground this many times steeper than it is. The real slopes are
/// too gentle to show a hole.
const SHOWN_SLOPE: f32 = 8.0;
/// No slope looks steeper than this. A slope that turns away from the sun would look black.
const STEEPEST_SHOWN: f32 = 0.45;
// Perceptual roughness. Bevy's diffuse term, `Fd_Burley` in `bevy_pbr/src/render/pbr_lighting.wesl`,
// lights more the faces that turn away from a sun behind the viewer when they are rough, and dims
// the grazing faces towards a sun ahead when they are smooth. The player sees the ground both
// ways, so it stays rough. Everything else is half rough, or it looks flat.
//
// On the way back, captures showed the first pothole at 1.31 with a ground roughness of 0.5 and at
// 1.58 to 1.61 over the day with 1, against 1.58 before #31. The model of the tests leaves out the
// shine that the ground had then, and does not show this.
pub(crate) const GROUND_ROUGHNESS: f32 = 1.0;
const MATTE_ROUGHNESS: f32 = 0.5;
/// The share of the weather's change to the sun or moon that is left at full night. The moon is
/// what shows the road then, so rain leaves 0.75 of it and not the 0.4 that it leaves of the sun.
const NIGHT_WEATHER_SHARE: f32 = 5.0 / 12.0;
/// The shortest shadow distance, in metres: Bevy panics when it is not above its nearest one.
const SHORTEST_SHADOW: f32 = 1.0;
/// The widest shadow map, in pixels: what the highest quality tier asks for. WebGPU guarantees
/// textures twice as wide.
const LARGEST_SHADOW_MAP: usize = 4096;
/// The most shadow cascades: Bevy 0.20.1 draws no more for one light.
const MOST_CASCADES: usize = 4;
/// How far from the camera the hard shadows of a strong sun reach, in metres.
pub(crate) const SHADOW_DISTANCE: f32 = 25.0;

/// The time on the street.
#[derive(Resource, Debug, Clone, Copy, PartialEq)]
pub struct TimeOfDay(f32);

impl TimeOfDay {
    /// The time `hours` after midnight. It wraps around after 24 hours.
    #[must_use]
    pub fn new(hours: f32) -> Self {
        Self(hours.rem_euclid(24.0))
    }

    /// Hours since midnight.
    #[must_use]
    pub fn hours(self) -> f32 {
        self.0
    }

    /// Reads a time such as `13:00` or `8:30`.
    #[must_use]
    pub fn parse(text: &str) -> Option<Self> {
        let (hours, minutes) = text.split_once(':')?;
        // `parse` alone would accept a sign.
        let digits = |part: &str| part.bytes().all(|byte| byte.is_ascii_digit());
        let shaped = (1..=2).contains(&hours.len()) && minutes.len() == 2;
        if !(shaped && digits(hours) && digits(minutes)) {
            return None;
        }
        let (hours, minutes): (u8, u8) = (hours.parse().ok()?, minutes.parse().ok()?);
        let valid = hours < 24 && minutes < 60;
        valid.then(|| Self(f32::from(hours) + f32::from(minutes) / 60.0))
    }
}

impl Default for TimeOfDay {
    fn default() -> Self {
        Self(DEFAULT_START)
    }
}

/// The time the game starts at: from `--time` in `arguments`, or else `built_in`, or else 08:00
/// when `built_in` is empty or wrong. Both `--time 13:00` and `--time=13:00` work.
///
/// Other arguments are ignored, because the updater passes its own.
///
/// # Errors
///
/// Returns the text after `--time` that is not a time, empty when `--time` has no value.
pub fn start_time(
    arguments: impl IntoIterator<Item = String>,
    built_in: Option<&str>,
) -> Result<TimeOfDay, String> {
    let mut arguments = arguments.into_iter();
    let option = arguments.find_map(|argument| match argument.strip_prefix("--time") {
        // The value is the next argument.
        Some("") => Some(None),
        rest => rest?.strip_prefix('=').map(|value| Some(value.to_owned())),
    });
    let chosen = option.map(|value| value.or_else(|| arguments.next()).unwrap_or_default());
    match chosen {
        Some(text) => TimeOfDay::parse(&text).ok_or(text),
        None => Ok(built_in.and_then(TimeOfDay::parse).unwrap_or_default()),
    }
}

/// Sets the start time of `app` from the command line, or from `BENSKIN_TIME` at build time, which
/// is all that a browser has. Call it after adding `DefaultPlugins`, so that its messages show.
///
/// Returns how to exit when the time after `--time` is wrong. A wrong `BENSKIN_TIME` only logs an
/// error: a player cannot change it, and the game then starts at the default time.
#[must_use]
pub fn choose_start_time(app: &mut App) -> Option<AppExit> {
    let arguments = std::env::args_os().map(|argument| argument.to_string_lossy().into_owned());
    let built_in = option_env!("BENSKIN_TIME");
    if let Some(text) = built_in.filter(|text| !text.is_empty() && TimeOfDay::parse(text).is_none())
    {
        error!("BENSKIN_TIME was {text:?}, which is not a time such as 13:00");
    }
    match start_time(arguments, built_in) {
        Ok(start) => {
            app.insert_resource(start);
            None
        }
        Err(text) => {
            error!("{text:?} is not a time. Use hours and minutes, such as --time 13:00");
            Some(AppExit::error())
        }
    }
}

/// Everything that lights the street at one time.
#[derive(Debug, Clone, Copy)]
pub struct Light {
    /// Unit vector from the ground to the sun.
    pub to_sun: Vec3,
    /// Colour of the sunlight.
    pub sun_color: Color,
    /// Strength of the sunlight, in lux.
    pub illuminance: f32,
    /// Colour of the light from the sky.
    pub sky_color: Color,
    /// Strength of the light from the sky, in cd/m².
    pub sky_brightness: f32,
    /// What shows behind everything.
    pub background: Color,
}

/// How many hours `time` is into the dark: 0 from 07:00 to 17:00, then it rises until midnight and
/// falls back to 0 at 07:00. So dawn mirrors sunset, and nothing jumps at midnight.
pub(crate) fn hours_into_the_dark(time: TimeOfDay) -> f32 {
    let since = (time.0 - LAST_DAYLIGHT).rem_euclid(24.0);
    if since < DARK_HOURS { since.min(DARK_HOURS - since) } else { 0.0 }
}

/// From 0 by day to 1 at full night, as the light of the hour darkens.
pub(crate) fn darkness(time: TimeOfDay) -> f32 {
    smooth(DAY.after, NIGHT.after, hours_into_the_dark(time))
}

/// From 0 at `from` to 1 at `to`, level at both ends, so that no change starts with a jolt.
pub(crate) fn smooth(from: f32, to: f32, at: f32) -> f32 {
    let share = ((at - from) / (to - from)).clamp(0.0, 1.0);
    share * share * (3.0 - 2.0 * share)
}

/// How far right of straight behind the sun or moon stands, in degrees. It comes back to the
/// morning side through the night, so it never crosses the road.
fn turn(time: TimeOfDay) -> f32 {
    let since = (time.0 - LAST_DAYLIGHT).rem_euclid(24.0);
    if since < DARK_HOURS {
        EVENING_TURN.lerp(MORNING_TURN, smooth(0.0, DARK_HOURS, since))
    } else {
        let day = (time.0 - FIRST_DAYLIGHT) / (LAST_DAYLIGHT - FIRST_DAYLIGHT);
        MORNING_TURN.lerp(EVENING_TURN, day)
    }
}

/// The light at `time`.
///
/// The daylight goes from 07:00 to 17:00. The night goes from 19:00 to 05:00. The bike rides
/// towards -z, with +x on its right. The weather is not part of it: see [`WeatherLight`].
#[must_use]
pub fn light_at(time: TimeOfDay) -> Light {
    let dark = hours_into_the_dark(time);
    let (sine, cosine) = turn(time).to_radians().sin_cos();
    let level = TO_THE_SUN.xz().length();
    // By day the sun keeps its height, then it sinks towards the horizon and comes back.
    let sunk = smooth(DAY.after, SUNSET.after, dark) - smooth(SUNSET.after, NIGHT.after, dark);
    let lowest = level * LOWEST_HEIGHT.to_radians().tan();
    let height = TO_THE_SUN.y.lerp(lowest, sunk);
    let [from, to] = if dark < SUNSET.after { [DAY, SUNSET] } else { [SUNSET, NIGHT] };
    let share = smooth(from.after, to.after, dark);
    // A mix of two colours is not exactly either of them, and by day the colours are exact.
    let mix = |from: Color, to: Color| match share {
        0.0 => from,
        1.0 => to,
        _ => Color::LinearRgba(from.to_linear().mix(&to.to_linear(), share)),
    };
    Light {
        to_sun: Vec3::new(level * sine, height, level * cosine).normalize(),
        sun_color: mix(from.sun_color, to.sun_color),
        illuminance: from.illuminance.lerp(to.illuminance, share),
        sky_color: mix(from.sky_color, to.sky_color),
        sky_brightness: from.sky_brightness.lerp(to.sky_brightness, share),
        background: mix(from.background, to.background),
    }
}

/// How the weather changes the light of the hour, as shares of it. The default changes nothing.
#[derive(Resource, Debug, Clone, Copy, PartialEq)]
pub struct WeatherLight {
    /// Share of the light of the sun. Less of it reaches the moon: see [`NIGHT_WEATHER_SHARE`].
    pub sunlight: f32,
    /// Share of the light of the sky.
    pub sky_light: f32,
    /// Share of each linear channel of the background.
    pub background: Vec3,
    /// Whether the sun or moon is strong enough to cast hard shadows.
    pub hard_shadows: bool,
}

impl Default for WeatherLight {
    fn default() -> Self {
        Self { sunlight: 1.0, sky_light: 1.0, background: Vec3::ONE, hard_shadows: false }
    }
}

/// The systems that set the light. Write [`WeatherLight`] before them, and read the light after.
#[derive(SystemSet, Debug, Clone, PartialEq, Eq, Hash)]
pub(crate) struct LightTheStreet;

/// The light on level ground at `time`, as a share of the light of the day: exactly 1 by day.
///
/// What shines by itself, such as the drawn rain, is dimmed by it, or it would glow at night.
pub(crate) fn daylight_share(time: TimeOfDay) -> f32 {
    if hours_into_the_dark(time) == 0.0 {
        return 1.0;
    }
    let light = light_at(time);
    let sun = light.sun_color.to_linear().luminance() * light.illuminance;
    let sky = light.sky_color.to_linear().luminance() * light.sky_brightness;
    (sun + sky) / (SUNLIGHT + SKY_LIGHT)
}

/// What a weak phone can lower, filled from the quality tier. A change takes effect at once.
#[derive(Resource, Debug, Clone, Copy)]
pub struct LightSettings {
    /// Whether the sun may cast shadows. It casts them only under a strong sun, as
    /// [`WeatherLight::hard_shadows`] says: they cost a second drawing of the street.
    pub shadows: bool,
    /// Width and height of the shadow map, in pixels. The game keeps it from 1 to
    /// [`LARGEST_SHADOW_MAP`] and rounds it up to a power of two.
    pub shadow_map_size: usize,
    /// How far from the camera shadows reach, in metres.
    pub shadow_distance: f32,
    /// How many shadow cascades cover that distance. The game keeps it from 1 to 4, and the
    /// browser always draws one.
    pub cascades: usize,
    /// How many street lamps light at once, the nearest to the camera first. It can be 0: their
    /// heads still glow.
    pub street_lamps: usize,
}

impl Default for LightSettings {
    fn default() -> Self {
        Self {
            shadows: true,
            shadow_map_size: 1024,
            shadow_distance: SHADOW_DISTANCE,
            cascades: 1,
            street_lamps: 3,
        }
    }
}

/// Which way ground seems to face, when `slope` is how much it falls towards +x and +z for each
/// metre.
///
/// The shading then shows more relief, while the shape, the collider and the triangles stay the
/// same.
#[must_use]
pub fn show_slope(slope: Vec2) -> Vec3 {
    let slope = slope * SHOWN_SLOPE;
    let shown = slope / (1.0 + (slope / STEEPEST_SHOWN).length_squared()).sqrt();
    Vec3::new(shown.x, 1.0, shown.y).normalize()
}

/// The same rule for the face of a shape that looks along `normal`.
///
/// A face that no slope of the ground can show, such as a wall or a face below, stays as it is.
/// The rule would turn a wall into a gentle slope.
#[must_use]
pub fn exaggerate(normal: Vec3) -> Vec3 {
    if normal.y <= 0.0 || normal.xz().length() >= STEEPEST_SHOWN * normal.y {
        return normal;
    }
    show_slope(normal.xz() / normal.y)
}

/// Exaggerates every normal of a mesh that stands in the world with `rotation`.
#[must_use]
pub fn exaggerate_mesh(mut mesh: Mesh, rotation: Quat) -> Mesh {
    if let Some(VertexAttributeValues::Float32x3(normals)) =
        mesh.attribute_mut(Mesh::ATTRIBUTE_NORMAL)
    {
        for normal in normals {
            // The vertical is the one of the world, not the one of the mesh.
            let shaded = exaggerate(rotation * Vec3::from(*normal));
            *normal = (rotation.inverse() * shaded).to_array();
        }
    }
    mesh
}

/// A material without any shine: a shine adds a white haze that hides the approved colours.
#[must_use]
pub fn matte(color: Color) -> StandardMaterial {
    StandardMaterial {
        base_color: color,
        perceptual_roughness: MATTE_ROUGHNESS,
        reflectance: 0.0,
        ..default()
    }
}

/// The material of the drawn ground: white, as its corners carry the colours.
#[must_use]
pub fn matte_ground() -> StandardMaterial {
    StandardMaterial { perceptual_roughness: GROUND_ROUGHNESS, ..matte(Color::WHITE) }
}

/// A loaded model brings its own material, with the shine that Bevy gives by default.
///
/// This makes each new material that shines as matte as [`matte`] does, and keeps its colour and
/// textures. A material without shine stays as it is. A model cannot keep a shine yet: that needs
/// a way to mark its material, which this system would then skip.
///
/// The ground is left alone: it shines when it is wet.
///
/// It does not touch `metallic`, so a metal still shines.
fn take_off_the_shine(
    mut events: MessageReader<AssetEvent<StandardMaterial>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    earth: Option<Res<Earth>>,
) {
    for event in events.read() {
        // Only new ones: a change made here would come back as `Modified`.
        let AssetEvent::Added { id } = *event else { continue };
        if earth.as_ref().is_some_and(|earth| earth.0.id() == id) {
            continue;
        }
        let shines = |material: &StandardMaterial| material.reflectance != 0.0;
        // Asking to write marks the material as changed, even when nothing changes.
        if materials.get(id).is_some_and(shines)
            && let Some(mut material) = materials.get_mut(id)
        {
            material.reflectance = 0.0;
            material.perceptual_roughness = MATTE_ROUGHNESS;
        }
    }
}

/// The sun or moon, the sky, the shadows, the lamps, the clock and the matte materials.
pub struct LightPlugin;

/// Applies [`LightSettings`] to the directional light. The quality tiers need it without the rest
/// of the light, so they and [`LightPlugin`] add it through [`add_light_settings`].
struct LightSettingsPlugin;

/// Adds [`LightSettings`] and what applies them, once.
pub(crate) fn add_light_settings(app: &mut App) {
    if !app.is_plugin_added::<LightSettingsPlugin>() {
        app.add_plugins(LightSettingsPlugin);
    }
}

impl Plugin for LightSettingsPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<LightSettings>().add_systems(
            Update,
            apply_settings
                .run_if(
                    resource_changed::<LightSettings>
                        .or_eager(resource_exists_and_changed::<WeatherLight>),
                )
                .in_set(LightTheStreet),
        );
    }
}

impl Plugin for LightPlugin {
    fn build(&self, app: &mut App) {
        add_light_settings(app);
        app.add_plugins(LampsPlugin)
            .init_resource::<TimeOfDay>()
            .init_resource::<WeatherLight>()
            .init_resource::<ClearColor>()
            .init_resource::<GlobalAmbientLight>()
            .init_resource::<DirectionalLightShadowMap>()
            // After `Startup`, as the lamps: a light spawned among the street changes the order in
            // which the street spawns, and with it the path of the ride of the bench.
            .add_systems(PostStartup, (spawn_sun, wind_clock))
            .add_systems(
                Update,
                (
                    tick,
                    apply_light.run_if(
                        resource_changed::<TimeOfDay>.or_eager(resource_changed::<WeatherLight>),
                    ),
                )
                    .chain()
                    .in_set(LightTheStreet),
            )
            // An app without assets has no material to load, and no such message.
            .add_systems(
                PostUpdate,
                take_off_the_shine
                    .after(AssetEventSystems)
                    .run_if(resource_exists::<Messages<AssetEvent<StandardMaterial>>>),
            );
    }
}

/// The only directional light of the game.
#[derive(Component)]
struct Sun;

fn spawn_sun(mut commands: Commands) {
    commands.spawn((Name::new("Sun"), Sun, DirectionalLight::default()));
}

/// How fast the clock runs.
#[derive(Resource)]
struct HoursPerSecond(f32);

fn wind_clock(mut commands: Commands) -> Result {
    let day = Tariffs::shipped()?.time.day.max(1);
    commands.insert_resource(HoursPerSecond(WORKING_DAY_HOURS / day as f32));
    Ok(())
}

/// `Time` stands still while the game is paused, and so does this clock.
fn tick(time: Res<Time>, speed: Res<HoursPerSecond>, mut now: ResMut<TimeOfDay>) {
    // A later chosen time stays: the clock never goes back.
    let stop = END_OF_WORK.max(now.0);
    let later = TimeOfDay((now.0 + time.delta_secs() * speed.0).min(stop));
    now.set_if_neq(later);
}

fn apply_light(
    now: Res<TimeOfDay>,
    weather: Res<WeatherLight>,
    sun: Single<(&mut DirectionalLight, &mut Transform), With<Sun>>,
    mut sky: ResMut<GlobalAmbientLight>,
    mut background: ResMut<ClearColor>,
) {
    let light = light_at(*now);
    let (mut sun, mut transform) = sun.into_inner();
    sun.color = light.sun_color;
    let at_night = 1.0 + (weather.sunlight - 1.0) * NIGHT_WEATHER_SHARE;
    sun.illuminance = light.illuminance * weather.sunlight.lerp(at_night, darkness(*now));
    transform.look_to(-light.to_sun, Vec3::Y);
    sky.color = light.sky_color;
    sky.brightness = light.sky_brightness * weather.sky_light;
    background.0 = if weather.background == Vec3::ONE {
        light.background
    } else {
        // Channel by channel, so that rain at night is a darker night, not a grey day.
        let colour = light.background.to_linear().to_vec3() * weather.background;
        LinearRgba::from_vec3(colour).into()
    };
}

fn apply_settings(
    settings: Res<LightSettings>,
    weather: Option<Res<WeatherLight>>,
    mut suns: Query<(&mut DirectionalLight, &mut CascadeShadowConfig)>,
    map: Option<ResMut<DirectionalLightShadowMap>>,
) {
    // Without any weather, the settings alone decide.
    let shadows = settings.shadows && weather.is_none_or(|weather| weather.hard_shadows);
    // Bevy rounds another size up itself, with a warning, when the resource changed.
    let size = settings.shadow_map_size.clamp(1, LARGEST_SHADOW_MAP).next_power_of_two();
    if let Some(mut map) = map
        && map.size != size
    {
        map.size = size;
    }
    let distance = settings.shadow_distance.max(SHORTEST_SHADOW);
    // The browser keeps one cascade. WebGL2 set that limit. WebGPU draws up to four, but each one
    // draws the street again, and nobody has measured that on a phone yet.
    let num_cascades =
        if cfg!(target_arch = "wasm32") { 1 } else { settings.cascades.clamp(1, MOST_CASCADES) };
    let usual = CascadeShadowConfigBuilder::default();
    let cascades: CascadeShadowConfig = CascadeShadowConfigBuilder {
        num_cascades,
        maximum_distance: distance,
        // A short distance would otherwise end before the first cascade does.
        first_cascade_far_bound: usual.first_cascade_far_bound.min(distance / 2.0),
        ..usual
    }
    .build();
    for (mut sun, mut config) in &mut suns {
        sun.shadow_maps_enabled = shadows;
        *config = cascades.clone();
    }
}
