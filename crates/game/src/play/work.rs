//! Long work that must not hold a frame back.

#[cfg(not(target_arch = "wasm32"))]
use std::sync::atomic::{AtomicUsize, Ordering};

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
use bevy::tasks::{AsyncComputeTaskPool, Task, block_on, futures::check_ready};

/// Phones get hot, and slow, when all their cores work. More threads than this do not help a computer.
#[cfg(not(target_arch = "wasm32"))]
const MOST_WORKERS: usize = if cfg!(target_os = "android") { 6 } else { 16 };

/// A value that takes some milliseconds to make. Another thread makes it, except in a browser,
/// which has only one: there, `finish` makes it.
pub(crate) struct Work<T> {
    #[cfg(not(target_arch = "wasm32"))]
    task: Task<T>,
    #[cfg(target_arch = "wasm32")]
    make: Box<dyn FnOnce() -> T + Send + Sync>,
}

impl<T: Send + 'static> Work<T> {
    pub(crate) fn start(make: impl FnOnce() -> T + Send + Sync + 'static) -> Self {
        #[cfg(not(target_arch = "wasm32"))]
        return Self { task: AsyncComputeTaskPool::get().spawn(async move { make() }) };
        #[cfg(target_arch = "wasm32")]
        return Self { make: Box::new(make) };
    }

    /// Whether `finish` returns without a wait. In a browser it never waits for another thread.
    pub(crate) fn is_ready(&self) -> bool {
        #[cfg(not(target_arch = "wasm32"))]
        return self.task.is_finished();
        #[cfg(target_arch = "wasm32")]
        return true;
    }

    /// The value. Waits for it when it is not ready.
    pub(crate) fn finish(self) -> T {
        #[cfg(not(target_arch = "wasm32"))]
        return block_on(self.task);
        #[cfg(target_arch = "wasm32")]
        return (self.make)();
    }
}

/// Work that takes longer than a frame. Another thread does it. A browser does a little in each
/// frame, up to the next [`pause`].
pub(crate) struct Steps<T> {
    #[cfg(not(target_arch = "wasm32"))]
    task: Task<T>,
    #[cfg(target_arch = "wasm32")]
    work: SyncCell<Pin<Box<dyn Future<Output = T> + Send>>>,
}

impl<T: Send + 'static> Steps<T> {
    pub(crate) fn start(work: impl Future<Output = T> + Send + 'static) -> Self {
        #[cfg(not(target_arch = "wasm32"))]
        return Self { task: AsyncComputeTaskPool::get().spawn(work) };
        #[cfg(target_arch = "wasm32")]
        return Self { work: SyncCell::new(Box::pin(work)) };
    }

    /// The value, once it is there. Ask once in each frame, and never again after the value came. A
    /// browser works on it for `slice` first: a frame has 16.7 ms for everything.
    pub(crate) fn go_on(&mut self, slice: Duration) -> Option<T> {
        #[cfg(not(target_arch = "wasm32"))]
        {
            let _ = slice;
            check_ready(&mut self.task)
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

#[cfg(test)]
impl<T: Send + 'static> Steps<T> {
    /// The value, however long it takes.
    pub(crate) async fn wait(self) -> T {
        self.task.await
    }
}

/// Makes one value of each item, on several cores, and keeps the order. In a browser, on its only
/// thread. It uses threads of its own: a pool of Bevy, asked from another one, can wait forever.
pub(crate) fn on_all_cores<I: Send + Sync, T: Send>(
    items: &[I],
    make: impl Fn(&I) -> T + Sync,
) -> Vec<T> {
    #[cfg(target_arch = "wasm32")]
    return items.iter().map(make).collect();
    #[cfg(not(target_arch = "wasm32"))]
    {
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
#[cfg(any(test, not(target_arch = "wasm32")))]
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
    use super::*;

    #[test]
    fn values_come_back_in_the_order_of_their_items() {
        let items: Vec<u32> = (0..100).collect();
        let twice: Vec<u32> = items.iter().map(|it| it * 2).collect();
        assert_eq!(on_all_cores(&items, |it| it * 2), twice);
    }
}
