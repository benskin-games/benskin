//! The wave that a hard hit sends through the air. Nothing is drawn for it: it bends the picture of
//! the street behind it a little, as hot air does, while it runs away from the hit on all sides.
//!
//! `air_wave.wesl` bends the finished picture of the camera, and only while a wave runs.

use bevy::{
    asset::{embedded_asset, embedded_path},
    core_pipeline::fullscreen_material::{FullscreenMaterial, FullscreenMaterialPlugin},
    prelude::*,
    render::{RenderApp, extract_component::ExtractComponent, render_resource::ShaderType},
    shader::ShaderRef,
};

use crate::{bike, ground::Shape, knock::Knocked, mirror::Eye, wet::embedded};

/// Speed that a hit takes from the bike for the strongest wave, in metres per second, and the speed
/// up to which the wave is the weakest.
const STRONGEST: f32 = 14.0;
const WEAKEST: f32 = 5.0;
/// How far the street behind the weakest and the strongest wave seems to move, in metres.
const BENDS: (f32, f32) = (0.1, 0.22);
/// How fast it runs, in metres per second. A real one is so fast that nobody would see it.
const RUNS: f32 = 18.0;
/// How long it runs, in seconds.
const LIFE: f32 = 0.4;
/// Where it starts, in metres from the hit.
const STARTS: f32 = 0.3;
/// Close to the hit it bends little, or it would deform the bike and its driver. From this distance on
/// it bends all it can, in metres.
const FULL_FROM: f32 = 2.0;
/// How thick the pressed air is at the start, and how much thicker it gets each second, in metres.
const THICK: f32 = 0.35;
const THICKENS: f32 = 1.6;
/// How high above the ground the hit is, in metres.
const HIGH: f32 = 0.7;
/// Beyond this distance from the camera, nobody would see it, in metres.
const SEEN: f32 = 40.0;
/// The graphics chip gets the shader ready during the first seconds. Otherwise the first hit of the
/// game would have no wave.
const GETS_READY: f32 = 4.0;

/// Bends the picture for the waves of hard hits.
pub struct AirWavePlugin;

impl Plugin for AirWavePlugin {
    fn build(&self, app: &mut App) {
        // A test has nothing to draw with.
        if app.world().contains_resource::<AssetServer>() {
            embedded_asset!(app, "air_wave.wesl");
            app.add_plugins(FullscreenMaterialPlugin::<Bend>::default());
        }
        app.init_resource::<AirWave>()
            .add_systems(Update, start)
            // Once everything has moved the camera, or the wave would stay behind it.
            .add_systems(PostUpdate, bend.after(TransformSystems::Propagate));
    }
}

/// The newest wave.
#[derive(Resource, Debug, Clone, Copy, Default, PartialEq)]
struct AirWave {
    hit: Vec3,
    /// Height of the ground under it, in metres.
    ground: f32,
    /// From 0 to 1.
    strength: f32,
    /// Seconds so far, or nothing when no wave runs.
    age: Option<f32>,
}

/// How strong the wave of a hit is, from 0 to 1.
fn strength(lost: f32) -> f32 {
    ((lost - WEAKEST) / (STRONGEST - WEAKEST)).clamp(0.0, 1.0)
}

impl AirWave {
    fn step(&mut self, seconds: f32) {
        self.age = self.age.map(|age| age + seconds).filter(|age| *age < LIFE);
    }

    /// What a camera sees of it, or nothing when no wave runs close to it.
    fn seen_by(&self, camera: &Transform, lens: &PerspectiveProjection) -> Option<Bend> {
        let age = self.age?;
        let from_camera = self.hit - camera.translation;
        if from_camera.length() > SEEN {
            return None;
        }
        let bends = BENDS.0 + (BENDS.1 - BENDS.0) * self.strength;
        let left = 1.0 - age / LIFE;
        let radius = STARTS + RUNS * age;
        let grown = (radius / FULL_FROM).min(1.0).powi(2);
        Some(Bend {
            middle: from_camera.extend(radius),
            thick: THICK + THICKENS * age,
            bends: bends * grown * left,
            ground: self.ground - camera.translation.y,
            ..Bend::through(camera, lens)
        })
    }
}

