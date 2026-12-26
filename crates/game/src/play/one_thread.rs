//! The fixed step runs on one thread, and on a phone the work before each picture too. Both hold
//! hundreds of very small systems, and giving each of them to another core costs more than it saves:
//! on a Pixel 10, a frame took 43 ms that way and takes 23 ms with the fixed step on one thread.
//!
//! The physics already runs its own step like this. A query that asks for `par_iter` still uses every
//! core.

use bevy::{
    app::{FixedFirst, FixedLast, FixedPostUpdate, FixedPreUpdate, FixedUpdate},
    ecs::schedule::{ScheduleLabel, SingleThreadedExecutor},
    prelude::*,
};

/// Keeps the whole fixed step on the thread that starts it.
pub(crate) fn run_fixed_step_on_one_thread(app: &mut App) {
    keep_on_one_thread(app, FixedFirst);
    keep_on_one_thread(app, FixedPreUpdate);
    keep_on_one_thread(app, FixedUpdate);
    keep_on_one_thread(app, FixedPostUpdate);
    keep_on_one_thread(app, FixedLast);
}

/// Keeps the work before each picture on one thread too, on a phone.
///
/// On a Pixel 10, a frame on the low level took 60 ms with every core and takes 40 ms this way. A
/// computer has not been measured, so it keeps every core.
pub(crate) fn run_frames_on_one_thread_on_phones(app: &mut App) {
    if cfg!(any(target_os = "android", target_os = "ios")) {
        run_frames_on_one_thread(app);
    }
}

fn run_frames_on_one_thread(app: &mut App) {
    keep_on_one_thread(app, PreUpdate);
    keep_on_one_thread(app, Update);
    keep_on_one_thread(app, PostUpdate);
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
}
