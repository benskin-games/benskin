//! Two shortcuts in the shaders of the engine, for the light of the sun. The picture stays the same.
//!
//! The engine only has black shadows. So the game has two suns at the same place, and only one casts
//! shadows: [`Scattered`]. The graphics chip would work out the light of both for each pixel. Here, one
//! sun has the light of both, and its shadows take away only the share that the first one had.
//!
//! The engine also reads the shadows nine times for each pixel, to make their edges soft. Most pixels
//! are far from an edge: five readings that agree are enough there.
//!
//! The engine has no setting for this, so the game changes a few lines of its shaders at the start. When
//! an update of the engine changes one of these lines, a test fails.

use bevy::{
    pbr::{ExtractedDirectionalLight, prepare_lights},
    prelude::*,
    render::{
        Extract, ExtractSchedule, Render, RenderApp, RenderSystems, sync_world::MainEntity,
    },
    shader::{Shader, Source},
};

use crate::sky::Scattered;

const SHADOWS: &str = "embedded://bevy_pbr/render/shadows.wesl";
const SAMPLING: &str = "embedded://bevy_pbr/render/shadow_sampling.wesl";

/// The end of the function that finds the shadow of the sun.
const FOUND: &str = "            shadow = mix(shadow, next_shadow, (-view_z - next_near_bound) / (this_far_bound - next_near_bound));
        }
    }
    return shadow;
";
/// Without an atmosphere of the engine, nothing else reads the brightness of the disk of the sun.
const PALER: &str = "            shadow = mix(shadow, next_shadow, (-view_z - next_near_bound) / (this_far_bound - next_near_bound));
        }
    }
    return mix(1.0, shadow, (*light).sun_disk_intensity);
";

const NINE: &str = "    var sum = 0.0;

    sum += uw0 * vw0 * sample_shadow_map_hardware(base_uv + (vec2(u0, v0) * inv_shadow_map_size), depth, array_index);
    sum += uw1 * vw0 * sample_shadow_map_hardware(base_uv + (vec2(u1, v0) * inv_shadow_map_size), depth, array_index);
    sum += uw2 * vw0 * sample_shadow_map_hardware(base_uv + (vec2(u2, v0) * inv_shadow_map_size), depth, array_index);

    sum += uw0 * vw1 * sample_shadow_map_hardware(base_uv + (vec2(u0, v1) * inv_shadow_map_size), depth, array_index);
    sum += uw1 * vw1 * sample_shadow_map_hardware(base_uv + (vec2(u1, v1) * inv_shadow_map_size), depth, array_index);
    sum += uw2 * vw1 * sample_shadow_map_hardware(base_uv + (vec2(u2, v1) * inv_shadow_map_size), depth, array_index);

    sum += uw0 * vw2 * sample_shadow_map_hardware(base_uv + (vec2(u0, v2) * inv_shadow_map_size), depth, array_index);
    sum += uw1 * vw2 * sample_shadow_map_hardware(base_uv + (vec2(u1, v2) * inv_shadow_map_size), depth, array_index);
    sum += uw2 * vw2 * sample_shadow_map_hardware(base_uv + (vec2(u2, v2) * inv_shadow_map_size), depth, array_index);
";
/// The corners and the middle first.
const FIVE: &str = "    let a = sample_shadow_map_hardware(base_uv + (vec2(u0, v0) * inv_shadow_map_size), depth, array_index);
    let b = sample_shadow_map_hardware(base_uv + (vec2(u2, v0) * inv_shadow_map_size), depth, array_index);
    let c = sample_shadow_map_hardware(base_uv + (vec2(u1, v1) * inv_shadow_map_size), depth, array_index);
    let d = sample_shadow_map_hardware(base_uv + (vec2(u0, v2) * inv_shadow_map_size), depth, array_index);
    let e = sample_shadow_map_hardware(base_uv + (vec2(u2, v2) * inv_shadow_map_size), depth, array_index);
    let five = a + b + c + d + e;
    if (five <= 0.0 || five >= 5.0) {
        return five * 0.2;
    }
    var sum = uw0 * vw0 * a + uw2 * vw0 * b + uw1 * vw1 * c + uw0 * vw2 * d + uw2 * vw2 * e;
    sum += uw1 * vw0 * sample_shadow_map_hardware(base_uv + (vec2(u1, v0) * inv_shadow_map_size), depth, array_index);
    sum += uw0 * vw1 * sample_shadow_map_hardware(base_uv + (vec2(u0, v1) * inv_shadow_map_size), depth, array_index);
    sum += uw2 * vw1 * sample_shadow_map_hardware(base_uv + (vec2(u2, v1) * inv_shadow_map_size), depth, array_index);
    sum += uw1 * vw2 * sample_shadow_map_hardware(base_uv + (vec2(u1, v2) * inv_shadow_map_size), depth, array_index);
