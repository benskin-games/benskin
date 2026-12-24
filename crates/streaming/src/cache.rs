//! The facade of the [`Files`] port: a cache in front of the adapter that reads.
//!
//! A texture that shrinks and grows again asks for the same files twice. The cache keeps the
//! files that were dropped last, up to a number of bytes, so the second ask reads nothing.
//! The facade holds no rule: it looks in the cache, asks the adapter, and stores.

use std::collections::BTreeMap;

use crate::{
    domain::streams::TextureId,
    ports::{FileBytes, FileResult, Files},
};

type Key = (TextureId, u32);

/// Files that were dropped, kept for the next ask.
#[derive(Debug, Default)]
pub struct FileCache {
    capacity: usize,
    used: usize,
    /// Each kept file, with the count of drops when it was kept.
    kept: BTreeMap<Key, (FileBytes, u64)>,
    /// Files that an ask took back from the cache.
    served: BTreeMap<Key, FileBytes>,
    ended: Vec<FileResult>,
    drops: u64,
}

impl FileCache {
    /// A cache that keeps at most `capacity` bytes. With 0, it keeps nothing.
    #[must_use]
    pub fn new(capacity: usize) -> Self {
        Self { capacity, ..Self::default() }
    }

    /// Changes how many bytes the cache keeps. The files dropped first go until the rest fits.
    pub fn set_capacity(&mut self, capacity: usize) {
        self.capacity = capacity;
        self.shrink();
    }

    /// The bytes the cache keeps now.
    #[must_use]
    pub fn used(&self) -> usize {
        self.used
    }

    fn keep(&mut self, key: Key, bytes: FileBytes) {
        if bytes.len() > self.capacity {
            return;
        }
        self.drops += 1;
        self.used += bytes.len();
        if let Some((replaced, _)) = self.kept.insert(key, (bytes, self.drops)) {
            self.used -= replaced.len();
        }
        self.shrink();
    }

    fn shrink(&mut self) {
        while self.used > self.capacity {
            let oldest = self.kept.iter().min_by_key(|(_, (_, drop))| *drop).map(|(key, _)| *key);
            let Some((removed, _)) = oldest.and_then(|key| self.kept.remove(&key)) else {
                break;
            };
            self.used -= removed.len();
        }
    }

    fn take(&mut self, key: Key) -> Option<FileBytes> {
        let (bytes, _) = self.kept.remove(&key)?;
        self.used -= bytes.len();
        Some(bytes)
    }
}

/// [`Files`] with a cache in front of another adapter.
pub struct CachedFiles<'cache, F> {
    /// The files that were dropped.
    pub cache: &'cache mut FileCache,
    /// The adapter that reads.
    pub inner: F,
}

