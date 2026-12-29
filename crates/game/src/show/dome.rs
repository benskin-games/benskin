//! The sky behind everything: its colours, the sun, the moon, the stars and the clouds.
//!
//! Over Yaoundé or Douala the air is damp and full of dust, so the sky just above the roofs is
//! nearly white, and what stands far away fades into it. One shader draws it all, `dome.wesl`,
//! after the street, so that it only costs the pixels where the player sees the sky.

use std::f32::consts::TAU;

use bevy::{
    asset::{RenderAssetUsages, embedded_asset, embedded_path},
    camera::{CameraUpdateSystems, visibility::NoFrustumCulling},
    light::{NotShadowCaster, NotShadowReceiver},
    mesh::{Indices, PrimitiveTopology},
    prelude::*,
    render::render_resource::{AsBindGroup, ShaderType},
    shader::ShaderRef,
};

use fastrand::Rng;

use crate::{
    daylight::{Daylight, NIGHT_ENDS},
    mirror::Eye,
    quality::{self, QualityChoice},
    seeds::Seeds,
    sky::{Air, StreetLight},
    travel::{SkyTurn, Stays},
    view::CREAM,
    weather::{self, Day, DaysBefore},
    wet::embedded,
};

mod apart;
mod lightning;
mod noise;

/// From the player to the dome, in metres: nearer than the camera's limit.
const RADIUS: f32 = 900.0;
/// How high each ring of corners stands, in degrees. The lowest is under the edge of the ground.
const RINGS: [f32; 5] = [-12.0, 0.0, 20.0, 45.0, 90.0];
const AROUND: u32 = 24;
/// The dome is drawn before all else that one can see through, and even before the water.
const DRAWN_FIRST: f32 = -20_000.0;

/// How fast the wind takes the low clouds and the high ones, in heights of the low clouds each second,
/// and how much faster the low ones go in the strongest wind.
const LOW_WIND: Vec2 = Vec2::new(0.022, 0.012);
const HIGH_WIND: Vec2 = Vec2::new(0.012, -0.004);
const GUST: f32 = 5.0;
/// Each day starts somewhere in a square of clouds of this size, in heights of the low clouds. The layers
/// of noise have sizes that do not divide each other, so no place looks like another.
const ANYWHERE: f32 = 600.0;
/// How fast the low clouds change their shape, in heights of the low clouds each second: first the
/// bends of the large heaps, then the torn edges.
const BENDS: Vec2 = Vec2::new(-0.045, 0.06);
const EDGES: Vec2 = Vec2::new(0.013, 0.009);
/// How much of the clouds the damp air hides, for each height of the low clouds.
const DAMP: f32 = 0.035;
/// The shade of a cloud by day, as a share of its light side.
const SHADE: Vec3 = Vec3::new(0.52, 0.58, 0.67);
/// The bottom of a cloud at sunset, between the grey of the shade and the red of the sun.
const EVENING_SHADE: Vec3 = Vec3::new(0.62, 0.3, 0.27);
/// The sky overhead at sunset.
const DUSK: Vec3 = Vec3::new(0.42, 0.5, 0.78);

#[derive(Component)]
#[require(Stays)]
pub(crate) struct Dome;

/// How the sky looks now. `dome.wesl` says what each number is.
#[derive(Asset, AsBindGroup, TypePath, Debug, Clone, Default)]
pub(crate) struct Heaven {
    #[uniform(0)]
    look: Look,
    #[texture(1)]
    #[sampler(2)]
    noise: Option<Handle<Image>>,
    /// The low clouds that `apart.rs` drew.
    #[texture(3)]
    small: Option<Handle<Image>>,
}

#[derive(ShaderType, Debug, Clone, Copy, Default, PartialEq)]
struct Look {
    zenith: Vec4,
    horizon: Vec4,
    storm: Vec4,
    sun: Vec4,
    to_the_sun: Vec4,
    lit: Vec4,
    shade: Vec4,
    drift: Vec4,
    living: Vec4,
    steps: f32,
    flash: f32,
    flash_at: Vec2,
    turn: Vec4,
    haze: Vec4,
}

