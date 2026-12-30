//! How long the drawing takes: on the processor, and on the graphics chip. With the time of the game,
//! these say which of the three keeps a computer from more frames.

use std::sync::{Arc, Mutex, PoisonError};

use bevy::{
    diagnostic::DiagnosticsStore,
    platform::time::Instant,
    prelude::*,
    render::{
        Render, RenderApp, RenderSystems, diagnostic::RenderDiagnosticsPlugin,
        view::window::prepare_windows,
    },
};

/// The drawing on the processor, in milliseconds, of the frames since the last reading.
#[derive(Resource, Clone, Default)]
pub(super) struct Drawn(Arc<Mutex<Vec<f32>>>);

impl Drawn {
    /// Takes the frames out.
    pub(super) fn take(&self) -> Vec<f32> {
        std::mem::take(&mut *self.0.lock().unwrap_or_else(PoisonError::into_inner))
    }
}

/// When the drawing of this frame began, and how long it has waited for the screen since then.
#[derive(Resource, Default)]
struct Clock {
    began: Option<Instant>,
    waits: Option<Instant>,
    waited: f32,
}

pub(super) struct DrawingTimesPlugin;

impl Plugin for DrawingTimesPlugin {
    fn build(&self, app: &mut App) {
        let drawn = Drawn::default();
        app.insert_resource(drawn.clone());
        // A test has nothing to draw with.
        if app.get_sub_app(RenderApp).is_none() {
            return;
        }
        app.add_plugins(RenderDiagnosticsPlugin);
        let Some(drawing) = app.get_sub_app_mut(RenderApp) else { return };
        drawing.insert_resource(drawn).init_resource::<Clock>().add_systems(
            Render,
            (
                begin.before(RenderSystems::ExtractCommands),
                // The engine waits there until the screen has room for one more picture.
                (wait.before(prepare_windows), go_on.after(prepare_windows))
                    .in_set(RenderSystems::PrepareViews),
                end.after(RenderSystems::PostCleanup),
            ),
        );
    }
}

fn since(moment: Option<Instant>) -> f32 {
    moment.map_or(0.0, |moment| moment.elapsed().as_secs_f32() * 1000.0)
}

fn begin(mut clock: ResMut<Clock>) {
    *clock = Clock { began: Some(Instant::now()), ..default() };
}

fn wait(mut clock: ResMut<Clock>) {
    clock.waits = Some(Instant::now());
}

fn go_on(mut clock: ResMut<Clock>) {
    clock.waited = since(clock.waits);
}

fn end(clock: Res<Clock>, drawn: Res<Drawn>) {
    let took = (since(clock.began) - clock.waited).max(0.0);
    drawn.0.lock().unwrap_or_else(PoisonError::into_inner).push(took);
}

/// The time of the graphics chip for one frame, in milliseconds: all steps of the drawing together.
/// `None` where the chip does not tell.
pub(super) fn chip_ms(times: &DiagnosticsStore) -> Option<f64> {
    let steps = times.iter().filter(|it| is_a_whole_step(it.path().as_str()));
    let steps = steps.filter(|it| it.is_enabled).filter_map(|it| it.smoothed());
    steps.reduce(|sum, step| sum + step)
}

/// A step inside another one would count twice.
fn is_a_whole_step(path: &str) -> bool {
    let mut parts = path.split('/');
    parts.next() == Some("render")
        && parts.next().is_some()
        && parts.next() == Some("elapsed_gpu")
        && parts.next().is_none()
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use bevy::diagnostic::{Diagnostic, DiagnosticMeasurement, DiagnosticPath};

    use super::*;

    #[test]
    fn the_chip_counts_each_step_once() {
        let mut times = DiagnosticsStore::default();
        assert_eq!(chip_ms(&times), None);
        for (path, value) in [
            ("render/shadows/elapsed_gpu", 4.0),
            ("render/opaque/elapsed_gpu", 20.0),
            ("render/opaque/plants/elapsed_gpu", 7.0),
            ("render/opaque/elapsed_cpu", 3.0),
        ] {
            let mut time = Diagnostic::new(DiagnosticPath::new(path));
            time.add_measurement(DiagnosticMeasurement { time: Instant::now(), value });
            times.add(time);
        }
        assert_eq!(chip_ms(&times), Some(24.0));
    }

    #[test]
    fn the_wait_for_the_screen_is_no_work() {
        let mut world = World::new();
        world.init_resource::<Drawn>();
        let began = Instant::now().checked_sub(Duration::from_millis(50));
        world.insert_resource(Clock { began, waits: None, waited: 40.0 });
        world.run_system_cached(end).unwrap();
        let took = world.resource::<Drawn>().take();
        assert!((10.0..40.0).contains(&took[0]), "{took:?}");
        assert!(world.resource::<Drawn>().take().is_empty());
    }
}
