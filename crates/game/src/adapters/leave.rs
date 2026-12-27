//! The end of the program, once the game itself is gone.
//!
//! The threads that make pipelines and models in the background outlive the game. When the program ends,
//! the driver of the graphics chip takes itself apart, and a thread that still gives a pipeline back to it
//! at that moment crashes the program.

use std::{
    iter,
    sync::mpsc::{Receiver, RecvTimeoutError, Sender, channel},
    time::{Duration, Instant},
};

use bevy::{
    prelude::*,
    tasks::{AsyncComputeTaskPool, TaskPool},
};

/// Nobody waits longer than this for a window that is already closed.
const LONGEST: Duration = Duration::from_secs(3);

/// Plays the game to its end, then lets the background finish what it has begun. A phone and a browser keep
/// the program, and its threads, after that.
pub fn run(app: &mut App) -> AppExit {
    let exit = app.run();
    if cfg!(any(windows, target_os = "linux", target_os = "macos"))
        && let Some(pool) = AsyncComputeTaskPool::try_get()
        && !stop(pool, LONGEST)
    {
        warn!("the background still worked when the game closed");
    }
    exit
}

/// Gives each thread of the pool one last task, which never ends. A thread that has begun it has nothing
/// else to do. Returns whether all of them got there in time.
fn stop(pool: &TaskPool, longest: Duration) -> bool {
    let (tell, told) = channel();
    for tell in iter::repeat_n(tell, pool.thread_num()) {
        pool.spawn(async move { rest(&tell) }).detach();
    }
    let until = Instant::now() + longest;
    (0..pool.thread_num()).all(|_| hears(&told, until))
}

fn hears(told: &Receiver<()>, until: Instant) -> bool {
    let left = until.saturating_duration_since(Instant::now());
    !matches!(told.recv_timeout(left), Err(RecvTimeoutError::Timeout))
}

fn rest(tell: &Sender<()>) {
    // Nobody listens any more when the time was up.
    let _ = tell.send(());
    loop {
        std::thread::park();
    }
}

#[cfg(test)]
mod tests {
    use std::{
        sync::{
            Arc,
            atomic::{AtomicUsize, Ordering},
        },
        thread::sleep,
    };

    use bevy::tasks::TaskPoolBuilder;

    use super::*;

    /// A pool that a test may stop. Its threads never end, so it is never dropped.
    fn pool() -> &'static TaskPool {
        Box::leak(Box::new(TaskPoolBuilder::new().num_threads(2).build()))
    }

    #[test]
    fn what_has_begun_comes_to_its_end() {
        let pool = pool();
        let done = Arc::new(AtomicUsize::new(0));
        for _ in 0..5 {
            let done = done.clone();
            let work = async move {
                sleep(Duration::from_millis(20));
                done.fetch_add(1, Ordering::SeqCst);
            };
            pool.spawn(work).detach();
        }
        assert!(stop(pool, Duration::from_secs(20)));
        assert_eq!(done.load(Ordering::SeqCst), 5);
    }

    #[test]
    fn a_work_without_end_holds_nobody_up() {
        let pool = pool();
        pool.spawn(async { rest(&channel().0) }).detach();
        assert!(!stop(pool, Duration::from_millis(50)));
    }
}
