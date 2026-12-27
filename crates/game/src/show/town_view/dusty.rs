//! The dust of the roads on a vehicle: all of it low on the body, and hardly any on its roof. The
//! corners of the mesh carry it as a colour, so it needs no picture, and every copy of a vehicle,
//! near or far, has it at the same places.

use bevy::{mesh::VertexAttributeValues, prelude::*};

/// What the dust leaves of the colour under it, linear.
const DUST: Vec3 = Vec3::new(0.40, 0.20, 0.095);
/// Up to here, a body has all of its dust, and from there on only what the wind left, in metres.
const HEIGHT: (f32, f32) = (0.4, 1.2);
/// Those two shares, from 0 to 1.
const SHARE: (f32, f32) = (0.85, 0.12);
/// The waves of the clouds of dust, in radians for each metre.
const WAVES: Vec3 = Vec3::new(2.3, 3.7, 1.9);

/// The colour that the dust gives to a white vehicle at this place.
fn dust_at(at: Vec3) -> Vec3 {
    let up = ((at.y - HEIGHT.0) / (HEIGHT.1 - HEIGHT.0)).clamp(0.0, 1.0);
    let clouds = (at * WAVES).element_sum().sin() * (at.z * 2.9 - at.x * 1.3).sin();
    let share = SHARE.0.lerp(SHARE.1, up * up * (3.0 - 2.0 * up)) * (1.0 + 0.3 * clouds);
    Vec3::ONE.lerp(DUST, share.min(1.0))
}

/// The same vehicle after some weeks on the roads. Its wheels stand at the height 0.
pub(super) fn dusty(vehicle: Mesh) -> Mesh {
    let Some(VertexAttributeValues::Float32x3(corners)) =
        vehicle.attribute(Mesh::ATTRIBUTE_POSITION)
    else {
        return vehicle;
    };
    let dust = corners.iter().map(|&at| dust_at(at.into()).extend(1.0).to_array());
    let dust: Vec<[f32; 4]> = dust.collect();
    vehicle.with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, dust)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_white_car_is_brown_below_and_nearly_white_on_its_roof() {
        for step in 0..40 {
            let along = Vec3::Z * step as f32 * 0.1;
            let (low, roof) = (dust_at(along + Vec3::Y * 0.3), dust_at(along + Vec3::Y * 1.5));
            assert!(low.z < 0.55 && low.x > low.z, "{low}");
            assert!(roof.min_element() > 0.8, "{roof}");
        }
    }
}
