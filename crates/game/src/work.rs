//! Long work that must not hold a frame back.

#[cfg(not(target_arch = "wasm32"))]
use bevy::tasks::{AsyncComputeTaskPool, Task, block_on};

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