impl Material for Heaven {
    fn fragment_shader() -> ShaderRef {
        embedded(embedded_path!("dome/dome.wesl"))
    }

    // Everything solid is drawn before what one can see through, and hides the sky behind it.
    fn alpha_mode(&self) -> AlphaMode {
        AlphaMode::Blend
    }

    fn depth_bias(&self) -> f32 {
        DRAWN_FIRST
    }

    fn enable_prepass() -> bool {
        false
    }

    fn enable_shadows() -> bool {
        false
    }
}

/// Draws the sky. `SkyPlugin` calls `color` once the light of the frame is known.
pub(crate) struct DomePlugin;

impl Plugin for DomePlugin {
    fn build(&self, app: &mut App) {
        // A test has nothing to draw with.
        if app.world().contains_resource::<AssetServer>() {
            embedded_asset!(app, "dome/dome.wesl");
            app.add_plugins(MaterialPlugin::<Heaven>::default());
            apart::add_to(app);
        } else {
            app.init_resource::<Assets<Heaven>>();
        }
        app.init_resource::<apart::Apart>()
            .add_systems(Startup, spawn)
            .add_systems(PostUpdate, apart::fit.after(CameraUpdateSystems).after(color));
    }
}

fn spawn(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut heavens: ResMut<Assets<Heaven>>,
    images: Option<ResMut<Assets<Image>>>,
) {
    let noise = images.map(|mut images| images.add(noise::picture()));
    commands.spawn((
        Name::new("Sky"),
        Dome,
        Mesh3d(meshes.add(shape())),
        MeshMaterial3d(heavens.add(Heaven { noise, ..default() })),
        NotShadowCaster,
        NotShadowReceiver,
        NoFrustumCulling,
    ));
}

/// The seed of the day that the clouds belong to, and the hour a moment ago.
type LastSeen = Option<(u64, f32)>;

/// How long the picture of the sky stays the same on a light level, in seconds. Each change of it is an
/// upload, and the clouds are slow.
const SKY_WAITS: f32 = 0.1;

/// The dome follows the player, and shows the hour and the weather.
pub(crate) fn color(
    time: Res<Time>,
    (light, air, day, turn): (Res<StreetLight>, Res<Air>, Res<Day>, Option<Res<SkyTurn>>),
    (days, seeds): (Option<Res<DaysBefore>>, Option<Res<Seeds>>),
    tier: Option<Res<QualityChoice>>,
    camera: Single<&Transform, (Eye, Without<Dome>)>,
    (mut heavens, mut clouds_of, mut waited): (ResMut<Assets<Heaven>>, Local<LastSeen>, Local<f32>),
    mut domes: Query<(&MeshMaterial3d<Heaven>, &mut Transform), With<Dome>>,
) {
    let days = days.map(|days| *days).unwrap_or_default();
    let seeds = seeds.map(|seeds| *seeds).unwrap_or_default();
    let today = weather::seed_of(days.0, &seeds);
    // Another day has other clouds, and so has another game. But who saw the morning come goes on
    // under the same ones.
    let before = clouds_of.replace((today, day.hour()));
    let is_other = before.is_none_or(|(seen, hour)| seen != today && hour < SEES_THE_MORNING);
    let fresh = is_other.then(|| anywhere(today));
    let level = quality::now(tier);
    let steps = crate::probe::steps().unwrap_or(level.settings().cloud_steps);
    let turn = turn.map_or(Vec2::X, |it| it.back()).extend(0.0).extend(0.0);
    let flash = lightning::at(time.elapsed_secs(), air.rain(), &seeds);
    *waited += time.delta_secs();
    let may_wait = level.is_light() && fresh.is_none() && *waited < SKY_WAITS;
    let seconds = if may_wait { 0.0 } else { std::mem::take(&mut *waited) };
    for (material, mut place) in &mut domes {
        place.translation = camera.translation;
        // Lightning and a turn of the map are never late.
        let is_same =
            |look: &Look| (look.flash, look.flash_at, look.turn) == (flash.0, flash.1, turn);
        if may_wait && heavens.get(&material.0).is_some_and(|heaven| is_same(&heaven.look)) {
            continue;
        }
        let Some(mut heaven) = heavens.get_mut(&material.0) else { continue };
        let [drift, living] = fresh.unwrap_or([heaven.look.drift, heaven.look.living]);
        let drift = drifted(drift, air.wind(), seconds);
        let living = living + Vec4::from((BENDS, EDGES)) * seconds;
        let hour = Daylight::at(day.hour());
        heaven.look = Look { drift, living, ..Look::of(&hour, &light, &air) };
        heaven.look.steps = f32::from(steps);
        heaven.look.turn = turn;
        (heaven.look.flash, heaven.look.flash_at) = flash;
    }
}

