//! Where moss grows. `moss.wesl` paints it by the same rule, so the plants stand on the moss.

use bevy::math::Vec2;

/// The same number as `hash` in `sun_map.wesl`.
fn hash(at: Vec2) -> f32 {
    let mut p = [at.x * 0.1031, at.y * 0.1030, at.x * 0.0973].map(|it| it - it.floor());
    let more = p[0] * (p[1] + 33.33) + p[1] * (p[2] + 33.33) + p[2] * (p[0] + 33.33);
    p = p.map(|it| it + more);
    let mixed = (p[0] + p[1]) * p[2];
    mixed - mixed.floor()
}

/// The same number as `noise` in `sun_map.wesl`.
fn noise(at: Vec2) -> f32 {
    let (cell, part) = (at.floor(), at - at.floor());
    let ease = part * part * (3.0 - 2.0 * part);
    let row = |up: f32| {
        let [one, other] = [0.0, 1.0].map(|right| hash(cell + Vec2::new(right, up)));
        one + (other - one) * ease.x
    };
    let (near, far) = (row(0.0), row(1.0));
    near + (far - near) * ease.y
}

/// How far the moss is over the place where it begins: less than nothing where there is none. As
/// `thick` in `moss.wesl`.
pub(super) fn thick(at: Vec2) -> f32 {
    let share = ((noise(at * 0.061 + 71.0) - 0.55) / 0.28).clamp(0.0, 1.0);
    let damp = share * share * (3.0 - 2.0 * share);
    let patches = noise(at * 1.1 + 13.0) * 0.6 + noise(at * 4.3 + 5.0) * 0.4;
    patches - 1.0 + 0.66 * damp
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn some_roofs_have_moss_and_most_have_none() {
        // The share of moss on each of many roofs of 8 by 8 metres.
        let roofs: Vec<f32> = (0..900)
            .map(|roof| {
                let corner = Vec2::new((roof % 30) as f32, (roof / 30) as f32) * 23.0 - 345.0;
                let places =
                    (0..256).map(|it| corner + Vec2::new((it % 16) as f32, (it / 16) as f32) / 2.0);
                places.filter(|at| thick(*at) > 0.0).count() as f32 / 256.0
            })
            .collect();
        let share = |from: f32| roofs.iter().filter(|it| **it > from).count() as f32 / 900.0;
        assert!((0.2..0.5).contains(&share(0.05)), "{} have moss", share(0.05));
        assert!((0.04..0.25).contains(&share(0.4)), "{} are full of it", share(0.4));
    }

    #[test]
    fn the_shader_has_the_same_numbers() {
        let shader = include_str!("../moss.wesl");
        for rule in [
            "smoothstep(0.55, 0.83, noise(at * 0.061 + 71.0))",
            "noise(at * 1.1 + 13.0) * 0.6 + noise(at * 4.3 + 5.0) * 0.4",
            "patches - 1.0 + 0.66 * damp",
        ] {
            assert!(shader.contains(rule), "moss.wesl has no longer: {rule}");
        }
    }
}
