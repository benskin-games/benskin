//! Time that does not depend on how fast or how busy the machine is. A test that rides while other
//! threads load must give them the same work on every machine, not the same seconds.

use std::{
    fmt,
    hint::black_box,
    sync::{
        Arc,
        atomic::{AtomicU32, Ordering},
    },
    thread,
    time::{Duration, Instant},
};

/// A piece of work, in rounds of [`work`]. It is longer than the time that a busy machine gives to one
/// thread before the next one has its turn.
const ROUNDS: u32 = if cfg!(debug_assertions) { 2_600_000 } else { 16_000_000 };
/// How long a free machine needs for it.
const WHEN_FREE: Duration = Duration::from_millis(20);
/// The thread rests so many times longer than it works, so that it takes little from the others.
const RESTS: u32 = 9;

/// How many times longer than a free machine this one needs for the same work.
pub(super) struct Pace(Arc<AtomicU32>);

impl Pace {
    /// Measures it again and again, on a thread of its own, until this value goes.
    pub(super) fn start() -> Self {
        let pace = Arc::new(AtomicU32::new(measure().1.to_bits()));
        let ours = Arc::downgrade(&pace);
        thread::spawn(move || {
            while ours.strong_count() > 0 {
                let (took, new) = measure();
                if let Some(pace) = ours.upgrade() {
                    pace.store(new.to_bits(), Ordering::Relaxed);
                }
                thread::sleep(took * RESTS);
            }
        });
        Self(pace)
    }

    /// Never less than 1: a fast machine rides no faster than a player does.
    fn now(&self) -> f32 {
        f32::from_bits(self.0.load(Ordering::Relaxed))
    }

    /// Does one frame, and waits until the other threads had the work of a free machine in `time`.
    pub(super) fn give<T>(&self, time: Duration, frame: impl FnOnce() -> T) -> T {
        let start = Instant::now();
        let done = frame();
        thread::sleep(time.mul_f32(self.now()).saturating_sub(start.elapsed()));
        done
    }
}

impl fmt::Debug for Pace {
    fn fmt(&self, to: &mut fmt::Formatter) -> fmt::Result {
        write!(to, "{:.1} times slower than a free machine", self.now())
    }
}

fn measure() -> (Duration, f32) {
    let start = Instant::now();
    work();
    let took = start.elapsed();
    (took, took.div_duration_f32(WHEN_FREE).max(1.0))
}

fn work() {
    let mut number = 1_u32;
    for _ in 0..black_box(ROUNDS) {
        number = black_box(number.wrapping_mul(1_664_525).wrapping_add(1_013_904_223));
    }
}