/// Who was awake at this hour, 6:45, sees the same clouds at 7:00.
const SEES_THE_MORNING: f32 = NIGHT_ENDS - 0.25;

/// Where the day of this seed finds its clouds, and how they bend.
fn anywhere(seed: u64) -> [Vec4; 2] {
    let mut rng = Rng::with_seed(seed);
    std::array::from_fn(|_| Vec4::from_array(std::array::from_fn(|_| rng.f32() * ANYWHERE)))
}

/// Where the clouds are a moment later.
fn drifted(drift: Vec4, wind: f32, seconds: f32) -> Vec4 {
    let low = LOW_WIND * (1.0 + (GUST - 1.0) * wind);
    // Clouds that go to one side come from the other side of the picture.
    drift - Vec4::new(low.x, low.y, HIGH_WIND.x, HIGH_WIND.y) * seconds
}

impl Look {
    fn of(hour: &Daylight, light: &StreetLight, air: &Air) -> Self {
        let [zenith, horizon] = light.before_the_storm.map(|color| color.to_vec3());
        // Squared, as the sky is: seen from the lit street, it darkens sooner than the ground.
        let bright = hour.level().powi(2);
        let evening = hour.evening * hour.sun_is_up;
        // The red of the evening stays low, and overhead the sky is already blue.
        let zenith = zenith.lerp(DUSK * bright, 0.55 * evening);
        let white = CREAM.mix(&Color::WHITE, 0.6).to_linear().to_vec3();
        // The low sun colours the clouds, and shines on their bottom too.
        let lit = white * hour.sun.to_vec3() * bright * (1.0 + 0.7 * evening);
        let shade = (SHADE * bright).lerp(zenith, 0.45);
        let shade = shade.lerp(EVENING_SHADE * bright, 0.6 * evening);
        let shines = (hour.sunlight / 0.2).min(1.0) * (1.0 - air.storm);
        Self {
            zenith: zenith.extend(hour.lamps * (1.0 - hour.sun_is_up)),
            horizon: horizon.extend(DAMP),
            storm: light.storm.to_vec3().extend(air.storm),
            sun: hour.sun.to_vec3().extend(shines),
            to_the_sun: hour.to_its_disc.extend(hour.sun_is_up.round()),
            lit: lit.extend(cut(air.low_clouds)),
            shade: shade.extend(air.high_clouds),
            haze: light.horizon.to_vec3().extend(air.closes()),
            ..default()
        }
    }
}

/// The noise that covers this share of the sky lies above this value. The shader adds 0.6 of one even
/// noise to 0.4 of another, and this is the spread of such a sum.
fn cut(share: f32) -> f32 {
    let tail = |share: f32| (2.0 * 0.6 * 0.4 * share).sqrt();
    let share = share.clamp(0.0, 1.0);
    // Between the two tails, the sum is as even as the noise itself.
    let edge = 0.4 / 0.6 / 2.0;
    if share < edge {
        1.0 - tail(share)
    } else if share > 1.0 - edge {
        tail(1.0 - share)
    } else {
        1.0 - 0.4 - (share - edge) * 0.6
    }
}

