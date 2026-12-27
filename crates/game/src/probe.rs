//! Not for main: what the shadows draw, by kind.
use std::collections::BTreeMap;

use bevy::{
    camera::visibility::CascadesVisibleEntities,
    prelude::*,
    render::{
        Extract, ExtractSchedule, RenderApp,
        mesh::{RenderMesh, RenderMeshBufferInfo},
        render_asset::RenderAssets,
    },
};

/// Whether the measurement leaves this part out, or tries this change.
pub fn without(part: &str) -> bool {
    std::env::var("BENSKIN_WITHOUT").is_ok_and(|parts| parts.split(',').any(|it| it == part))
}

/// Logs who casts.
pub struct CastersPlugin;

impl Plugin for CastersPlugin {
    fn build(&self, app: &mut App) {
        if let Some(render) = app.get_sub_app_mut(RenderApp) {
            render.add_systems(ExtractSchedule, census);
        }
    }
}

type Who<'a> =
    (Option<&'a Mesh3d>, Option<&'a Name>, Option<&'a crate::town_look::Look>, Option<&'a ChildOf>);

fn census(
    lights: Extract<Query<&CascadesVisibleEntities>>,
    who: Extract<Query<Who<'static>>>,
    meshes: Res<RenderAssets<RenderMesh>>,
    mut frame: Local<u32>,
) {
    *frame += 1;
    if *frame % 20 != 0 || !without("nothing_but_count") {
        return;
    }
    for light in &lights {
        for (view, steps) in &light.entities {
            for (step, seen) in steps.iter().enumerate() {
                let mut kinds: BTreeMap<String, (u32, u32)> = BTreeMap::new();
                let mut all = (0, 0);
                for &entity in &seen.entities {
                    let Ok((mesh, ..)) = who.get(entity) else { continue };
                    let count = mesh.and_then(|it| meshes.get(&it.0)).map_or(0, |mesh| {
                        match mesh.buffer_info {
                            RenderMeshBufferInfo::Indexed { count, .. } => count / 3,
                            RenderMeshBufferInfo::NonIndexed => mesh.vertex_count / 3,
                        }
                    });
                    let mut name = String::new();
                    let mut at = Some(entity);
                    while let Some(one) = at {
                        let Ok((_, named, look, parent)) = who.get(one) else { break };
                        if let Some(look) = look {
                            name = format!("{look:?}");
                            break;
                        }
                        if let Some(named) = named {
                            name = format!("{name}<{named}");
                        }
                        at = parent.map(ChildOf::parent);
                    }
                    let sum = kinds.entry(name).or_default();
                    *sum = (sum.0 + 1, sum.1 + count);
                    all = (all.0 + 1, all.1 + count);
                }
                info!("CAST frame {} {view} step {step}: {} things, {} triangles", *frame, all.0, all.1);
                let mut kinds: Vec<_> = kinds.into_iter().collect();
                kinds.sort_by_key(|it| std::cmp::Reverse(it.1.1));
                for (name, (things, count)) in kinds.into_iter().take(28) {
                    info!("CAST   {count:>8} {things:>5} {name}");
                }
            }
        }
    }
}

/// Adds up what each pass took in every frame, for all cameras, and logs the mean of the last seconds.
#[derive(bevy::prelude::Resource, Default)]
struct Sums {
    seen: Option<std::time::Instant>,
    frames: u32,
    since: Option<std::time::Instant>,
    sums: std::collections::BTreeMap<String, f64>,
}

/// Logs the passes.
pub struct PassesPlugin;

impl bevy::prelude::Plugin for PassesPlugin {
    fn build(&self, app: &mut bevy::prelude::App) {
        app.init_resource::<Sums>().add_systems(bevy::prelude::Last, add_up);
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
