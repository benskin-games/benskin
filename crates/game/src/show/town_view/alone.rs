//! A thing of the street that stands or hangs on its own, and not at a stall: a basket on a head, the
//! pot of a yard, the chair of a guard. It is the whole model near the player, and its light copy from
//! further away.

use benskin_sim::quality::Level;
use bevy::{camera::visibility::VisibilityRange, gltf::GltfAssetLabel, prelude::*};

use super::{
    OUT_OF_SIGHT, fade, food,
    light_copies::{is_food, light_copy},
    pictures::Pictures,
};
use crate::quality::{self, QualityChoice};

/// Shows the model with this name here. It needs `TownViewPlugin`.
#[derive(Component, Debug, Clone, Copy, PartialEq)]
#[require(Transform, Visibility)]
pub(crate) struct Alone(pub(crate) &'static str);

/// Up to how far the whole model shows, in metres. The light levels show only the light copy.
fn whole_up_to(level: Level) -> Option<f32> {
    match level {
        Level::Least | Level::Light => None,
        Level::Medium => Some(5.0),
        Level::Strong | Level::Full => Some(20.0),
    }
}

/// The files that show this model on this level, and from how far to how far each one does.
fn copies(model: &'static str, level: Level) -> Vec<(&'static str, VisibilityRange)> {
    let gone = OUT_OF_SIGHT..OUT_OF_SIGHT;
    let shown =
        |start_margin, end_margin| VisibilityRange { start_margin, end_margin, use_aabb: false };
    let Some(light) = light_copy(model) else { return vec![(model, shown(0.0..0.0, gone))] };
    match whole_up_to(level) {
        None => vec![(light, shown(0.0..0.0, gone))],
        Some(near) => {
            vec![(model, shown(0.0..0.0, fade(near))), (light, shown(fade(near), gone))]
        }
    }
}

pub(super) fn show(
    mut commands: Commands,
    assets: Res<AssetServer>,
    choice: Option<Res<QualityChoice>>,
    mut pictures: ResMut<Pictures>,
    images: Res<Assets<Image>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    new: Query<(Entity, &Alone), Added<Alone>>,
) {
    let level = quality::now(choice);
    for (thing, &Alone(model)) in &new {
        // A light copy has no picture of its own: it wears the one of the whole model.
        let paint = if is_food(model) {
            materials.add(food::skin(pictures.paint(food::PICTURE, &images)))
        } else {
            assets.load(format!("models/{model}.glb#Material0/std"))
        };
        for (file, range) in copies(model, level) {
            let label = GltfAssetLabel::Primitive { mesh: 0, primitive: 0 };
            commands.entity(thing).with_child((
                Mesh3d(assets.load(label.from_asset(format!("models/{file}.glb")))),
                MeshMaterial3d(paint.clone()),
                range,
            ));
        }
    }
}

#[cfg(test)]
mod tests {
    use std::time::{Duration, Instant};

    use benskin_sim::quality::{Platform, Quality};
    use bevy::{
        asset::RenderAssetUsages,
        log::LogPlugin,
        render::{RenderPlugin, settings::WgpuSettings},
        winit::WinitPlugin,
    };

    use super::{
        super::files::{are_settled, is_also_drawn, open},
        *,
    };
    use crate::town_look::Look;

    /// Everything that the game shows on its own.
    const ALL: [&str; 7] = [
        "prop-basket-peppers",
        "prop-basket-tomatoes",
        "prop-chair-white",
        "prop-cooking-fire",
        "prop-cooking-pot",
        "prop-crate-mangoes",
        "prop-crate-oranges",
    ];

    #[test]
    fn a_thing_on_its_own_has_its_colours_and_is_light_on_a_phone() {
        let mut app = App::new();
        let no_graphics = WgpuSettings { backends: None, ..default() };
        app.add_plugins(
            DefaultPlugins
                .set(RenderPlugin { render_creation: no_graphics.into(), ..default() })
                .disable::<WinitPlugin>()
                .disable::<LogPlugin>(),
        )
        .init_resource::<Pictures>()
        .insert_resource(QualityChoice { tier: Quality::Low, platform: Platform::Phone })
        .add_systems(Update, show);
        app.finish();
        app.cleanup();
        let things = ALL.map(|model| app.world_mut().spawn(Alone(model)).id());
        app.update();
        let start = Instant::now();
        for (thing, model) in things.into_iter().zip(ALL) {
            let world = app.world();
            let copies = world.get::<Children>(thing).unwrap();
            assert_eq!(copies.len(), 1, "{model}");
            let shape = world.get::<Mesh3d>(copies[0]).unwrap().0.clone();
            let paint = world.get::<MeshMaterial3d<StandardMaterial>>(copies[0]).unwrap().0.clone();
            loop {
                let world = app.world();
                let mesh = world.resource::<Assets<Mesh>>().get(&shape);
                let paint = world.resource::<Assets<StandardMaterial>>().get(&paint);
                if let (Some(mesh), Some(paint)) = (mesh, paint) {
                    assert!(mesh.triangles().unwrap().count() <= 1_350, "{model}");
                    assert!(paint.base_color_texture.is_some(), "{model} has no colours");
                    break;
                }
                assert!(start.elapsed() < Duration::from_secs(60), "{model} never loads");
                std::thread::sleep(Duration::from_millis(5));
                app.update();
            }
        }
    }

    #[test]
    fn a_thing_on_its_own_stays_when_the_town_loads_the_same_file() {
        let mut app = App::new();
        let no_graphics = WgpuSettings { backends: None, ..default() };
        app.add_plugins(
            DefaultPlugins
                .set(RenderPlugin { render_creation: no_graphics.into(), ..default() })
                .disable::<WinitPlugin>()
                .disable::<LogPlugin>(),
        )
        .init_resource::<Pictures>()
        .insert_resource(QualityChoice { tier: Quality::High, platform: Platform::Computer })
        .add_systems(Update, show);
        app.finish();
        app.cleanup();
        for model in ALL {
            assert!(is_also_drawn(model), "{model} is not in the list of `files.rs`");
        }
        let crate_of_oranges = app.world_mut().spawn(Alone("prop-crate-oranges")).id();
        app.update();
        let copies = app.world().get::<Children>(crate_of_oranges).unwrap().to_vec();
        let shapes: Vec<_> =
            copies.iter().map(|&it| app.world().get::<Mesh3d>(it).unwrap().0.clone()).collect();
        let wait = |app: &mut App, is_done: &dyn Fn(&World) -> bool| {
            let start = Instant::now();
            while !is_done(app.world()) {
                assert!(start.elapsed() < Duration::from_secs(60), "the files never load");
                std::thread::sleep(Duration::from_millis(5));
                app.update();
            }
        };
        let are_there = |world: &World| {
            shapes.iter().all(|it| world.resource::<Assets<Mesh>>().get(it).is_some())
        };
        wait(&mut app, &are_there);
        // Later the town needs the same crate at a stall.
        let files = open(Look::Ware("prop-crate-oranges"), app.world().resource::<AssetServer>());
        wait(&mut app, &|world| are_settled(&files, world.resource::<AssetServer>()));
        app.update();
        for shape in &shapes {
            let shape = app.world().resource::<Assets<Mesh>>().get(shape).unwrap();
            assert!(shape.asset_usage.contains(RenderAssetUsages::RENDER_WORLD));
        }
    }

    #[test]
    fn one_copy_shows_at_every_distance() {
        for model in ALL {
            for level in Level::ALL {
                let copies = copies(model, level);
                assert_eq!(copies[0].1.start_margin, 0.0..0.0);
                assert_eq!(copies.last().unwrap().1.end_margin.end, OUT_OF_SIGHT);
                for pair in copies.windows(2) {
                    assert_eq!(pair[0].1.end_margin, pair[1].1.start_margin);
                }
            }
        }
    }
}
