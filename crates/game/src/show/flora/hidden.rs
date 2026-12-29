//! Saves the light on leaves that nobody sees.
//!
//! Where grass is high, about 25 blades lie behind each other in each pixel. The engine works out the
//! light for all of them, and then shows the nearest one. So on the best level of a computer, such plants
//! are drawn twice. The first time leaves only their shapes, which costs little. The second time gives the
//! light to what shows. `draw_order.rs` keeps all shapes before all light.

use bevy::{
    camera::visibility::{RenderLayers, VisibilityRange, VisibilitySystems},
    light::NotShadowCaster,
    prelude::*,
    render::render_resource::{ColorWrites, DepthBiasState, RenderPipelineDescriptor},
};

use super::leafy::{Leafy, PlantPaint, Wind};
use crate::{quality::QualityChoice, show::dull_light::Dull};
use benskin_sim::quality::{Level, Platform};

/// The shader leaves the light out for this word.
pub(crate) const SHAPES: &str = "SHAPES";

/// What a drawing of plants does.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
pub(crate) enum Draws {
    #[default]
    All,
    /// Only how near the plants are. They throw the shadow of the plants too.
    Shapes,
    /// Only the light, where these shapes are the nearest.
    Light,
}

/// What the shader of plants must know when it is made.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
pub(crate) struct Way {
    dull: Dull,
    draws: Draws,
}

impl From<&Wind> for Way {
    fn from(it: &Wind) -> Self {
        Self { dull: it.dull, draws: it.draws }
    }
}

impl Way {
    pub(super) fn tell(self, pipeline: &mut RenderPipelineDescriptor) {
        self.dull.tell(pipeline);
        // A shadow has no colour, and is the same for all of them.
        let Some(fragment) = &mut pipeline.fragment else { return };
        let Some(Some(color)) = fragment.targets.first_mut() else { return };
        match self.draws {
            Draws::All => {}
            Draws::Shapes => {
                color.write_mask = ColorWrites::empty();
                fragment.shader_defs.push(SHAPES.into());
            }
            Draws::Light => {
                if let Some(depth) = &mut pipeline.depth_stencil {
                    depth.depth_write_enabled = Some(false);
                    if std::env::var("BENSKIN_EQUAL").is_ok_and(|it| it == "1") {
                        depth.depth_compare =
                            Some(bevy::render::render_resource::CompareFunction::Equal);
                    } else {
                        depth.bias = DepthBiasState { constant: 2, ..depth.bias };
                    }
                }
            }
        }
    }
}

/// The two halves of the material of all leaves.
#[derive(Resource)]
struct Halves {
    shapes: Handle<Leafy>,
    light: Handle<Leafy>,
}

impl FromWorld for Halves {
    fn from_world(world: &mut World) -> Self {
        let mut leaves = world.resource_mut::<Assets<Leafy>>();
        Self { shapes: leaves.add(Leafy::default()), light: leaves.add(Leafy::default()) }
    }
}

/// Plants that lie behind each other many times. On the best level, the entity in it draws their light.
#[derive(Component, Default)]
pub(crate) struct Crowded(Option<Entity>);

pub(super) struct HiddenPlugin;

impl Plugin for HiddenPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Halves>().add_systems(Update, follow).add_systems(
            PostUpdate,
            // Shapes without their light are black, so both come in the same frame.
            split
                .before(TransformSystems::Propagate)
                .before(VisibilitySystems::VisibilityPropagate),
        );
    }
}

/// Whether these plants are drawn twice. A phone has no time for twice as many corners.
fn pays(choice: Option<&QualityChoice>) -> bool {
    if let Ok(word) = std::env::var("BENSKIN_TWICE") {
        return word == "1";
    }
    choice.is_some_and(|it| it.platform == Platform::Computer && it.level() == Level::Full)
}

/// Keeps both halves like the whole: the wind, the shade and what the player bends.
fn follow(
    mut changes: MessageReader<AssetEvent<Leafy>>,
    paint: Res<PlantPaint>,
    halves: Res<Halves>,
    choice: Option<Res<QualityChoice>>,
    mut was_on: Local<bool>,
    mut leaves: ResMut<Assets<Leafy>>,
) {
    let is_on = pays(choice.as_deref());
    let starts = is_on && !std::mem::replace(&mut *was_on, is_on);
    let changed = changes
        .read()
        .filter(|it| it.is_modified(&paint.leaves) || it.is_added(&paint.leaves))
        .count();
    if !starts && (!is_on || changed == 0) {
        return;
    }
    let Some(whole) = leaves.get(&paint.leaves).cloned() else { return };
    for (half, draws) in [(&halves.shapes, Draws::Shapes), (&halves.light, Draws::Light)] {
        if let Some(mut half) = leaves.get_mut(half) {
            *half = whole.clone();
            half.extension.draws = draws;
        }
    }
}

type Plants = (
    Entity,
    Ref<'static, Mesh3d>,
    &'static mut MeshMaterial3d<Leafy>,
    &'static mut Crowded,
    Option<&'static RenderLayers>,
    Option<&'static VisibilityRange>,
);

