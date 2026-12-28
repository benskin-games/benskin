//! Which parts of the picture a measurement leaves out: `BENSKIN_WITHOUT=folds,pebbles`.

mod marks;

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

/// Logs the passes.
pub struct PassesPlugin;

impl bevy::prelude::Plugin for PassesPlugin {
    fn build(&self, app: &mut bevy::prelude::App) {
        app.init_resource::<Sums>().add_systems(bevy::prelude::Last, add_up);
        // The processor sorts the lamps into the picture, as on a phone.
        if without("gpu-clusters") {
            app.add_systems(
                bevy::prelude::Startup,
                |mut settings: bevy::prelude::ResMut<bevy::light::cluster::GlobalClusterSettings>| {
                    settings.gpu_clustering = None;
                },
            );
        }
    }

    fn finish(&self, app: &mut bevy::prelude::App) {
        if let Some(render) = app.get_sub_app_mut(bevy::render::RenderApp) {
            render.init_resource::<marks::Marks>();
            marks::add(app);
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
