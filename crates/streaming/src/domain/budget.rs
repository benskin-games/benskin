//! Which textures get the size they want when memory is short.

use crate::domain::levels::sizes;

/// What one texture asks for.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Want {
    /// The size it has now, in pixels.
    pub current: u32,
    /// The size it wants, in pixels, from [`choose_size`](crate::domain::choose::choose_size).
    pub wanted: u32,
    /// The pixels it covers on screen. A texture that covers more pixels is more useful.
    pub pixels: f32,
}

/// How much a size that is already loaded counts for more than one that is not. It stops two
/// textures of nearly equal use from taking the same memory in turn.
pub const LOADED_BONUS: f32 = 1.5;

/// Returns the size granted to each texture, in the order of `wants`.
///
/// Every texture keeps `smallest`, even when the budget is too small for that. Above it, the
/// most useful sizes are granted first, until `budget` bytes are used. `bytes` gives the memory
/// of one texture, by its place in `wants`, at a given size with all its levels.
#[must_use]
pub fn plan(
    wants: &[Want],
    smallest: u32,
    budget: usize,
    bytes: impl Fn(usize, u32) -> usize,
) -> Vec<u32> {
    let mut steps: Vec<Step> = wants
        .iter()
        .enumerate()
        .flat_map(|(index, want)| {
            sizes(smallest.saturating_mul(2), want.wanted).map(move |size| Step {
                index,
                size,
                usefulness: want.usefulness(size),
            })
        })
        .collect();
    steps.sort_by(|left, right| {
        right
            .usefulness
            .total_cmp(&left.usefulness)
            .then(left.size.cmp(&right.size))
            .then(left.index.cmp(&right.index))
    });

    let mut granted = vec![smallest; wants.len()];
    let mut stopped = vec![false; wants.len()];
    let mut used =
        (0..wants.len()).fold(0_usize, |used, index| used.saturating_add(bytes(index, smallest)));
    for step in steps {
        let below = step.size / 2;
        if stopped[step.index] || granted[step.index] != below {
            stopped[step.index] = true;
            continue;
        }
        let total = used
            .saturating_add(bytes(step.index, step.size).saturating_sub(bytes(step.index, below)));
        if total > budget {
            stopped[step.index] = true;
            continue;
        }
        granted[step.index] = step.size;
        used = total;
    }
    granted
}

/// One size of one texture, above the size under it.
struct Step {
    index: usize,
    size: u32,
    usefulness: f32,
}