/// Gives each crowd of plants its second drawing, or takes it away with the level.
fn split(
    mut commands: Commands,
    (paint, halves): (Res<PlantPaint>, Res<Halves>),
    choice: Option<Res<QualityChoice>>,
    mut plants: Query<Plants>,
    mut bare: Query<&mut Crowded, Without<Mesh3d>>,
) {
    for light in bare.iter_mut().filter_map(|mut it| it.0.take()) {
        commands.entity(light).despawn();
    }
    let is_on = pays(choice.as_deref());
    let right = if is_on { &halves.shapes } else { &paint.leaves };
    for (entity, mesh, mut material, mut crowded, layers, range) in &mut plants {
        if material.0 == *right && !mesh.is_changed() {
            continue;
        }
        material.set_if_neq(MeshMaterial3d(right.clone()));
        if !is_on {
            if let Some(light) = crowded.0.take() {
                commands.entity(light).despawn();
            }
        } else if let Some(light) = crowded.0 {
            commands.entity(light).insert(Mesh3d(mesh.0.clone()));
        } else {
            let mut light = commands.spawn((
                Name::new("Light on plants"),
                Mesh3d(mesh.0.clone()),
                MeshMaterial3d(halves.light.clone()),
                NotShadowCaster,
                ChildOf(entity),
            ));
            if let Some(layers) = layers {
                light.insert(layers.clone());
            }
            if let Some(range) = range {
                light.insert(range.clone());
            }
            crowded.0 = Some(light.id());
        }
    }
}

#[cfg(test)]
mod tests {
    use benskin_sim::quality::Quality;

    use super::*;

    fn app() -> App {
        let mut app = App::new();
        app.add_plugins(AssetPlugin::default())
            .init_asset::<Leafy>()
            .init_asset::<Image>()
            .init_asset::<Mesh>()
            .init_asset::<super::super::leafy::Portrait>()
            .init_resource::<PlantPaint>()
            .add_plugins(HiddenPlugin);
        app
    }

    fn choose(app: &mut App, tier: Quality, platform: Platform) {
        app.insert_resource(QualityChoice { tier, platform });
        app.update();
        app.update();
    }

    fn draws(app: &App, entity: Entity) -> Draws {
        let world = app.world();
        let material = world.get::<MeshMaterial3d<Leafy>>(entity).unwrap();
        world.resource::<Assets<Leafy>>().get(&material.0).unwrap().extension.draws
    }

    #[test]
    fn only_the_best_level_of_a_computer_draws_shapes_and_light_apart() {
        let mut app = app();
        let leaves = app.world().resource::<PlantPaint>().leaves.clone();
        let plants = (Mesh3d(Handle::default()), MeshMaterial3d(leaves), Crowded::default());
        let grass = app.world_mut().spawn(plants).id();

        choose(&mut app, Quality::High, Platform::Computer);
        let light = app.world().get::<Children>(grass).unwrap()[0];
        assert_eq!([grass, light].map(|it| draws(&app, it)), [Draws::Shapes, Draws::Light]);
        assert!(app.world().get::<NotShadowCaster>(light).is_some());

        for (tier, platform) in
            [(Quality::Medium, Platform::Computer), (Quality::High, Platform::Phone)]
        {
            choose(&mut app, Quality::High, Platform::Computer);
            choose(&mut app, tier, platform);
            assert_eq!(draws(&app, grass), Draws::All);
            assert!(app.world().get::<Children>(grass).is_none());
        }
    }

    #[test]
    fn the_light_follows_the_wind_and_the_next_mesh() {
        let mut app = app();
        let leaves = app.world().resource::<PlantPaint>().leaves.clone();
        let mesh = |app: &App, it| app.world().get::<Mesh3d>(it).unwrap().0.id();
        let plants =
            (Mesh3d(Handle::default()), MeshMaterial3d(leaves.clone()), Crowded::default());
        let grass = app.world_mut().spawn(plants).id();
        choose(&mut app, Quality::High, Platform::Computer);

        let mut all = app.world_mut().resource_mut::<Assets<Leafy>>();
        all.get_mut(&leaves).unwrap().extension.shade.x = 0.75;
        let next = app.world().resource::<AssetServer>().add(Mesh::from(Cuboid::default()));
        app.world_mut().entity_mut(grass).insert((Mesh3d(next), MeshMaterial3d(leaves)));
        app.update();
        app.update();

        let light = app.world().get::<Children>(grass).unwrap()[0];
        assert_eq!(app.world().get::<Children>(grass).unwrap().len(), 1);
        assert_eq!(mesh(&app, light), mesh(&app, grass));
        for it in [grass, light] {
            let material = &app.world().get::<MeshMaterial3d<Leafy>>(it).unwrap().0;
            let all = app.world().resource::<Assets<Leafy>>();
            assert_eq!(all.get(material).unwrap().extension.shade.x, 0.75);
        }

        app.world_mut().entity_mut(grass).remove::<Mesh3d>();
        app.update();
        assert!(app.world().get_entity(light).is_err());
    }
}
