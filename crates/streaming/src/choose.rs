//! Which size a texture needs, from its size on screen.

/// The limits of one texture.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SizePolicy {
    /// The size that is always loaded, in pixels.
    pub smallest: u32,
    /// The largest size this texture may use, in pixels.
    pub largest: u32,
    /// Texels wanted for each pixel on screen. 1.0 is sharp, and a lower value saves memory.
    pub texels_per_pixel: f32,
    /// How far the need must fall under a size's lower limit before the texture shrinks, as a
    /// share from 0.0 to 1.0. It stops a texture from switching back and forth at a limit.
    pub shrink_margin: f32,
}

impl Default for SizePolicy {
    fn default() -> Self {
        Self { smallest: 64, largest: 2048, texels_per_pixel: 1.0, shrink_margin: 0.25 }
    }
}

/// Returns the size a texture should have, given its `current` size and the `pixels` it covers
/// on screen.
///
/// The size grows as soon as the texture covers more pixels than it has texels. It shrinks only
/// when the need falls under the lower limit by [`SizePolicy::shrink_margin`].
#[must_use]
pub fn choose_size(current: u32, pixels: f32, policy: &SizePolicy) -> u32 {
    let largest = policy.largest.max(policy.smallest);
    let current = current.clamp(policy.smallest, largest);
    let texels = pixels * policy.texels_per_pixel;
    if texels.is_nan() {
        return current;
    }
    let fit = |texels: f32| {
        let mut size = policy.smallest;
        while size < largest && (size as f32) < texels {
            size = size.saturating_mul(2).min(largest);
        }
        size
    };
    let needed = fit(texels);
    if needed > current {
        return needed;
    }
    let kept_share = 1.0 - policy.shrink_margin.clamp(0.0, 0.99);
    fit(texels / kept_share).min(current)
}

#[cfg(test)]
mod tests {
    use super::*;

    const PROP: SizePolicy =
        SizePolicy { smallest: 64, largest: 512, texels_per_pixel: 1.0, shrink_margin: 0.25 };
    const HERO: SizePolicy = SizePolicy { largest: 2048, ..PROP };

    #[test]
    fn far_object_uses_the_smallest_size() {
        assert_eq!(choose_size(64, 10.0, &HERO), 64);
    }

    #[test]
    fn close_object_uses_the_largest_size() {
        assert_eq!(choose_size(64, 3000.0, &HERO), 2048);
    }

    #[test]
    fn size_never_passes_the_largest_of_the_model() {
        assert_eq!(choose_size(64, 3000.0, &PROP), 512);
    }

    #[test]
    fn size_has_at_least_one_texel_for_each_pixel() {
        assert_eq!(choose_size(64, 257.0, &HERO), 512);
    }

    #[test]
    fn size_is_not_larger_than_the_pixels_need() {
        assert_eq!(choose_size(64, 256.0, &HERO), 256);
    }

    #[test]
    fn size_grows_several_steps_at_once() {
        assert_eq!(choose_size(64, 900.0, &HERO), 1024);
    }

    #[test]
    fn size_stays_just_under_its_lower_limit() {
        assert_eq!(choose_size(512, 250.0, &HERO), 512);
    }

    #[test]
    fn size_shrinks_under_the_margin() {
        assert_eq!(choose_size(512, 150.0, &HERO), 256);
    }

    #[test]
    fn size_shrinks_to_the_smallest_when_far() {
        assert_eq!(choose_size(2048, 10.0, &HERO), 64);
    }

    #[test]
    fn need_that_crosses_a_limit_back_and_forth_switches_once() {
        let mut size = 256;
        let mut switches = 0;
        for step in 0..100 {
            let pixels = if step % 2 == 0 { 250.0 } else { 262.0 };
            let next = choose_size(size, pixels, &HERO);
            switches += u32::from(next != size);
            size = next;
        }
        assert_eq!((size, switches), (512, 1));
    }

    #[test]
    fn fewer_texels_per_pixel_give_a_smaller_size() {
        let soft = SizePolicy { texels_per_pixel: 0.5, ..HERO };
        assert_eq!(choose_size(64, 512.0, &soft), 256);
    }

    #[test]
    fn more_pixels_never_give_a_smaller_size() {
        let mut last = 0;
        for pixels in 0..4000 {
            let size = choose_size(64, pixels as f32, &HERO);
            assert!(size >= last, "{pixels} px gave {size} after {last}");
            last = size;
        }
    }

    #[test]
    fn current_size_over_the_largest_comes_back_under_it() {
        assert_eq!(choose_size(2048, 3000.0, &PROP), 512);
    }

    #[test]
    fn unknown_need_keeps_the_current_size() {
        assert_eq!(choose_size(256, f32::NAN, &HERO), 256);
    }

    #[test]
    fn endless_need_uses_the_largest_size() {
        assert_eq!(choose_size(64, f32::INFINITY, &HERO), 2048);
    }

    #[test]
    fn negative_need_uses_the_smallest_size() {
        assert_eq!(choose_size(64, -5.0, &HERO), 64);
    }

    #[test]
    fn largest_under_the_smallest_gives_the_smallest() {
        let broken = SizePolicy { largest: 32, ..HERO };
        assert_eq!(choose_size(64, 3000.0, &broken), 64);
    }
}
