//! The most memory this program held.

use std::sync::{
    Arc,
    atomic::{AtomicU64, Ordering},
};

use bevy::prelude::*;

/// Follows the memory of this program for as long as it lives.
#[derive(Resource)]
pub(crate) struct MemoryWatch {
    /// The largest sample in bytes, on a system that does not keep the peak itself.
    largest: Arc<AtomicU64>,
}

impl MemoryWatch {
    /// Takes samples only where the system does not keep the peak.
    pub(crate) fn start() -> Self {
        let largest = Arc::new(AtomicU64::new(0));
        if high_water_mark_mb().is_none() {
            samples::start(&largest);
        }
        Self { largest }
    }

    /// The most memory so far, in megabytes. Nothing when the system does not say it.
    pub(crate) fn peak_mb(&self) -> Option<f64> {
        high_water_mark_mb().or_else(|| megabytes(self.largest.load(Ordering::Relaxed)))
    }
}

/// No program holds zero bytes: zero means that no sample worked.
fn megabytes(bytes: u64) -> Option<f64> {
    // Exact up to 9,000 terabytes.
    #[expect(clippy::cast_precision_loss, reason = "no program holds that much")]
    let bytes = bytes as f64;
    (bytes > 0.0).then_some(bytes / 1_000_000.0)
}

/// The peak that Linux and Android keep for each program.
fn high_water_mark_mb() -> Option<f64> {
    if !cfg!(any(target_os = "linux", target_os = "android")) {
        return None;
    }
    high_water_mark_in(&std::fs::read_to_string("/proc/self/status").ok()?)
}

fn high_water_mark_in(status: &str) -> Option<f64> {
    let line = status.lines().find_map(|line| line.strip_prefix("VmHWM:"))?;
    let kibibytes: f64 = line.trim().strip_suffix("kB")?.trim().parse().ok()?;
    Some(kibibytes * 1_024.0 / 1_000_000.0)
}

#[cfg(any(windows, target_os = "linux", target_os = "macos"))]
mod samples {
    use std::{
        sync::{
            Arc,
            atomic::{AtomicU64, Ordering},
        },
        thread,
        time::Duration,
    };

    use sysinfo::{Pid, ProcessRefreshKind, ProcessesToUpdate, System, get_current_pid};

    /// Often enough to see memory grow, and too seldom to slow the game down.
    const PAUSE: Duration = Duration::from_secs(1);

    /// Keeps the largest sample in `largest`, until nobody else holds it.
    ///
    /// It has its own thread, because Windows lists every program for each sample. In the game,
    /// that would make a frame longer.
    pub(super) fn start(largest: &Arc<AtomicU64>) {
        let largest = Arc::downgrade(largest);
        let sample = move || {
            let (Ok(mut system), Ok(this)) = (System::new(), get_current_pid()) else { return };
            while let Some(largest) = largest.upgrade() {
                largest.fetch_max(bytes_of(&mut system, this), Ordering::Relaxed);
                drop(largest);
                thread::sleep(PAUSE);
            }
        };
        if let Err(error) = thread::Builder::new().name("bench memory".into()).spawn(sample) {
            bevy::log::warn!("cannot measure the memory: {error}");
        }
    }

    fn bytes_of(system: &mut System, program: Pid) -> u64 {
        system.refresh_processes_specifics(
            ProcessesToUpdate::Some(&[program]),
            true,
            ProcessRefreshKind::nothing().with_memory().without_tasks(),
        );
        system.process(program).map_or(0, |program| program.memory())
    }
}

#[cfg(not(any(windows, target_os = "linux", target_os = "macos")))]
mod samples {
    use std::sync::{Arc, atomic::AtomicU64};

    /// Nothing says the memory here, such as in a browser.
    pub(super) fn start(_largest: &Arc<AtomicU64>) {}
}

#[cfg(test)]
mod tests {
    use std::time::{Duration, Instant};

    use super::*;

    #[test]
    fn the_high_water_mark_is_in_megabytes() {
        let status = "Name:\tbench\nVmPeak:\t 9000000 kB\nVmHWM:\t  250000 kB\nVmRSS:\t 100 kB\n";
        assert_eq!(high_water_mark_in(status), Some(256.0));
    }

    #[test]
    fn a_system_without_a_high_water_mark_says_nothing() {
        assert_eq!(high_water_mark_in("Name:\tbench\nVmRSS:\t 100 kB\n"), None);
    }

    #[test]
    fn no_sample_is_no_measurement() {
        assert_eq!(megabytes(0), None);
    }

    #[test]
    fn a_sample_is_in_megabytes() {
        assert_eq!(megabytes(256_000_000), Some(256.0));
    }

    /// The first value over `floor` that the samples reach.
    fn sampled_over(floor: u64, largest: &AtomicU64) -> Option<u64> {
        let start = Instant::now();
        while start.elapsed() < Duration::from_secs(10) {
            let bytes = largest.load(Ordering::Relaxed);
            if bytes > floor {
                return Some(bytes);
            }
            std::thread::sleep(Duration::from_millis(20));
        }
        None
    }

    /// Linux says the same thing in another way, so the two must agree.
    #[test]
    #[cfg(target_os = "linux")]
    fn a_sample_agrees_with_the_system() {
        let largest = Arc::new(AtomicU64::new(0));
        samples::start(&largest);
        let sampled = sampled_over(0, &largest).and_then(megabytes).unwrap();
        let peak = high_water_mark_mb().unwrap();
        // Other tests change the memory meanwhile. A wrong unit is still far outside.
        assert!((1.0..=peak).contains(&sampled), "{sampled} MB of at most {peak} MB");
    }

    #[test]
    #[cfg(any(windows, target_os = "linux", target_os = "macos"))]
    fn the_largest_sample_stays_after_the_memory_is_free() {
        const MORE: u64 = 200_000_000;
        let largest = Arc::new(AtomicU64::new(0));
        samples::start(&largest);
        let before = sampled_over(0, &largest).unwrap();

        // Written, not only reserved: the system counts pages that hold something.
        let held = vec![1_u8; 220_000_000];
        let with_it = sampled_over(before + MORE, &largest);
        drop(std::hint::black_box(held));
        std::thread::sleep(Duration::from_millis(1_500));
        assert!(with_it.is_some_and(|peak| largest.load(Ordering::Relaxed) >= peak), "{with_it:?}");
    }
}