impl<F: Files> Files for CachedFiles<'_, F> {
    #[tracing::instrument(name = "files.request", skip_all)]
    fn request(&mut self, texture: TextureId, size: u32) {
        let key = (texture, size);
        if self.cache.served.contains_key(&key) {
            return;
        }
        match self.cache.take(key) {
            Some(bytes) => {
                self.cache.served.insert(key, bytes);
                self.cache.ended.push(FileResult { texture, size, result: Ok(()) });
            }
            None => self.inner.request(texture, size),
        }
    }

    #[tracing::instrument(name = "files.forget", skip_all)]
    fn forget(&mut self, texture: TextureId, size: u32) {
        let key = (texture, size);
        self.cache.ended.retain(|ended| (ended.texture, ended.size) != key);
        let bytes = self.cache.served.remove(&key).or_else(|| self.inner.bytes(texture, size));
        if let Some(bytes) = bytes {
            self.cache.keep(key, bytes);
        }
        self.inner.forget(texture, size);
    }

    #[tracing::instrument(name = "files.poll", skip_all)]
    fn poll(&mut self) -> Vec<FileResult> {
        let mut ended = core::mem::take(&mut self.cache.ended);
        ended.extend(self.inner.poll());
        ended
    }

    #[tracing::instrument(name = "files.bytes", skip_all)]
    fn bytes(&self, texture: TextureId, size: u32) -> Option<FileBytes> {
        let served = self.cache.served.get(&(texture, size)).cloned();
        served.or_else(|| self.inner.bytes(texture, size))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        memory::MemoryFiles,
        ports::testkit::{self, FilesCase},
    };

    const A: TextureId = TextureId(1);

    /// Files in memory that count how often each one is read.
    #[derive(Default)]
    struct Counting {
        files: MemoryFiles,
        reads: usize,
    }

    impl Files for Counting {
        fn request(&mut self, texture: TextureId, size: u32) {
            self.reads += 1;
            self.files.request(texture, size);
        }
        fn forget(&mut self, texture: TextureId, size: u32) {
            self.files.forget(texture, size);
        }
        fn poll(&mut self) -> Vec<FileResult> {
            self.files.poll()
        }
        fn bytes(&self, texture: TextureId, size: u32) -> Option<FileBytes> {
            self.files.bytes(texture, size)
        }
    }

    fn stored() -> Counting {
        let mut counting = Counting::default();
        counting.files.stored.insert((A, 128), vec![1; 100]);
        counting.files.stored.insert((A, 256), vec![2; 400]);
        counting
    }

    fn load(files: &mut impl Files, size: u32) {
        files.request(A, size);
        files.poll();
    }

    #[test]
    fn cached_files_follow_the_port() {
        let mut cache = FileCache::new(1000);
        let mut files = CachedFiles { cache: &mut cache, inner: stored().files };
        testkit::files(
            &mut files,
            FilesCase { pump: &mut |_| {}, present: (A, 128, vec![1; 100]), absent: (A, 512) },
        );
    }

    #[test]
    fn cache_that_keeps_less_lets_the_file_dropped_first_go() {
        let mut cache = FileCache::new(1000);
        let mut files = CachedFiles { cache: &mut cache, inner: stored() };
        for size in [128, 256] {
            load(&mut files, size);
            files.forget(A, size);
        }
        cache.set_capacity(450);
        assert_eq!(cache.used(), 400);
    }

    #[test]
    fn files_without_a_cache_follow_the_port() {
        let mut cache = FileCache::new(0);
        let mut files = CachedFiles { cache: &mut cache, inner: stored().files };
        testkit::files(
            &mut files,
            FilesCase { pump: &mut |_| {}, present: (A, 128, vec![1; 100]), absent: (A, 512) },
        );
    }

    #[test]
    fn dropped_file_is_not_read_again() {
        let mut cache = FileCache::new(1000);
        let mut files = CachedFiles { cache: &mut cache, inner: stored() };
        load(&mut files, 128);
        files.forget(A, 128);
        load(&mut files, 128);
        assert_eq!(
            (files.inner.reads, files.bytes(A, 128).map(|bytes| bytes.len())),
            (1, Some(100))
        );
    }

    #[test]
    fn file_from_the_cache_ends_its_load_once() {
        let mut cache = FileCache::new(1000);
        let mut files = CachedFiles { cache: &mut cache, inner: stored() };
        load(&mut files, 128);
        files.forget(A, 128);
        files.request(A, 128);
        assert_eq!((files.poll().len(), files.poll().len()), (1, 0));
    }

    #[test]
    fn cache_without_room_reads_again() {
        let mut cache = FileCache::new(0);
        let mut files = CachedFiles { cache: &mut cache, inner: stored() };
        load(&mut files, 128);
        files.forget(A, 128);
        load(&mut files, 128);
        assert_eq!(files.inner.reads, 2);
    }

    #[test]
    fn oldest_file_leaves_a_full_cache_first() {
        let mut cache = FileCache::new(450);
        let mut files = CachedFiles { cache: &mut cache, inner: stored() };
        load(&mut files, 128);
        load(&mut files, 256);
        files.forget(A, 128);
        files.forget(A, 256);
        load(&mut files, 256);
        load(&mut files, 128);
        assert_eq!(files.inner.reads, 3);
    }

    #[test]
    fn cache_never_keeps_more_than_its_room() {
        let mut cache = FileCache::new(450);
        let mut files = CachedFiles { cache: &mut cache, inner: stored() };
        load(&mut files, 128);
        load(&mut files, 256);
        files.forget(A, 128);
        files.forget(A, 256);
        assert_eq!(cache.used(), 400);
    }

    #[test]
    fn file_larger_than_the_cache_is_not_kept() {
        let mut cache = FileCache::new(50);
        let mut files = CachedFiles { cache: &mut cache, inner: stored() };
        load(&mut files, 128);
        files.forget(A, 128);
        assert_eq!(cache.used(), 0);
    }
}
