//! The water shows the light copies of people, animals and carts on the level with simple copies. It
//! moves too much to show a whole one, so it takes the welded copies of whoever is far away. Both files have the same skeleton, so the copy walks along.

use bevy::{
    gltf::{Gltf, GltfMesh},
    light::NotShadowCaster,
    mesh::skinning::SkinnedMesh,
    prelude::*,
};

use super::far::{Body, Copies, Cut};
use crate::{
    mirror::{Mirror, only_mirrored},
    mirror_copies::{Mirrored, WaterCopy},
};

type Coat = MeshMaterial3d<StandardMaterial>;
type Whole = (
    Entity,
    &'static Body,
    &'static InheritedVisibility,
    &'static Coat,
    Option<&'static SkinnedMesh>,
);
type Repainted = (With<Body>, Changed<Coat>);
type InTheWater = (With<WaterCopy>, Without<Body>);

/// Gives each body that shows its copy, once the light file is there. Until then, the water shows the
/// body itself.
pub(super) fn show(
    mut commands: Commands,
    mirror: Option<Res<Mirror>>,
    assets: (Res<AssetServer>, Res<Assets<Gltf>>, Res<Assets<GltfMesh>>),
    (mut copies, mut shapes): (ResMut<Copies>, ResMut<Assets<Mesh>>),
    bodies: Query<Whole, Without<Mirrored>>,
) {
    if !mirror.is_some_and(|it| it.is_on && it.shows_copies) {
        return;
    }
    for (whole, body, is_seen, coat, bones) in &bodies {
        if !is_seen.get() || !body.model.has_a_light_copy() {
            continue;
        }
        let Some(light) = copies.mesh(body, Cut::Light, (&assets.0, &assets.1, &assets.2)) else {
            continue;
        };
        let welded = body.part.is_none().then(|| copies.weld(&light, true, &mut shapes)).flatten();
        let light = welded.unwrap_or(light);
        let mut copy = commands.spawn((
            Name::new("Copy in the water"),
            WaterCopy,
            only_mirrored(),
            Mesh3d(light),
            coat.clone(),
            NotShadowCaster,
            // It goes where the body goes, and hides with it.
            ChildOf(whole),
        ));
        if let Some(bones) = bones {
            copy.insert(bones.clone());
        }
        let copy = copy.id();
        commands.entity(whole).insert(Mirrored(Some(copy)));
    }
}

/// Paints a copy again when its body gets another coat.
pub(super) fn keep_the_coat(
    bodies: Query<(&Mirrored, &Coat), Repainted>,
    mut copies: Query<&mut Coat, InTheWater>,
) {
    for (mirrored, coat) in &bodies {
        if let Some(mut its) = mirrored.0.and_then(|copy| copies.get_mut(copy).ok()) {
            its.set_if_neq(coat.clone());
        }
    }
}

#[cfg(test)]
mod tests {
    use std::time::{Duration, Instant};

    use bevy::{
        camera::visibility::RenderLayers,
        log::LogPlugin,
        render::{RenderPlugin, settings::WgpuSettings},
        winit::WinitPlugin,
    };

    use super::*;
    use crate::walking::{Model, WalkingPlugin};

    #[test]
    fn the_water_shows_a_light_zebu_in_the_same_coat() {
        let no_graphics = WgpuSettings { backends: None, ..default() };
        let mut app = App::new();
        app.add_plugins((
            DefaultPlugins
                .set(RenderPlugin { render_creation: no_graphics.into(), ..default() })
                .disable::<WinitPlugin>()
                .disable::<LogPlugin>(),
            WalkingPlugin,
        ))
        .insert_resource(Mirror { is_on: true, shows_copies: true, ..default() });
        app.finish();
        app.cleanup();
        app.world_mut().spawn((Model::Zebu, Visibility::default()));
        let start = Instant::now();
        let (body, copy) = loop {
            app.update();
            let world = app.world_mut();
            let mut bodies = world.query_filtered::<(Entity, &Mirrored), With<Body>>();
            if let Some((body, &Mirrored(Some(copy)))) = bodies.iter(world).next() {
                break (body, copy);
            }
            assert!(start.elapsed() < Duration::from_secs(60), "the copy never came");
        };
        let world = app.world();
        let bones = |it| &world.get::<SkinnedMesh>(it).unwrap().joints;
        assert_eq!(bones(copy), bones(body));
        assert_eq!(world.get::<RenderLayers>(copy), Some(&only_mirrored()));
        let triangles = |it| {
            let mesh = world.resource::<Assets<Mesh>>().get(&world.get::<Mesh3d>(it).unwrap().0);
            mesh.unwrap().indices().unwrap().len() / 3
        };
        assert!(triangles(copy) * 3 < triangles(body));

        let coat = world.resource::<Assets<StandardMaterial>>().reserve_handle();
        app.world_mut().entity_mut(body).insert(MeshMaterial3d(coat.clone()));
        app.update();
        assert_eq!(app.world().get::<Coat>(copy).unwrap().0, coat);
    }
}
