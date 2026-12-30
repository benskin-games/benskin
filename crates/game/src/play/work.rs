//! Long work that must not hold a frame back.

#[cfg(not(target_arch = "wasm32"))]
use std::{
    cell::Cell,
    sync::atomic::{AtomicUsize, Ordering},
    thread::JoinHandle,
};

#[cfg(target_arch = "wasm32")]
use std::pin::Pin;
#[cfg(any(test, not(target_arch = "wasm32")))]
use std::pin::pin;
use std::{
    task::{Context, Poll, Waker},
    time::Duration,
};

#[cfg(target_arch = "wasm32")]
use bevy::platform::{cell::SyncCell, time::Instant};
#[cfg(not(target_arch = "wasm32"))]
use bevy::tasks::{AsyncComputeTaskPool, Task, block_on};

/// Phones get hot, and slow, when all their cores work. More threads than this do not help a computer.
#[cfg(not(target_arch = "wasm32"))]
const MOST_WORKERS: usize = if cfg!(target_os = "android") { 6 } else { 16 };

/// A value that takes some milliseconds to make. Another thread makes it, except in a browser,
/// which has only one: there, `finish` makes it.
pub(crate) struct Work<T> {
    #[cfg(not(target_arch = "wasm32"))]
    worker: Worker<T>,
    #[cfg(target_arch = "wasm32")]
    make: Box<dyn FnOnce() -> T + Send + Sync>,
}

/// Who makes a value.
#[cfg(not(target_arch = "wasm32"))]
enum Worker<T> {
    /// The few threads that all short work shares.
    Shared(Task<T>),
    /// A thread of its own.
    Own(JoinHandle<T>),
    /// Nobody: it is there.
    Done(Box<T>),
}

#[cfg(not(target_arch = "wasm32"))]
thread_local! {
    /// Whether this thread works while the player rides, and must leave the other cores to the frames.
    static IS_ASIDE: Cell<bool> = const { Cell::new(false) };
}

impl<T: Send + 'static> Work<T> {
    pub(crate) fn start(make: impl FnOnce() -> T + Send + Sync + 'static) -> Self {
        #[cfg(not(target_arch = "wasm32"))]
        return Self {
            worker: Worker::Shared(AsyncComputeTaskPool::get().spawn(async move { make() })),
        };
        #[cfg(target_arch = "wasm32")]
        return Self { make: Box::new(make) };
    }

    /// The same for work of whole seconds. A thread of its own does it, on one core only: the shared
    /// threads are few, and the ground in front of the bike would wait behind it.
    pub(crate) fn aside(make: impl FnOnce() -> T + Send + Sync + 'static) -> Self {
        #[cfg(not(target_arch = "wasm32"))]
        return Self {
            worker: Worker::Own(std::thread::spawn(move || {
                IS_ASIDE.set(true);
                make()
            })),
        };
        #[cfg(target_arch = "wasm32")]
        return Self { make: Box::new(make) };
    }

    /// A value that is already there.
    pub(crate) fn done(value: T) -> Self
    where
        T: Sync,
    {
        #[cfg(not(target_arch = "wasm32"))]
        return Self { worker: Worker::Done(Box::new(value)) };
        #[cfg(target_arch = "wasm32")]
        return Self { make: Box::new(move || value) };
    }

    /// Whether `finish` returns without a wait. In a browser it never waits for another thread.
    pub(crate) fn is_ready(&self) -> bool {
        #[cfg(not(target_arch = "wasm32"))]
        return match &self.worker {
            Worker::Shared(task) => task.is_finished(),
            Worker::Own(thread) => thread.is_finished(),
            Worker::Done(_) => true,
        };
        #[cfg(target_arch = "wasm32")]
        return true;
    }

    /// The value. Waits for it when it is not ready.
    pub(crate) fn finish(self) -> T {
        #[cfg(not(target_arch = "wasm32"))]
        return match self.worker {
            Worker::Shared(task) => block_on(task),
            Worker::Own(thread) => {
                thread.join().unwrap_or_else(|panic| std::panic::resume_unwind(panic))
            }
            Worker::Done(value) => *value,
        };
        #[cfg(target_arch = "wasm32")]
        return (self.make)();
    }
}

/// Work that takes longer than a frame. Another thread does it. A browser does a little in each
/// frame, up to the next [`pause`].
pub(crate) struct Steps<T> {
    #[cfg(not(target_arch = "wasm32"))]
    work: Option<Work<T>>,
    #[cfg(target_arch = "wasm32")]
    work: SyncCell<Pin<Box<dyn Future<Output = T> + Send>>>,
}