impl Want {
    /// How many pixels on screen each texel of the size under `size` has to cover. Over 1.0, the
    /// size under it looks blurred, so `size` is useful.
    fn usefulness(&self, size: u32) -> f32 {
        let pixels = if self.pixels.is_nan() { 0.0 } else { self.pixels.max(0.0) };
        let bonus = if size <= self.current { LOADED_BONUS } else { 1.0 };
        pixels / (size / 2).max(1) as f32 * bonus
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::levels::Blocks;

    fn bytes(size: u32) -> usize {
        Blocks::BC7.chain_bytes(size)
    }

    /// Every texture packs its texels in the same way, except where a test says otherwise.
    fn plan(
        wants: &[Want],
        smallest: u32,
        budget: usize,
        bytes: impl Fn(u32) -> usize,
    ) -> Vec<u32> {
        super::plan(wants, smallest, budget, |_, size| bytes(size))
    }

    fn want(current: u32, wanted: u32, pixels: f32) -> Want {
        Want { current, wanted, pixels }
    }

    fn used(sizes: &[u32]) -> usize {
        sizes.iter().map(|&size| bytes(size)).sum()
    }

    #[test]
    fn everything_is_granted_when_the_budget_is_large() {
        let wants = [want(64, 512, 400.0), want(64, 2048, 1500.0), want(64, 64, 20.0)];
        assert_eq!(plan(&wants, 64, usize::MAX, bytes), [512, 2048, 64]);
    }

    #[test]
    fn smallest_size_is_kept_when_the_budget_is_zero() {
        let wants = [want(64, 512, 400.0), want(64, 64, 20.0)];
        assert_eq!(plan(&wants, 64, 0, bytes), [64, 64]);
    }

    #[test]
    fn plan_stays_within_the_budget() {
        let wants: Vec<Want> =
            (0..67).map(|index| want(64, 2048, 100.0 + index as f32 * 30.0)).collect();
        let budget = 32 * 1024 * 1024;
        let granted = plan(&wants, 64, budget, bytes);
        assert!(used(&granted) <= budget, "{} bytes over {budget}", used(&granted));
    }

    #[test]
    fn plan_uses_the_budget_it_has() {
        let wants: Vec<Want> =
            (0..67).map(|index| want(64, 2048, 100.0 + index as f32 * 30.0)).collect();
        let budget = 32 * 1024 * 1024;
        let granted = plan(&wants, 64, budget, bytes);
        assert!(used(&granted) > budget / 2, "only {} bytes of {budget}", used(&granted));
    }

    #[test]
    fn texture_with_more_pixels_wins_the_last_bytes() {
        let wants = [want(64, 512, 300.0), want(64, 512, 500.0)];
        let budget = bytes(512) + bytes(256);
        assert_eq!(plan(&wants, 64, budget, bytes), [256, 512]);
    }

    #[test]
    fn least_useful_size_is_the_first_to_go() {
        let wants = [want(2048, 2048, 2000.0), want(512, 512, 500.0), want(512, 512, 270.0)];
        let budget = bytes(2048) + bytes(512) + bytes(256);
        assert_eq!(plan(&wants, 64, budget, bytes), [2048, 512, 256]);
    }

    #[test]
    fn large_size_that_adds_little_goes_before_a_small_size_that_adds_more() {
        let wants = [want(2048, 2048, 1100.0), want(512, 512, 500.0), want(512, 512, 300.0)];
        let budget = bytes(2048) + bytes(512) + bytes(256);
        assert_eq!(plan(&wants, 64, budget, bytes), [1024, 512, 512]);
    }

    #[test]
    fn size_never_passes_what_the_texture_wants() {
        let wants = [want(64, 128, 5000.0)];
        assert_eq!(plan(&wants, 64, usize::MAX, bytes), [128]);
    }

    #[test]
    fn loaded_size_is_kept_against_a_slightly_more_useful_one() {
        let wants = [want(512, 512, 400.0), want(256, 512, 420.0)];
        let budget = bytes(512) + bytes(256);
        assert_eq!(plan(&wants, 64, budget, bytes), [512, 256]);
    }

    #[test]
    fn loaded_size_gives_way_to_a_much_more_useful_one() {
        let wants = [want(512, 512, 300.0), want(256, 512, 500.0)];
        let budget = bytes(512) + bytes(256);
        assert_eq!(plan(&wants, 64, budget, bytes), [256, 512]);
    }

    #[test]
    fn same_wants_give_the_same_plan() {
        let wants: Vec<Want> =
            (0..67).map(|index| want(64, 1024, 600.0 - (index % 7) as f32)).collect();
        let budget = 20 * 1024 * 1024;
        assert_eq!(plan(&wants, 64, budget, bytes), plan(&wants, 64, budget, bytes));
    }

    #[test]
    fn unknown_pixels_do_not_take_memory_from_known_ones() {
        let wants = [want(64, 512, f32::NAN), want(64, 512, 400.0)];
        assert_eq!(plan(&wants, 64, bytes(512) + bytes(64), bytes), [64, 512]);
    }

    #[test]
    fn each_texture_counts_its_own_bytes() {
        let wants = [want(64, 512, 500.0), want(64, 512, 400.0)];
        let blocks = [Blocks::ETC2_RGBA8, Blocks::ETC2_RGB8];
        let bytes = |index: usize, size: u32| blocks[index].chain_bytes(size);
        let budget = bytes(0, 512) + bytes(1, 512);
        assert_eq!(super::plan(&wants, 64, budget, bytes), [512, 512]);
        assert_eq!(super::plan(&wants, 64, budget - 1, bytes), [512, 256]);
    }

    #[test]
    fn no_textures_give_an_empty_plan() {
        assert_eq!(plan(&[], 64, 1000, bytes), Vec::<u32>::new());
    }
}