/// How the picture bends, as the shader reads it. All places are seen from the camera, in metres.
#[derive(Component, ExtractComponent, ShaderType, Debug, Clone, Copy, Default, PartialEq)]
#[extract_app(RenderApp)]
struct Bend {
    /// Where the hit was, then how far the wave is from it.
    middle: Vec4,
    /// To the right edge and to the upper edge of the picture, one metre ahead.
    right: Vec4,
    up: Vec4,
    ahead: Vec4,
    thick: f32,
    /// How far the street behind it seems to move. At 0 the picture stays as it is.
    bends: f32,
    /// Height of the ground.
    ground: f32,
    _padding: f32,
}

impl Bend {
    /// The picture of a camera, as it is without a wave.
    fn through(camera: &Transform, lens: &PerspectiveProjection) -> Self {
        let high = (lens.fov / 2.0).tan();
        Self {
            right: (camera.right() * high * lens.aspect_ratio).extend(0.0),
            up: (camera.up() * high).extend(0.0),
            ahead: camera.forward().extend(0.0),
            thick: THICK,
            ..default()
        }
    }
}

impl FullscreenMaterial for Bend {
    fn fragment_shader() -> ShaderRef {
        embedded(embedded_path!("air_wave.wesl"))
    }
}

/// A hit that throws a bike over sends a wave from its front.
fn start(
    time: Res<Time>,
    shape: Res<Shape>,
    bikes: Query<(&Transform, &Knocked), Added<Knocked>>,
    mut wave: ResMut<AirWave>,
) {
    if wave.age.is_some() {
        wave.step(time.delta_secs());
    }
    for (bike, knocked) in &bikes {
        if !knocked.shock.falls() {
            continue;
        }
        let at = bike.translation - knocked.away * bike::WHEELBASE / 2.0;
        let ground = shape.0.height(at.x, at.z);
        let strength = strength(knocked.shock.lost());
        *wave = AirWave { hit: at.with_y(ground + HIGH), ground, strength, age: Some(0.0) };
    }
}

type Camera = (Entity, &'static GlobalTransform, &'static Projection, Has<Bend>);

/// Gives the camera the wave, and takes it away afterwards, so that it costs nothing.
fn bend(
    mut commands: Commands,
    time: Res<Time<Real>>,
    wave: Res<AirWave>,
    camera: Option<Single<Camera, Eye>>,
) {
    let Some(camera) = camera else { return };
    let (camera, place, Projection::Perspective(lens), bends) = *camera else { return };
    let place = &place.compute_transform();
    let gets_ready = || (time.elapsed_secs() < GETS_READY).then(|| Bend::through(place, lens));
    match wave.seen_by(place, lens).or_else(gets_ready) {
        Some(bend) => _ = commands.entity(camera).insert(bend),
        None if bends => _ = commands.entity(camera).remove::<Bend>(),
        None => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn seen(strength: f32, age: f32, from: Vec3) -> Option<Bend> {
        let wave = AirWave { strength, age: Some(age), ..default() };
        wave.seen_by(&Transform::from_translation(from), &PerspectiveProjection::default())
    }

    const BEHIND: Vec3 = Vec3::new(0.0, 2.0, 8.0);

    #[test]
    fn a_harder_hit_bends_the_picture_more() {
        assert!(strength(6.0) < strength(12.0) && strength(5.0) == 0.0 && strength(90.0) == 1.0);
        assert!(seen(0.0, 0.1, BEHIND).unwrap().bends < seen(1.0, 0.1, BEHIND).unwrap().bends);
    }

    #[test]
    fn it_runs_outwards_and_fades() {
        let (early, late) = (seen(1.0, 0.05, BEHIND).unwrap(), seen(1.0, 0.3, BEHIND).unwrap());
        assert!(early.middle.w < late.middle.w && early.bends > late.bends);
    }

    #[test]
    fn it_is_soon_over() {
        let mut wave = AirWave { age: Some(0.0), ..default() };
        wave.step(LIFE / 2.0);
        assert!(wave.age.is_some());
        wave.step(LIFE);
        assert_eq!(wave.age, None);
    }

    #[test]
    fn nobody_sees_it_from_far_away() {
        assert_eq!(seen(1.0, 0.1, Vec3::Z * (SEEN + 1.0)), None);
    }
}
