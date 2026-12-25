//! A number that nobody can foresee.

/// A new number at each call and at each start.
#[must_use]
pub fn unforeseen() -> u64 {
    #[cfg(target_arch = "wasm32")]
    {
        // Without a clock, `fastrand` starts with the same number in every browser.
        let half = || (js_sys::Math::random() * f64::from(u32::MAX)) as u64;
        half() << 32 | half()
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        fastrand::u64(..)
    }
}
