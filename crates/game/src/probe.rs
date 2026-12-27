//! Which parts of the picture a measurement leaves out: `BENSKIN_WITHOUT=folds,pebbles`.

/// Whether the measurement leaves this part out, or tries this change.
pub fn without(part: &str) -> bool {
    std::env::var("BENSKIN_WITHOUT").is_ok_and(|parts| parts.split(',').any(|it| it == part))
}

/// Adds up what each pass took in every frame, for all cameras, and logs the mean of the last seconds.
#[derive(bevy::prelude::Resource, Default)]
struct Sums {
    seen: Option<std::time::Instant>,
    frames: u32,
    since: Option<std::time::Instant>,
    sums: std::collections::BTreeMap<String, f64>,
}

use bevy::prelude::IntoScheduleConfigs as _;

/// Logs the passes.
pub struct PassesPlugin;

impl bevy::prelude::Plugin for PassesPlugin {
    fn build(&self, app: &mut bevy::prelude::App) {
        app.init_resource::<Sums>().add_systems(bevy::prelude::Last, add_up);
        if without("nothing_but_changes") {
            app.add_systems(
                bevy::prelude::Last,
                (
                    changed_meshes,
                    changed::<bevy::prelude::StandardMaterial>,
                    changed::<crate::finish::Finished>,
                    changed::<crate::mud_view::Muddy>,
                ),
            );
        }
        if let Some(app) = app.get_sub_app_mut(bevy::render::RenderApp) {
            app.add_systems(
                bevy::render::Render,
                count.in_set(bevy::render::RenderSystems::Render),
            );
        }
    }
}

fn add_up(
    store: bevy::prelude::Res<bevy::diagnostic::DiagnosticsStore>,
    mut sums: bevy::prelude::ResMut<Sums>,
) {
    let sums = &mut *sums;
    let now = std::time::Instant::now();
    let seen = sums.seen;
    let mut newest = seen;
    for diagnostic in store.iter().filter(|it| it.path().as_str().starts_with("render/")) {
        for it in diagnostic.measurements().filter(|it| seen.is_none_or(|seen| it.time > seen)) {
            newest = newest.max(Some(it.time));
            *sums.sums.entry(diagnostic.path().as_str().to_owned()).or_default() += it.value;
        }
    }
    sums.seen = newest;
    sums.frames += 1;
    let since = *sums.since.get_or_insert(now);
    if now.duration_since(since).as_secs_f32() >= 5.0 {
        for (path, sum) in std::mem::take(&mut sums.sums) {
            bevy::log::info!("PASS {path} {:.4}", sum / f64::from(sums.frames));
        }
        bevy::log::info!("PASS frames {}", sums.frames);
        (sums.frames, sums.since) = (0, Some(now));
    }
}

type Phases<P> = bevy::render::render_phase::ViewBinnedRenderPhases<P>;

/// Logs what splits the things to draw into batch sets.
fn count(
    opaque: Option<bevy::prelude::Res<Phases<bevy::core_pipeline::core_3d::Opaque3d>>>,
    masked: Option<bevy::prelude::Res<Phases<bevy::core_pipeline::core_3d::AlphaMask3d>>>,
    shadow: Option<bevy::prelude::Res<Phases<bevy::pbr::Shadow>>>,
    cache: bevy::prelude::Res<bevy::render::render_resource::PipelineCache>,
    mut frame: bevy::prelude::Local<u32>,
) {
    use std::collections::{BTreeMap, BTreeSet};
    *frame += 1;
    if *frame % 10 != 0 || !without("nothing_but_count") {
        return;
    }
    macro_rules! tell {
        ($name:literal, $phases:expr) => {
            if let Some(phases) = $phases {
                for (view, phase) in phases.iter() {
                    let mut id = BTreeMap::new();
                    let mut by_pipeline = BTreeMap::<usize, (usize, BTreeSet<_>, BTreeSet<_>, usize)>::new();
                    for key in phase.multidrawable_meshes.keys() {
                        id.insert(key.pipeline.id(), key.pipeline);
                        let it = by_pipeline.entry(key.pipeline.id()).or_default();
                        it.0 += 1;
                        it.1.insert(key.material_bind_group_index);
                        it.2.insert(format!("{:?}", key.slabs));
                    }
                    bevy::log::info!(
                        "SETS {} {:?} {} sets in {} pipelines, {} batchable, {} unbatchable",
                        $name, view.main_entity, phase.multidrawable_meshes.len(),
                        by_pipeline.len(), phase.batchable_meshes.len(), phase.unbatchable_meshes.len()
                    );
                    for (pipeline, (sets, materials, slabs, _)) in by_pipeline {
                        let label = cache.get_render_pipeline(id[&pipeline]).is_some();
                        bevy::log::info!(
                            "SETS   {sets} sets, {} materials, {} slabs, vertex layout {}: {label:?}",
                            materials.len(), slabs.len(), 0
                        );
                    }
                }
            }
        };
    }
    tell!("opaque", opaque);
    tell!("masked", masked);
    tell!("shadow", shadow);
}

fn changed_meshes(
    shown: bevy::prelude::Query<
        Option<&bevy::prelude::Name>,
        bevy::asset::prelude::AssetChanged<bevy::prelude::Mesh3d>,
    >,
) {
    let names: std::collections::BTreeSet<_> =
        shown.iter().map(|name| name.map_or("?".into(), ToString::to_string)).collect();
    if !names.is_empty() {
        bevy::log::info!("CHANGED mesh {} {names:?}", shown.iter().count());
    }
}

fn changed<M: bevy::prelude::Material>(
    shown: bevy::prelude::Query<
        Option<&bevy::prelude::Name>,
        bevy::asset::prelude::AssetChanged<bevy::prelude::MeshMaterial3d<M>>,
    >,
) {
    let names: std::collections::BTreeSet<_> =
        shown.iter().map(|name| name.map_or("?".into(), ToString::to_string)).collect();
    if !names.is_empty() {
        let kind = std::any::type_name::<M>();
        bevy::log::info!("CHANGED {} {} {names:?}", kind.chars().rev().take(30).collect::<String>().chars().rev().collect::<String>(), shown.iter().count());
    }
}

/// Lets a shader leave out a part of its work.
pub(crate) fn tell_the_shader(
    descriptor: &mut bevy::render::render_resource::RenderPipelineDescriptor,
) {
    let Some(fragment) = &mut descriptor.fragment else { return };
    for name in ["walls_flat", "walls_unpainted", "ground_flat", "ground_plain", "plants_flat"] {
        if without(name) {
            fragment.shader_defs.push(name.to_uppercase().into());
        }
    }
}