fn shape() -> Mesh {
    let corners: Vec<Vec3> = RINGS
        .iter()
        .flat_map(|up| {
            (0..AROUND).map(move |step| {
                let turn = Quat::from_rotation_y(TAU * step as f32 / AROUND as f32);
                turn * Quat::from_rotation_x(up.to_radians()) * Vec3::NEG_Z * RADIUS
            })
        })
        .collect();
    let faces = (0..RINGS.len() as u32 - 1).flat_map(|ring| {
        (0..AROUND).flat_map(move |step| {
            let next = (step + 1) % AROUND;
            let [a, b] = [step, next].map(|step| ring * AROUND + step);
            let [c, d] = [a, b].map(|corner| corner + AROUND);
            [a, c, b, b, c, d]
        })
    });
    let normals: Vec<Vec3> = corners.iter().map(|corner| -corner.normalize()).collect();
    Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::default())
        .with_inserted_indices(Indices::U32(faces.collect()))
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, corners)
        .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, normals)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_player_sees_the_inside_of_the_dome() {
        for triangle in shape().triangles().unwrap() {
            let [a, b, c] = triangle.vertices;
            let faces = (b - a).cross(c - a);
            // The last ring is one point, so half of its triangles have no size.
            assert!(faces.length() < 1.0 || faces.dot(a) < 0.0, "{triangle:?}");
        }
    }

    #[test]
    fn the_camera_sees_as_far_as_the_dome() {
        assert!(RADIUS < 0.95 * PerspectiveProjection::default().far);
    }

    #[test]
    fn the_sky_is_drawn_before_all_that_one_can_see_through() {
        let farthest = -PerspectiveProjection::default().far;
        // The engine sorts by the distance plus the bias, and the water has a bias of its own.
        assert!(Heaven::default().depth_bias() < farthest - 500.0);
    }

    #[test]
    fn the_cut_leaves_the_share_of_the_noise_that_it_should() {
        for share in [0.0, 0.1, 0.3, 0.42, 0.7, 0.9, 1.0] {
            let cut = cut(share);
            let sums = (0..100u8).flat_map(|a| (0..100u8).map(move |b| (a, b)));
            let above = sums
                .filter(|&(a, b)| (0.6 * f32::from(a) + 0.4 * f32::from(b) + 0.5) / 100.0 > cut)
                .count();
            assert!((above as f32 / 10_000.0 - share).abs() < 0.015, "{share}: {above}");
        }
    }

    #[test]
    fn no_two_days_have_the_same_clouds() {
        let seeds = Seeds::default();
        let places: Vec<_> =
            (0..200).map(|days| anywhere(weather::seed_of(days, &seeds))[0]).collect();
        for (at, one) in places.iter().enumerate() {
            // Less than this apart, the second sky would show the clouds of the first one.
            let near = places[..at].iter().filter(|it| it.xy().distance(one.xy()) < 1.0);
            assert!(near.count() == 0, "day {at}");
        }
    }

    #[test]
    fn another_game_has_other_clouds_on_the_same_day() {
        let [one, other] = [1, 2].map(|game| Seeds(benskin_sim::seeds::Seeds::of_game(game)));
        let places = [one, other].map(|seeds| anywhere(weather::seed_of(0, &seeds)));
        assert_ne!(places[0], places[1]);
    }

    #[test]
    fn strong_wind_takes_the_low_clouds_faster_and_the_high_ones_do_not_care() {
        let [calm, windy] = [0.0, 1.0].map(|wind| drifted(Vec4::ZERO, wind, 10.0));
        assert!(windy.xy().length() > 3.0 * calm.xy().length());
        assert_eq!(windy.zw(), calm.zw());
    }
}