";

/// The shaders of the engine that still wait for their change: the file, the lines, and what comes in
/// their place.
#[derive(Resource)]
struct Waiting(Vec<(Handle<Shader>, &'static str, &'static str)>);

/// Whether the shadows of the sun take away only a share of its light.
#[derive(Resource, Debug, Clone, Copy, PartialEq, Eq, Default)]
struct PaleShadows(bool);

/// The second sun, as the renderer knows it.
#[derive(Resource, Default)]
struct Second(Option<MainEntity>);

/// Works out the light of the sun once for each pixel.
pub(crate) struct OneSunPlugin;

impl Plugin for OneSunPlugin {
    fn build(&self, app: &mut App) {
        // A test has nothing to draw with.
        let Some(assets) = app.world().get_resource::<AssetServer>() else { return };
        if !app.world().contains_resource::<Assets<Shader>>() {
            return;
        }
        let waiting = [(SHADOWS, FOUND, PALER), (SAMPLING, NINE, FIVE)]
            .into_iter()
            .filter(|it| !crate::probe::without(if it.0 == SHADOWS { "onesun" } else { "five" }))
            .map(|(file, lines, better)| (assets.load(file), lines, better));
        app.insert_resource(Waiting(waiting.collect()))
            .init_resource::<PaleShadows>()
            .add_systems(Update, change_the_engine.run_if(resource_exists::<Waiting>));
        let Some(render) = app.get_sub_app_mut(RenderApp) else { return };
        render.init_resource::<Second>().add_systems(ExtractSchedule, find_the_second).add_systems(
            Render,
            join.in_set(RenderSystems::CreateViews).before(prepare_lights),
        );
    }
}

/// This shader with other lines in the place of these, unless it has them not exactly once.
fn changed(shader: &Shader, lines: &str, better: &str) -> Option<Shader> {
    let Source::Wesl(text) = &shader.source else { return None };
    (text.matches(lines).count() == 1)
        .then(|| Shader::from_wesl(text.replace(lines, better), shader.path.clone()))
}

/// Changes each shader in the frame that brings it, before the renderer sees it.
fn change_the_engine(
    mut commands: Commands,
    mut waiting: ResMut<Waiting>,
    mut shaders: ResMut<Assets<Shader>>,
    mut pale: ResMut<PaleShadows>,
) {
    waiting.0.retain(|(file, lines, better)| {
        let Some(shader) = shaders.get(file) else { return true };
        let Some(shader) = changed(shader, lines, better) else {
            error!("the engine has another {:?}: the sun takes longer to draw", file.path());
            return false;
        };
        // The file is there, so this puts the new one in its place.
        if shaders.insert(file, shader).is_ok() && *better == PALER {
            pale.0 = true;
        }
        false
    });
    if waiting.0.is_empty() {
        commands.remove_resource::<Waiting>();
    }
}

fn find_the_second(
    pale: Extract<Res<PaleShadows>>,
    suns: Extract<Query<Entity, With<Scattered>>>,
    mut second: ResMut<Second>,
) {
    second.0 = suns.iter().next().filter(|_| pale.0).map(MainEntity::from);
}

/// Gives the light of the second sun to the first one.
fn join(
    mut commands: Commands,
    second: Res<Second>,
    mut suns: Query<(Entity, &MainEntity, &mut ExtractedDirectionalLight)>,
) {
    let Some(second) = second.0 else { return };
    let Some((entity, light)) =
        suns.iter().find(|it| *it.1 == second).map(|it| (it.0, it.2.illuminance))
    else {
        return;
    };
    let Some((.., mut sun)) = suns.iter_mut().find(|it| *it.1 != second) else { return };
    let both = sun.illuminance + light;
    sun.sun_disk_intensity = share(sun.illuminance, both);
    sun.illuminance = both;
    commands.entity(entity).remove::<ExtractedDirectionalLight>();
}

/// The share of the light of both suns that a shadow takes away.
fn share(casts: f32, both: f32) -> f32 {
    if both > 0.0 { casts / both } else { 1.0 }
}
