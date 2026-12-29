//! Which parts of the picture a measurement leaves out: `BENSKIN_WITHOUT=folds,pebbles`.

mod marks;

/// Whether the measurement leaves this part out, or tries this change.
pub fn without(part: &str) -> bool {
    std::env::var("BENSKIN_WITHOUT").is_ok_and(|parts| parts.split(',').any(|it| it == part))
}

/// How many steps through the clouds: `BENSKIN_STEPS=1`.
pub fn steps() -> Option<u8> {
    static STEPS: std::sync::OnceLock<Option<u8>> = std::sync::OnceLock::new();
    *STEPS.get_or_init(|| std::env::var("BENSKIN_STEPS").ok()?.parse().ok())
}

/// Whether the solid things are drawn the other way around: `BENSKIN_ORDER=reverse`.
pub fn reversed() -> bool {
    static IT: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *IT.get_or_init(|| std::env::var("BENSKIN_ORDER").is_ok_and(|it| it == "reverse"))
}

/// Adds up what each pass took in every frame, for all cameras, and logs the mean of the last seconds.
#[derive(bevy::prelude::Resource, Default)]
struct Sums {
    seen: Option<std::time::Instant>,
    frames: u32,
    /// Frames whose times arrived: the engine loses some.
    counted: u32,
    since: Option<std::time::Instant>,
    sums: std::collections::BTreeMap<String, f64>,
}

/// Logs the passes.
pub struct PassesPlugin;

impl bevy::prelude::Plugin for PassesPlugin {
    fn build(&self, app: &mut bevy::prelude::App) {
        app.init_resource::<Sums>().add_systems(bevy::prelude::Last, add_up);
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
            if diagnostic.path().as_str().ends_with("folds: measure/elapsed_gpu") {
                sums.counted += 1;
            }
            *sums.sums.entry(diagnostic.path().as_str().to_owned()).or_default() += it.value;
        }
    }
    sums.seen = newest;
    sums.frames += 1;
    let since = *sums.since.get_or_insert(now);
    if now.duration_since(since).as_secs_f32() >= 5.0 {
        for (path, sum) in std::mem::take(&mut sums.sums) {
            bevy::log::info!("PASS {path} {:.4}", sum / f64::from(sums.counted.max(1)));
        }
        bevy::log::info!("PASS frames {} of {}", sums.counted, sums.frames);
        (sums.frames, sums.counted, sums.since) = (0, 0, Some(now));
    }
}
