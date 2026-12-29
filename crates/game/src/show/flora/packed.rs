//! The mesh of plants in about half the bytes, for the graphics chip. A piece of forest has 90,000
//! corners, and the drawing waits while they go there.
//!
//! Both shaders of the plants unpack the colours again: `unpacked` in `breeze.wesl`. The engine does the
//! rest.

use bevy::{
    mesh::{AttributeQuantization, MeshAttributeCompressionError, VertexAttributeValues},
    prelude::*,
};

use crate::measured::measured;

/// A colour up to this fits. A bright tip of a leaf goes a little over 1.
const BRIGHTEST: f32 = 2.0;
/// A distance keeps each metre up to the first of these, each second one up to the next, and from there
/// each twelfth one, in metres. A plant takes longer than such a step to come.
const FINE: f32 = 96.0;
const MIDDLE: f32 = 256.0;
/// The number of the distance `MIDDLE`.
const FROM_THE_MIDDLE: f32 = FINE + (MIDDLE - FINE) / 2.0;
/// In the place of both distances, this says that the plant shows at any distance.
const EVERYWHERE: f32 = 254.0;

/// The number of a distance, from 0 to 239.
fn number_of(distance: f32) -> f32 {
    if distance < FINE {
        distance
    } else if distance < MIDDLE {
        FINE + ((distance - FINE) / 2.0).floor()
    } else {
        FROM_THE_MIDDLE + ((distance - MIDDLE) / 12.0).floor()
    }
}

/// The alpha of a packed corner. `code` is what `Span::code` writes, or 1 for a plant without a span.
fn alpha(code: f32) -> f32 {
    let [from, until] = if code < 1024.0 {
        [EVERYWHERE; 2]
    } else {
        let until = (code / 1024.0).floor();
        [code - until * 1024.0, until].map(number_of)
    };
    (from + until * 256.0) / f32::from(u16::MAX)
}

/// The mesh with its box and in fewer bytes: 32 for each corner instead of 56. Its places keep their full
/// size, because both drawings of a plant and its shadow must agree about them.
pub(crate) fn packed(mesh: Mesh) -> Mesh {
    let mut mesh = measured(mesh);
    if let Err(error) = pack(&mut mesh) {
        warn_once!("a mesh of plants keeps its size: {error}");
    }
    mesh
}

