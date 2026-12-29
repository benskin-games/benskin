//! Keeps the notes that Bevy writes for each mesh out of the way of an old graphics chip.
//!
//! Bevy 0.20.1 notes the size of every mesh, to unpack its corners. Without storage buffers, as with
//! OpenGL on an old Pixel 10, each note has a buffer of its own, and Bevy makes three bind groups for
//! each of them again in every frame, also for the meshes that nobody sees. With the thousands of
//! meshes of a town, that takes longer than the game itself. Our meshes are not packed, so nothing
//! reads their notes: without one, they all share the note that Bevy keeps for such a mesh.

use bevy::{
    mesh::{MeshVertexAttribute, VertexFormat},
    prelude::*,
    render::{
        Render, RenderApp, RenderSystems,
        mesh::{MeshMetadataFallbackMesh, RenderMesh, allocator::allocate_and_free_meshes},
        render_asset::ExtractedAssets,
        renderer::RenderDevice,
        storage_buffers_are_unsupported,
    },
};

/// The attributes that a note unpacks, and how Bevy packs them. `flora/packed.rs` packs plants in other
/// ways, which need no note.
const UNPACKED_WITH_A_NOTE: [(MeshVertexAttribute, VertexFormat); 3] = [
    (Mesh::ATTRIBUTE_POSITION, VertexFormat::Snorm16x4),
    (Mesh::ATTRIBUTE_UV_0, VertexFormat::Unorm16x2),
    (Mesh::ATTRIBUTE_UV_1, VertexFormat::Unorm16x2),
];

/// Lets all meshes share one note where the graphics chip needs a buffer for each.
pub struct SharedNotePlugin;

impl Plugin for SharedNotePlugin {
    fn build(&self, app: &mut App) {
        let Some(drawing) = app.get_sub_app_mut(RenderApp) else { return };
        drawing.add_systems(
            Render,
            share_the_note
                .run_if(needs_a_buffer_for_each)
                .in_set(RenderSystems::PrepareAssets)
                .before(allocate_and_free_meshes),
        );
    }
}

fn needs_a_buffer_for_each(device: Res<RenderDevice>) -> bool {
    storage_buffers_are_unsupported(&device.limits())
}

fn share_the_note(
    shared: Option<Res<MeshMetadataFallbackMesh>>,
    mut new: ResMut<ExtractedAssets<RenderMesh>>,
) {
    let shared = shared.map(|shared| shared.0.id());
    for (id, mesh) in &mut new.extracted {
        // Bevy stops the game when the shared note itself is missing.
        if Some(*id) != shared && !is_packed(mesh) {
            mesh.final_aabb = None;
            mesh.final_uv_ranges = [None; 2];
        }
    }
}

fn is_packed(mesh: &Mesh) -> bool {
    mesh.try_attributes().is_ok_and(|mut attributes| {
        attributes.any(|(found, _)| {
            UNPACKED_WITH_A_NOTE
                .iter()
                .any(|(plain, packed)| plain.id == found.id && *packed == found.format)
        })
    })
}

#[cfg(test)]
mod tests {
    use bevy::{
        asset::{AssetId, uuid::Uuid},
        mesh::AttributeQuantization,
    };

    use super::*;

    const SHARED: AssetId<Mesh> = AssetId::Uuid { uuid: Uuid::from_u128(1) };
    const OTHER: AssetId<Mesh> = AssetId::Uuid { uuid: Uuid::from_u128(2) };

    /// Whether the mesh still has its note after the system ran.
    fn keeps_its_note(id: AssetId<Mesh>, mut mesh: Mesh) -> bool {
        let ready = mesh.take_gpu_data().expect("a new mesh has its data");
        assert!(ready.final_aabb.is_some(), "Bevy writes a note for every mesh");
        let mut app = App::new();
        app.add_plugins(AssetPlugin::default());
        let mut new = ExtractedAssets::<RenderMesh>::default();
        new.extracted.push((id, ready));
        app.insert_resource(MeshMetadataFallbackMesh(Handle::Uuid(
            Uuid::from_u128(1),
            Default::default(),
        )))
        .insert_resource(new)
        .add_systems(Update, share_the_note);
        app.update();
        app.world().resource::<ExtractedAssets<RenderMesh>>().extracted[0].1.final_aabb.is_some()
    }

    fn cube() -> Mesh {
        Cuboid::default().into()
    }

    #[test]
    fn a_plain_mesh_shares_the_note() {
        assert!(!keeps_its_note(OTHER, cube()));
    }

    #[test]
    fn the_shared_note_itself_stays() {
        assert!(keeps_its_note(SHARED, cube()));
    }

    #[test]
    fn a_packed_plant_needs_no_note() {
        let mut plant = cube();
        plant
            .quantize_float32_attribute(Mesh::ATTRIBUTE_UV_0, AttributeQuantization::Snorm16)
            .expect("a cube can be packed");
        assert!(!keeps_its_note(OTHER, plant));
    }

    #[test]
    fn a_packed_mesh_keeps_the_note_that_unpacks_it() {
        let mut packed = cube();
        packed.compress_uv0().expect("a cube can be packed");
        assert!(keeps_its_note(OTHER, packed));
    }
}
