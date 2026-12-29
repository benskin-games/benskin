//! The shape of someone in the pose that they have now, without a skeleton: it stands in for them far away.

use bevy::{
    ecs::system::SystemParam,
    gltf::Gltf,
    mesh::{
        Indices, PrimitiveTopology, VertexAttributeValues,
        skinning::{SkinnedMesh, SkinnedMeshInverseBindposes},
    },
    prelude::*,
};

use super::{Body, Model, Models, Shown, weld::welded_for_a_still};

/// What is needed to read a pose. Read it once the bones have their places in the world.
#[derive(SystemParam)]
pub(crate) struct Poses<'w, 's> {
    files: Res<'w, Models>,
    meshes: Res<'w, Assets<Mesh>>,
    binds: Res<'w, Assets<SkinnedMeshInverseBindposes>>,
    models: Query<'w, 's, (&'static Model, &'static Shown, &'static GlobalTransform)>,
    skins: Query<'w, 's, (&'static SkinnedMesh, &'static Body)>,
    bones: Query<'w, 's, &'static GlobalTransform>,
}

impl Poses<'_, '_> {
    /// The file that this model comes from, on its way or loaded.
    pub(crate) fn file(&self, model: &Model) -> Option<&Handle<Gltf>> {
        self.files.files.get(model)
    }

    /// The welded copy of this model, in the space of the model, and the file it comes from. `None` until
    /// a first movement gave it a pose.
    pub(crate) fn still(&self, model: Entity) -> Option<(Mesh, Handle<Gltf>)> {
        let (kind, shown, place) = self.models.get(model).ok()?;
        shown.plays?;
        let (skin, body) = shown.skins.iter().find_map(|&it| self.skins.get(it).ok())?;
        let from_the_world = Mat4::from(place.affine()).inverse();
        let binds = self.binds.get(&skin.inverse_bindposes)?;
        let bones = skin.joints.iter().zip(binds.iter()).map(|(&bone, bind)| {
            Some(from_the_world * Mat4::from(self.bones.get(bone).ok()?.affine()) * *bind)
        });
        let bones: Vec<Mat4> = bones.collect::<Option<_>>()?;
        let light = welded_for_a_still(self.meshes.get(&body.whole)?)?;
        let still = frozen(&light, &bones)?;
        Some((still, self.file(kind)?.clone()))
    }
}

/// This mesh as its bones move it now, without its bones.
fn frozen(mesh: &Mesh, bones: &[Mat4]) -> Option<Mesh> {
    let corners = mesh.attribute(Mesh::ATTRIBUTE_POSITION)?.as_float3()?;
    let normals = mesh.attribute(Mesh::ATTRIBUTE_NORMAL)?.as_float3()?;
    let Some(VertexAttributeValues::Uint16x4(joints)) = mesh.attribute(Mesh::ATTRIBUTE_JOINT_INDEX)
    else {
        return None;
    };
    let Some(VertexAttributeValues::Float32x4(weights)) =
        mesh.attribute(Mesh::ATTRIBUTE_JOINT_WEIGHT)
    else {
        return None;
    };
    let moves = joints.iter().zip(weights).map(|(joints, weights)| {
        joints.iter().zip(weights).try_fold(Mat4::ZERO, |sum, (&bone, &weight)| {
            Some(sum + *bones.get(usize::from(bone))? * weight)
        })
    });
    let moves: Vec<Mat4> = moves.collect::<Option<_>>()?;
    let corners: Vec<Vec3> =
        moves.iter().zip(corners).map(|(it, &at)| it.transform_point3(at.into())).collect();
    let normals: Vec<Vec3> = moves
        .iter()
        .zip(normals)
        .map(|(it, &normal)| it.transform_vector3(normal.into()).normalize_or_zero())
        .collect();
    let order = mesh.indices()?.iter().map(|it| it as u32).collect();
    Some(
        Mesh::new(PrimitiveTopology::TriangleList, default())
            .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, corners)
            .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, normals)
            .with_inserted_attribute(
                Mesh::ATTRIBUTE_UV_0,
                mesh.attribute(Mesh::ATTRIBUTE_UV_0)?.clone(),
            )
            .with_inserted_indices(Indices::U32(order)),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_corner_goes_where_its_bones_go() {
        let mesh = Mesh::from(Cuboid::from_length(1.0));
        let count = mesh.count_vertices();
        let mesh = mesh
            .with_inserted_attribute(
                Mesh::ATTRIBUTE_JOINT_INDEX,
                VertexAttributeValues::Uint16x4(vec![[0, 1, 0, 0]; count]),
            )
            .with_inserted_attribute(
                Mesh::ATTRIBUTE_JOINT_WEIGHT,
                vec![[0.5, 0.5, 0.0, 0.0]; count],
            );
        let bones = [Mat4::IDENTITY, Mat4::from_translation(Vec3::X * 4.0)];
        let still = frozen(&mesh, &bones).unwrap();
        let old = mesh.attribute(Mesh::ATTRIBUTE_POSITION).unwrap().as_float3().unwrap();
        let new = still.attribute(Mesh::ATTRIBUTE_POSITION).unwrap().as_float3().unwrap();
        assert!(old.iter().zip(new).all(|(old, new)| (new[0] - old[0] - 2.0).abs() < 1e-5));
        assert!(!still.contains_attribute(Mesh::ATTRIBUTE_JOINT_WEIGHT));
        assert!(frozen(&mesh, &bones[..1]).is_none(), "a bone is missing");
    }
}
