//! Reads the parts of a vehicle's file. They hang from one that stays at the origin, and its front is
//! at -x in the file.

use std::f32::consts::FRAC_PI_2;

use bevy::{
    asset::RenderAssetUsages,
    ecs::system::SystemParam,
    gltf::{Gltf, GltfMaterial, GltfMesh, GltfNode},
    mesh::VertexAttributeValues,
    prelude::*,
};

use super::Rolling;
use crate::cars_view::{FRONT, LampsAt, REAR};

/// How far a lit glass lies before the glass of the plain model, and of the fine one, in metres: the
/// light copy that shows from afar is a little thicker in places.
pub(super) const BEFORE: [f32; 2] = [0.015, 0.004];

/// The files that are there, and what they hold.
#[derive(SystemParam)]
pub(super) struct Models<'w> {
    scenes: Res<'w, Assets<Gltf>>,
    nodes: Res<'w, Assets<GltfNode>>,
    shapes: Res<'w, Assets<GltfMesh>>,
    meshes: Res<'w, Assets<Mesh>>,
    materials: Res<'w, Assets<GltfMaterial>>,
}

/// From the direction of a file to that of the game.
fn turn() -> Quat {
    Quat::from_rotation_y(FRAC_PI_2)
}

impl Models<'_> {
    /// The one mesh of a file with a single part, and its material.
    pub(super) fn single(&self, file: &Handle<Gltf>) -> Option<(&Mesh, &GltfMaterial)> {
        let shape = self.shapes.get(self.scenes.get(file)?.meshes.first()?)?.primitives.first()?;
        Some((self.meshes.get(&shape.mesh)?, self.materials.get(shape.material.as_ref()?)?))
    }

    fn mesh_of(&self, node: &GltfNode) -> Option<Mesh> {
        let shape = self.shapes.get(node.mesh.as_ref()?)?.primitives.first()?;
        self.meshes.get(&shape.mesh).cloned()
    }

    /// The parts whose names `has` wants, in one mesh.
    pub(super) fn join(&self, file: &Handle<Gltf>, has: impl Fn(&str) -> bool) -> Option<Mesh> {
        let parts = self.scenes.get(file)?.nodes.iter().filter_map(|node| {
            let node = self.nodes.get(node).filter(|node| has(&node.name))?;
            Some(self.mesh_of(node)?.transformed_by(node.transform))
        });
        let mut whole = parts.reduce(|mut whole, part| {
            whole.merge(&part).ok();
            whole
        })?;
        whole.asset_usage = RenderAssetUsages::default();
        Some(whole)
    }

    /// The glass of one kind of lamp in this colour, just before the one of the model.
    fn lit(&self, file: &Handle<Gltf>, name: &str, color: Color, before: f32) -> Option<Mesh> {
        let mut glass = self.join(file, |it| it == name)?.rotated_by(turn());
        let normals = glass.attribute(Mesh::ATTRIBUTE_NORMAL)?.as_float3()?.to_vec();
        let Some(VertexAttributeValues::Float32x3(places)) =
            glass.attribute_mut(Mesh::ATTRIBUTE_POSITION)
        else {
            return None;
        };
        for (place, normal) in places.iter_mut().zip(normals) {
            *place = (Vec3::from(*place) + before * Vec3::from(normal)).into();
        }
        let count = glass.count_vertices();
        let color = color.to_linear().to_f32_array();
        Some(glass.with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, vec![color; count]))
    }

    /// The parts of a vehicle that drives. Its lit glass lies this far before the glass.
    pub(super) fn rolling(&self, file: &Handle<Gltf>, before: f32) -> Option<Rolling<Mesh>> {
        let is_wheel = |name: &str| name.starts_with("wheel");
        let nodes = self.scenes.get(file)?.nodes.iter().filter_map(|node| self.nodes.get(node));
        let wheels: Vec<_> = nodes.filter(|node| is_wheel(&node.name)).collect();
        let wheel = |name: &str| {
            let node = wheels.iter().find(|node| node.name == name)?;
            let mut wheel = self.mesh_of(node)?.rotated_by(turn());
            wheel.asset_usage = RenderAssetUsages::default();
            Some(wheel)
        };
        let at = wheels.iter().map(|node| turn() * node.transform.translation).collect();
        let front = self.lit(file, "headlamp_glass", FRONT, before)?;
        let back = self.lit(file, "tail_lamp", REAR, before)?;
        let lamps = LampsAt { front: faces(&front)?, back: faces(&back)? };
        let mut glass = front;
        glass.merge(&back).ok()?;
        Some(Rolling {
            frame: self.join(file, |name| !is_wheel(name))?.rotated_by(turn()),
            wheel: wheel("wheel_rear_left")?,
            front: wheel("wheel_front"),
            at,
            glass,
            lamps,
        })
    }

    /// What its material is named.
    pub(super) fn named(&self, file: &Handle<Gltf>) -> Option<&str> {
        self.scenes.get(file)?.named_materials.keys().next().map(AsRef::as_ref)
    }

    /// How its surfaces look: their colours, and which of them shine.
    pub(super) fn paint_of(&self, file: &Handle<Gltf>) -> Option<StandardMaterial> {
        let (_, own) = self.single(file)?;
        let shines = own.metallic_roughness_texture.is_some();
        Some(StandardMaterial {
            base_color_texture: Some(own.base_color_texture.clone()?),
            // Without a picture of what shines, all of it is dull.
            perceptual_roughness: if shines { own.perceptual_roughness } else { 1.0 },
            metallic: if shines { own.metallic } else { 0.0 },
            metallic_roughness_texture: own.metallic_roughness_texture.clone(),
            ..default()
        })
    }
}

/// The outer face of the glass on the left, and of the one on the right. The car looks along `z`.
fn faces(glass: &Mesh) -> Option<[Vec3; 2]> {
    let places = glass.attribute(Mesh::ATTRIBUTE_POSITION)?.as_float3()?;
    let middle = |is_left: bool| {
        let own = places.iter().map(|&at| Vec3::from(at)).filter(|at| (at.x > 0.0) == is_left);
        let (low, high) = own.map(|at| (at, at)).reduce(|a, b| (a.0.min(b.0), a.1.max(b.1)))?;
        let middle = low.midpoint(high);
        Some(middle.with_z(if middle.z > 0.0 { high.z } else { low.z }))
    };
    Some([middle(true)?, middle(false)?])
}
