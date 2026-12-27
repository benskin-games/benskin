//! Meshes that change in nearly every frame, such as the puffs of dust, the glow of the lamps
//! and the patches under what moves.
//!
//! When the engine hears of one changed mesh, it asks every model of the town whether that mesh is its
//! own, once for the bounds and once for each kind of material. That takes long in a large town, so
//! these meshes go to the graphics chip without this question.

use bevy::{ecs::system::SystemParam, prelude::*};

/// Gives a mesh that only one thing shows a new shape.
///
/// The thing needs `NoFrustumCulling`, or its bounds stay those of an earlier shape.
#[derive(SystemParam)]
pub(crate) struct Redraw<'w> {
    meshes: ResMut<'w, Assets<Mesh>>,
    changes: MessageWriter<'w, AssetEvent<Mesh>>,
}

impl Redraw<'_> {
    pub(crate) fn get(&self, mesh: &Handle<Mesh>) -> Option<&Mesh> {
        self.meshes.get(mesh)
    }

    pub(crate) fn put(&mut self, shown: &Mesh3d, next: Mesh) {
        let id = shown.id();
        if let Some(mesh) = self.meshes.get_mut_untracked(id) {
            *mesh = next;
            // The renderer hears of it from here, and frees the room of the shape before.
            self.changes.write(AssetEvent::Modified { id });
        }
    }
}

#[cfg(test)]
mod tests {
    use bevy::asset::{AssetPlugin, prelude::AssetChanged};

    use super::*;

    #[derive(Resource, Default)]
    struct Heard {
        by_the_renderer: usize,
        by_every_model: usize,
    }

    fn listen(
        mut heard: ResMut<Heard>,
        mut changes: MessageReader<AssetEvent<Mesh>>,
        asked: Query<(), AssetChanged<Mesh3d>>,
    ) {
        let is_modified = |it: &&AssetEvent<Mesh>| matches!(it, AssetEvent::Modified { .. });
        heard.by_the_renderer += changes.read().filter(is_modified).count();
        heard.by_every_model += asked.iter().count();
    }

    #[test]
    fn only_the_renderer_hears_of_a_new_shape() {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, AssetPlugin::default())).init_asset::<Mesh>();
        app.init_resource::<Heard>().add_systems(Last, listen);
        let mesh = app.world_mut().resource_mut::<Assets<Mesh>>().add(Rectangle::default());
        app.world_mut().spawn(Mesh3d(mesh.clone()));
        app.update();
        app.update();
        *app.world_mut().resource_mut::<Heard>() = Heard::default();

        app.add_systems(Update, |shown: Single<&Mesh3d>, mut redraw: Redraw| {
            redraw.put(&shown, Cuboid::default().into());
        });
        app.update();

        let heard = app.world().resource::<Heard>();
        assert_eq!((heard.by_the_renderer, heard.by_every_model), (1, 0));
        let meshes = app.world().resource::<Assets<Mesh>>();
        assert_eq!(meshes.get(&mesh).map(Mesh::count_vertices), Some(24));
    }
}
