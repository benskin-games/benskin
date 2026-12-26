//! What the processor's side of the game holds: the pictures, shapes and sounds that stay in RAM.

use bevy::{audio::AudioSource, ecs::system::SystemParam, prelude::*};

/// Counts what is in RAM now.
#[derive(SystemParam)]
pub(super) struct Ram<'w> {
    images: Option<Res<'w, Assets<Image>>>,
    meshes: Option<Res<'w, Assets<Mesh>>>,
    sounds: Option<Res<'w, Assets<AudioSource>>>,
}

impl Ram<'_> {
    /// The bytes of the pictures. One that went to the graphics chip only has no bytes here.
    pub(super) fn textures(&self) -> u64 {
        let bytes = |image: &Image| image.data.as_ref().map_or(0, Vec::len) as u64;
        self.images.iter().flat_map(|images| images.iter()).map(|(_, image)| bytes(image)).sum()
    }

    /// The bytes of the points and triangles.
    pub(super) fn models(&self) -> u64 {
        self.meshes.iter().flat_map(|meshes| meshes.iter()).map(|(_, mesh)| bytes_of(mesh)).sum()
    }

    /// The bytes of the sounds, compressed as in their files.
    pub(super) fn sounds(&self) -> u64 {
        let sounds = self.sounds.iter().flat_map(|sounds| sounds.iter());
        sounds.map(|(_, sound)| sound.bytes.len() as u64).sum()
    }
}

/// Nothing for a mesh that went to the graphics chip only.
fn bytes_of(mesh: &Mesh) -> u64 {
    let points = mesh.try_attributes().map_or(0, |attributes| {
        attributes.map(|(_, values)| values.get_bytes().len() as u64).sum()
    });
    let triangles = mesh.try_indices().map_or(0, |indices| match indices {
        bevy::mesh::Indices::U16(indices) => size_of_val(indices.as_slice()) as u64,
        bevy::mesh::Indices::U32(indices) => size_of_val(indices.as_slice()) as u64,
    });
    points + triangles
}
