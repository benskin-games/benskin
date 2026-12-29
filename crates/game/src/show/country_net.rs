//! A number for each corner of a net over the country, the same as in the shaders. A pattern that a shader
//! draws and that the game needs too is made from it: where water stands, and where moss grows.

use bevy::math::Vec2;

/// From 0 to 1, as `corner` in `country.wesl`.
pub(crate) fn corner(at: Vec2) -> f32 {
    let at = at.as_ivec2().as_uvec2();
    let mut one = at.x.wrapping_mul(374_761_393) ^ at.y.wrapping_mul(668_265_263);
    one = (one ^ (one >> 13)).wrapping_mul(1_274_126_177);
    ((one ^ (one >> 16)) & 0xffff) as f32 / 65_535.0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_numbers_are_even_everywhere_in_the_country() {
        // Around the middle of the country, and at its end with 13 corners to a metre.
        for from in [-50.0, 60_000.0] {
            let corners = (0..10_000_u16).map(|it| (f32::from(it % 100), f32::from(it / 100)));
            let numbers: Vec<f32> =
                corners.map(|(x, z)| corner(Vec2::new(from + x, z - from))).collect();
            for tenth in 0..10_u8 {
                let low = f32::from(tenth) / 10.0;
                let count = numbers.iter().filter(|it| (low..low + 0.1).contains(*it)).count();
                assert!((850..1150).contains(&count), "{count} from {low}");
            }
            let mean = |of: &mut dyn Iterator<Item = f32>| of.sum::<f32>() / 9_900.0;
            for apart in [1, 100] {
                let pairs = numbers.iter().zip(&numbers[apart..]);
                let alike = mean(&mut pairs.map(|(one, other)| (one - 0.5) * (other - 0.5)));
                assert!(alike.abs() < 0.004, "neighbours are alike: {alike}");
            }
        }
    }

    #[test]
    fn the_shader_has_the_same_numbers() {
        let shader = include_str!("country.wesl");
        for rule in [
            "vec2<u32>(vec2<i32>(at)) * vec2(374761393u, 668265263u)",
            "mixed.x ^ mixed.y",
            "(one ^ (one >> 13u)) * 1274126177u",
            "f32((one ^ (one >> 16u)) & 0xffffu) / 65535.0",
        ] {
            assert!(shader.contains(rule), "country.wesl has no longer: {rule}");
        }
    }

    /// A sum of fractions gives another number when the chip keeps more digits on the way, and then
    /// a pattern has cuts. Every noise over the country asks for whole numbers.
    #[test]
    fn no_noise_of_the_country_sums_fractions() {
        let shaders = [
            include_str!("street_water.wesl"),
            include_str!("sun_map.wesl"),
            include_str!("horizon/horizon.wesl"),
        ];
        for shader in shaders {
            let noise = shader.split("\nfn ").find(|it| it.starts_with("noise(")).unwrap();
            assert!(noise.contains("corner(cell") && !noise.contains("hash("), "{noise}");
        }
    }
}
