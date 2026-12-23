//! How much each quality tier gives to textures. The streaming itself is in
//! `benskin-streaming`, which knows nothing about the game.

use benskin_streaming::{domain::streams::Settings, plugin::StreamingConfig};

/// Seconds ahead of the camera that count as already there. At 14 m/s, a size that the bike
/// reaches within a second is loaded before it is needed.
pub const LOOKAHEAD: f32 = 1.0;

const MB: usize = 1024 * 1024;
const KB: usize = 1024;

/// A quality tier, as far as textures go. Every value is proposed until a person approves
/// it, and until it is measured on the reference phone.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TextureTier {
    /// The lowest phone the game promises.
    Low,
    /// A phone or a computer with integrated graphics.
    Medium,
    /// A computer with a graphics card.
    High,
}

impl TextureTier {
    /// Every tier, from the lowest.
    pub const ALL: [Self; 3] = [Self::Low, Self::Medium, Self::High];

    /// The limits of this tier.
    #[must_use]
    pub fn config(self) -> StreamingConfig {
        let (memory_budget, upload_bytes_per_frame, texels_per_pixel, file_cache_bytes) = match self
        {
            Self::Low => (24 * MB, 128 * KB, 0.75, 4 * MB),
            Self::Medium => (64 * MB, 256 * KB, 1.0, 8 * MB),
            Self::High => (160 * MB, 512 * KB, 1.0, 16 * MB),
        };
        StreamingConfig {
            settings: Settings { memory_budget, texels_per_pixel, ..Settings::default() },
            upload_bytes_per_frame,
            file_cache_bytes,
            ..StreamingConfig::default()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The memory of the whole game, from `docs/reference/budgets.md`.
    const GAME_MEMORY: usize = 400 * MB;

    #[test]
    fn higher_tier_never_gets_less_memory() {
        let budgets = TextureTier::ALL.map(|tier| tier.config().settings.memory_budget);
        assert!(budgets.is_sorted(), "{budgets:?}");
    }

    #[test]
    fn textures_and_kept_files_take_at_most_half_the_memory_of_the_game() {
        for tier in TextureTier::ALL {
            let config = tier.config();
            let used = config.settings.memory_budget + config.file_cache_bytes;
            assert!(used <= GAME_MEMORY / 2, "{tier:?} takes {used} bytes");
        }
    }

    #[test]
    fn lowest_tier_sends_at_most_128_kb_in_a_frame() {
        assert_eq!(TextureTier::Low.config().upload_bytes_per_frame, 128 * KB);
    }

    #[test]
    fn every_tier_always_loads_64_px() {
        assert!(TextureTier::ALL.iter().all(|tier| tier.config().settings.smallest == 64));
    }
}
