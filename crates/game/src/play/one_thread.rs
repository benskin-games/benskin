//! The fixed step runs on one thread, and the work before each picture too. Both hold
//! hundreds of very small systems, and giving each of them to another core costs more than it saves:
//! on a Pixel 10, a frame took 43 ms that way and takes 23 ms with the fixed step on one thread.
//!
//! On Android, the preparation of the drawing stays on its own thread too, beside the one of the game.
//!
//! The physics already runs its own step like this. A query that asks for `par_iter` still uses every
//! core.

use bevy::{
    app::{FixedFirst, FixedLast, FixedPostUpdate, FixedPreUpdate, FixedUpdate},
    ecs::schedule::{ScheduleLabel, SingleThreadedExecutor},
    prelude::*,
    render::{ExtractSchedule, RenderApp},
};

/// Keeps the whole fixed step on the thread that starts it.
pub(crate) fn run_fixed_step_on_one_thread(app: &mut App) {
    keep_on_one_thread(app, FixedFirst);
    keep_on_one_thread(app, FixedPreUpdate);
    keep_on_one_thread(app, FixedUpdate);
    keep_on_one_thread(app, FixedPostUpdate);
    keep_on_one_thread(app, FixedLast);
}

/// Keeps the work before each picture on one thread too.
///
/// On a Pixel 10, a frame on the low level took 60 ms with every core and takes 40 ms this way. On a
/// computer with an i7-13700KF, a frame in a full market took 8.4 ms and takes 6.9 ms this way.
pub fn run_frames_on_one_thread(app: &mut App) {
    if std::env::var("BENSKIN_ROWS").is_ok() {
        return;
    }
    keep_on_one_thread(app, PreUpdate);
    keep_on_one_thread(app, Update);
    keep_on_one_thread(app, PostUpdate);
}

/// Keeps the preparation of the drawing on the thread that Bevy gives it, on Android.
///
/// On a Pixel 10, its small systems took the cores that the game needs. A frame of the game on the low
/// level took 30 ms beside them and takes 21 ms this way. The drawing itself takes as long as before.
/// Not on iOS, where Bevy makes the window for the drawing on another thread.
pub(crate) fn prepare_drawing_on_one_thread_on_android(app: &mut App) {
    if cfg!(target_os = "android") {
        prepare_drawing_on_one_thread(app);
    }
}

/// Whether someone who measures a computer asked for few threads, as in `BENSKIN_THREADS=few`. On a
/// cloud computer with 4 cores, the game's own work took about a sixth less that way. Nobody knows yet whether a real
/// computer gains too.
pub(crate) fn wants_few_threads() -> bool {
    std::env::var("BENSKIN_THREADS").is_ok_and(|asked| asked == "few")
}

/// The threads of the engine: with few of them, it splits no work of a frame between cores.
#[cfg(feature = "demo")]
pub(crate) fn asked_threads() -> TaskPoolPlugin {
    let mut threads = TaskPoolPlugin::default();
    if wants_few_threads() {
        threads.task_pool_options.compute.min_threads = 1;
        threads.task_pool_options.compute.max_threads = 1;
    }
    threads
}

/// Keeps the preparation of the drawing on one thread, for whoever asked for few of them.
#[cfg(feature = "demo")]
pub(crate) fn prepare_drawing_on_few_threads(app: &mut App) {
    if wants_few_threads() {
        prepare_drawing_on_one_thread(app);
    }
}

fn prepare_drawing_on_one_thread(app: &mut App) {
    let Some(drawing) = app.get_sub_app_mut(RenderApp) else { return };
    for (_, schedule) in drawing.world_mut().resource_mut::<Schedules>().iter_mut() {
        schedule.set_executor(SingleThreadedExecutor::new());
    }
    // A new executor forgets this: Bevy applies these commands later, while the game goes on.
    drawing.edit_schedule(ExtractSchedule, |schedule| {
        schedule.set_apply_final_deferred(false);
    });
}

fn keep_on_one_thread(app: &mut App, step: impl ScheduleLabel) {
    app.edit_schedule(step, |schedule| {
        schedule.set_executor(SingleThreadedExecutor::new());
    });
}

#[cfg(test)]
mod tests {
    use std::{
        thread::{self, ThreadId},
        time::Duration,
    };

    use bevy::render::Render;

    use super::*;

    /// The threads that ran the systems of a step, one entry for each run.
    #[derive(Resource, Default)]
    struct Ran(Vec<ThreadId>);

    /// Each `N` is another system, long enough that a free thread would take it.
    fn small<const N: usize>(mut commands: Commands) {
        let here = thread::current().id();
        thread::sleep(Duration::from_millis(2));
        commands.queue(move |world: &mut World| world.resource_mut::<Ran>().0.push(here));
    }

    fn threads_of(step: impl ScheduleLabel + Clone) -> Vec<ThreadId> {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins).init_resource::<Ran>();
        run_fixed_step_on_one_thread(&mut app);
        app.add_systems(step.clone(), (small::<0>, small::<1>, small::<2>, small::<3>));
        app.world_mut().run_schedule(step);
        app.world_mut().remove_resource::<Ran>().unwrap_or_default().0
    }

    #[test]
    fn every_part_of_the_fixed_step_stays_on_the_thread_that_starts_it() {
        let here = vec![thread::current().id(); 4];
        assert_eq!(threads_of(FixedFirst), here, "FixedFirst");
        assert_eq!(threads_of(FixedPreUpdate), here, "FixedPreUpdate");
        assert_eq!(threads_of(FixedUpdate), here, "FixedUpdate");
        assert_eq!(threads_of(FixedPostUpdate), here, "FixedPostUpdate");
        assert_eq!(threads_of(FixedLast), here, "FixedLast");
    }

    #[test]
    fn the_work_before_a_picture_can_stay_on_one_thread() {
        let four = || (small::<0>, small::<1>, small::<2>, small::<3>);
        let mut app = App::new();
        app.init_resource::<Ran>();
        run_frames_on_one_thread(&mut app);
        app.add_systems(PreUpdate, four())
            .add_systems(Update, four())
            .add_systems(PostUpdate, four());
        app.update();
        assert_eq!(app.world().resource::<Ran>().0, vec![thread::current().id(); 12]);
    }

    /// An app with a drawing that notes its threads, and then what ran on one step of it.
    fn drawing_after(step: impl ScheduleLabel + Clone) -> Vec<ThreadId> {
        let mut drawing = SubApp::new();
        drawing
            .init_resource::<Ran>()
            .init_schedule(Render)
            .add_schedule(Schedule::new(ExtractSchedule))
            .add_systems(step.clone(), (small::<0>, small::<1>, small::<2>, small::<3>));
        let mut app = App::new();
        app.add_plugins(MinimalPlugins).insert_sub_app(RenderApp, drawing);
        prepare_drawing_on_one_thread(&mut app);
        let world = app.sub_app_mut(RenderApp).world_mut();
        world.run_schedule(step);
        world.remove_resource::<Ran>().unwrap_or_default().0
    }

    #[test]
    fn the_preparation_of_the_drawing_can_stay_on_one_thread() {
        assert_eq!(drawing_after(Render), vec![thread::current().id(); 4]);
    }

    #[test]
    fn what_the_drawing_takes_over_is_still_applied_later() {
        assert_eq!(drawing_after(ExtractSchedule), vec![]);
    }

    #[test]
    fn without_a_drawing_nothing_happens() {
        let mut app = App::new();
        prepare_drawing_on_one_thread(&mut app);
        assert!(app.get_sub_app(RenderApp).is_none());
    }
}