fn pack(mesh: &mut Mesh) -> Result<(), MeshAttributeCompressionError> {
    if let Some(VertexAttributeValues::Float32x4(colors)) =
        mesh.attribute_mut(Mesh::ATTRIBUTE_COLOR)
    {
        for color in colors {
            let [red, green, blue, code] = *color;
            let [red, green, blue] = [red, green, blue].map(|it| it / BRIGHTEST);
            *color = [red, green, blue, alpha(code)];
        }
    }
    mesh.quantize_colors(AttributeQuantization::Unorm16)?;
    mesh.compress_normals()?;
    // Not as the engine packs them: it would need a note for each mesh, see `shared_note.rs`.
    mesh.quantize_float32_attribute(Mesh::ATTRIBUTE_UV_0, AttributeQuantization::Snorm16)?;
    // Whole numbers stay as they are: they say which kind of bark it is.
    mesh.quantize_float32_attribute(Mesh::ATTRIBUTE_UV_1, AttributeQuantization::Float16)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use bevy::mesh::PrimitiveTopology;

    use super::*;
    use crate::flora::{Copse, Detail, Span, Thicket};

    /// As `code_of` in `breeze.wesl`.
    fn code_of(alpha: u16) -> f32 {
        let until = (f32::from(alpha) / 256.0).floor();
        let from = f32::from(alpha) - until * 256.0;
        let metres = |number: f32| {
            number + (number - FINE).max(0.0) + (number - FROM_THE_MIDDLE).max(0.0) * 10.0
        };
        if until >= 240.0 { 1.0 } else { metres(from) + metres(until) * 1024.0 }
    }

    fn sent(alpha: f32) -> u16 {
        (alpha * f32::from(u16::MAX)).round() as u16
    }

    #[test]
    fn a_packed_corner_keeps_its_distances() {
        for (from, until) in [(0.0, 9.0), (12.0, 13.0), (90.0, 128.0), (95.0, 254.0), (0.0, 1012.0)]
        {
            let code = Span::new(from, until).code();
            assert_eq!(code_of(sent(alpha(code))), code, "from {from} until {until} m");
        }
        assert_eq!(code_of(sent(alpha(1.0))), 1.0);
    }

    #[test]
    fn one_copy_comes_where_the_other_one_goes() {
        for at in 1..=1023u16 {
            let at = f32::from(at);
            let [goes, comes] = [Span::new(0.0, at), Span::new(at, 1023.0)]
                .map(|it| code_of(sent(alpha(it.code()))));
            let until = (goes / 1024.0).floor();
            assert_eq!(until, comes % 1024.0);
            // The forest goes from 135 m on, or from 171: nobody may see that this changes.
            let step = if at < MIDDLE { 2.0 } else { 12.0 };
            assert!(until <= at && at - until < step, "{until} for {at} m");
        }
    }

    /// Plants of many kinds, as the game grows them.
    fn plants() -> Mesh {
        let span = Span::new(0.0, 100.0);
        let mut rng = fastrand::Rng::with_seed(3);
        let mut wood = Thicket::default();
        wood.undergrowth(Vec3::ZERO, (0.8, 0.5), (span, Detail::Best), &mut rng);
        wood.sapling(Vec3::X * 3.0, (span, Detail::Best), &mut rng);
        let mut grass = Copse::default();
        grass.grass((Vec3::ZERO, 1.4), (1.5, 6), span, 3);
        let mut all = wood.mesh().unwrap();
        all.merge(&grass.mesh().unwrap()).unwrap();
        all
    }

    #[test]
    fn every_number_of_a_plant_fits() {
        let plants = plants();
        let Some(VertexAttributeValues::Float32x2(places)) = plants.attribute(Mesh::ATTRIBUTE_UV_0)
        else {
            panic!("a plant without pictures")
        };
        assert!(places.iter().flatten().all(|it| (0.0..=1.0).contains(it)));
        let Some(VertexAttributeValues::Float32x4(colors)) =
            plants.attribute(Mesh::ATTRIBUTE_COLOR)
        else {
            panic!("a plant without colours")
        };
        let most = colors.iter().flat_map(|it| &it[..3]).copied().fold(0.0, f32::max);
        assert!(most <= BRIGHTEST, "{most}");
    }

    #[test]
    fn a_packed_mesh_takes_32_bytes_for_each_corner() {
        let plants = plants();
        let (corners, before) = (plants.count_vertices(), plants.get_vertex_buffer_size());
        let packed = packed(plants);
        assert_eq!((before, packed.get_vertex_buffer_size()), (corners * 56, corners * 32));
        assert_eq!(packed.count_vertices(), corners);
        assert!(packed.final_aabb.is_some());
    }

    #[test]
    fn the_kind_of_bark_stays_exact() {
        let kinds = vec![[0.25, -1.0], [0.5, -2.0], [0.125, -3.0]];
        let mut mesh = Mesh::new(PrimitiveTopology::TriangleList, default())
            .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, vec![[0.0f32; 3]; 3])
            .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, vec![[0.0f32, 1.0, 0.0]; 3])
            .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, vec![[1.0f32; 4]; 3])
            .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, vec![[0.5f32; 2]; 3])
            .with_inserted_attribute(Mesh::ATTRIBUTE_UV_1, kinds.clone());
        pack(&mut mesh).unwrap();
        let Some(VertexAttributeValues::Float16x2(packed)) = mesh.attribute(Mesh::ATTRIBUTE_UV_1)
        else {
            panic!("not packed")
        };
        let again: Vec<_> = packed.iter().map(|it| it.map(|it| it.to_f32())).collect();
        assert_eq!(again, kinds);
    }

    /// Our copy of the engine writes them in blocks: `vendor/bevy_mesh`.
    #[test]
    fn the_engine_puts_each_number_of_each_corner_in_its_place() {
        for corners in [1u16, 3, 511, 512, 513, 2_000] {
            let number = |corner: u16, more: u16| f32::from(corner) + f32::from(more) * 0.25;
            let all = 0..corners;
            let places: Vec<_> = all.clone().map(|it| [0, 1, 2].map(|at| number(it, at))).collect();
            let other: Vec<_> = all.map(|it| [3, 4].map(|at| number(it, at))).collect();
            let mesh = Mesh::new(PrimitiveTopology::TriangleList, default())
                .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, places)
                .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, other);
            let bytes = mesh.create_packed_vertex_buffer_data();
            assert_eq!(bytes.len(), usize::from(corners) * 20);
            let sent = bytes.as_chunks::<4>().0.iter().map(|it| f32::from_ne_bytes(*it));
            let right = (0..corners).flat_map(|it| (0..5).map(move |at| number(it, at)));
            assert!(sent.eq(right), "{corners} corners");
        }
    }
}