impl<T: Send + 'static> Steps<T> {
    pub(crate) fn start(work: impl Future<Output = T> + Send + 'static) -> Self {
        #[cfg(not(target_arch = "wasm32"))]
        return Self {
            work: Some(Work { worker: Worker::Shared(AsyncComputeTaskPool::get().spawn(work)) }),
        };
        #[cfg(target_arch = "wasm32")]
        return Self { work: SyncCell::new(Box::pin(work)) };
    }

    /// The same for work of whole seconds that nobody waits for: see [`Work::aside`].
    pub(crate) fn aside(work: impl Future<Output = T> + Send + Sync + 'static) -> Self {
        #[cfg(not(target_arch = "wasm32"))]
        return Self { work: Some(Work::aside(move || now(work))) };
        #[cfg(target_arch = "wasm32")]
        return Self::start(work);
    }

    /// The value, once it is there. Ask once in each frame, and never again after the value came. A
    /// browser works on it for `slice` first: a frame has 16.7 ms for everything.
    pub(crate) fn go_on(&mut self, slice: Duration) -> Option<T> {
        #[cfg(not(target_arch = "wasm32"))]
        {
            let _ = slice;
            self.work.take_if(|work| work.is_ready()).map(Work::finish)
        }
        #[cfg(target_arch = "wasm32")]
        {
            let start = Instant::now();
            let mut context = Context::from_waker(Waker::noop());
            while start.elapsed() < slice {
                if let Poll::Ready(value) = self.work.get().as_mut().poll(&mut context) {
                    return Some(value);
                }
            }
            None
        }
    }
}

/// Makes one value of each item, on several cores, and keeps the order. In a browser, on its only
/// thread, and in [`Work::aside`] on the one that asks. It uses threads of its own: a pool of Bevy, asked from another one, can wait forever.
pub(crate) fn on_all_cores<I: Send + Sync, T: Send>(
    items: &[I],
    make: impl Fn(&I) -> T + Sync,
) -> Vec<T> {
    #[cfg(target_arch = "wasm32")]
    return items.iter().map(make).collect();
    #[cfg(not(target_arch = "wasm32"))]
    {
        if IS_ASIDE.get() {
            return items.iter().map(make).collect();
        }
        let next = AtomicUsize::new(0);
        let worker = || {
            let mut done = Vec::new();
            loop {
                let at = next.fetch_add(1, Ordering::Relaxed);
                let Some(item) = items.get(at) else { return done };
                done.push((at, make(item)));
            }
        };
        let cores = std::thread::available_parallelism().map_or(1, usize::from);
        // One core stays free for the frames.
        let workers = cores.saturating_sub(1).clamp(1, MOST_WORKERS);
        let mut made = std::thread::scope(|scope| {
            let others: Vec<_> = (0..workers).map(|_| scope.spawn(worker)).collect();
            let joined = others.into_iter().map(|it| it.join());
            let made = joined.map(|it| it.unwrap_or_else(|panic| std::panic::resume_unwind(panic)));
            made.flatten().collect::<Vec<_>>()
        });
        made.sort_by_key(|(at, _)| *at);
        made.into_iter().map(|(_, value)| value).collect()
    }
}

/// How many threads may do the same kind of long work [`Work::aside`] at the same time: a quarter of the
/// cores, as many as Bevy shares out for all other work.
pub(crate) fn spare_threads() -> usize {
    std::thread::available_parallelism().map_or(1, |cores| cores.get() / 4).clamp(1, 4)
}

/// A place where long work may stop until the next frame. Only a browser stops here: elsewhere,
/// another thread does the work.
pub(crate) async fn pause() {
    #[cfg(target_arch = "wasm32")]
    {
        let mut has_paused = false;
        std::future::poll_fn(|_| {
            if std::mem::replace(&mut has_paused, true) { Poll::Ready(()) } else { Poll::Pending }
        })
        .await;
    }
}

/// Does work that has pauses, without any.
pub(crate) fn now<T>(work: impl Future<Output = T>) -> T {
    let mut work = pin!(work);
    let mut context = Context::from_waker(Waker::noop());
    loop {
        if let Poll::Ready(value) = work.as_mut().poll(&mut context) {
            return value;
        }
    }
}

#[cfg(test)]
mod tests {
    use std::{
        sync::{Arc, Mutex},
        time::Instant,
    };

    use super::*;

    #[test]
    fn values_come_back_in_the_order_of_their_items() {
        let items: Vec<u32> = (0..100).collect();
        let twice: Vec<u32> = items.iter().map(|it| it * 2).collect();
        assert_eq!(on_all_cores(&items, |it| it * 2), twice);
    }

    #[test]
    fn work_aside_leaves_the_other_cores_to_the_frames() {
        let threads = Work::aside(|| {
            let items = [0; 64];
            let own = std::thread::current().id();
            on_all_cores(&items, |_| std::thread::current().id()).iter().all(|it| *it == own)
        });
        assert!(threads.finish());
    }

    #[test]
    fn steps_aside_go_on_while_the_shared_threads_are_busy() {
        let threads = AsyncComputeTaskPool::get_or_init(Default::default).thread_num();
        let busy = Arc::new(Mutex::new(()));
        let held = busy.lock().unwrap();
        for _ in 0..threads {
            let busy = busy.clone();
            AsyncComputeTaskPool::get().spawn(async move { drop(busy.lock()) }).detach();
        }
        let mut steps = Steps::aside(async { 7 });
        let start = Instant::now();
        let done = loop {
            let done = steps.go_on(Duration::ZERO);
            if done.is_some() || start.elapsed() > Duration::from_secs(20) {
                break done;
            }
            std::thread::yield_now();
        };
        drop(held);
        assert_eq!(done, Some(7));
    }
}
