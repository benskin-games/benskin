//! Draws dry ground without the code for water, and keeps the wet one ready for the first rain.
//!
//! The chip keeps room in each pixel for all that a shader could do, and the ground covers half of the
//! picture. So `wet.wesl` makes two shaders: `@if(DRY)` knows no puddle, no ring of rain and no stream.
//! Making a shader takes a moment, and what wears it is not there until then. A few triangles
//! without any size wear the one that the ground does not need now, so nothing vanishes when the rain comes.

use bevy::{
    asset::RenderAssetUsages,
    camera::visibility::{NoFrustumCulling, VisibilityRange},
    light::NotShadowCaster,
    mesh::{Indices, PrimitiveTopology},
    prelude::*,
    render::{render_resource::RenderPipelineDescriptor, renderer::RenderDevice},
};

use crate::{
    mirror::not_mirrored,
    travel::Stays,
    view::Earth,
    wet::{Water, Wet},
};

/// Further than anybody sees, in metres.
const EVERYWHERE: f32 = 1.0e6;

/// Whether water can show on a ground. Its shader is another one then.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) struct Dry(bool);

impl Dry {
    /// Tells the shader, which has `@if(DRY)` where the two differ.
    pub(crate) fn tell(self, pipeline: &mut RenderPipelineDescriptor) {
        if self.0
            && let Some(fragment) = &mut pipeline.fragment
        {
            fragment.shader_defs.push("DRY".into());
        }
    }
}

impl From<&Water> for Dry {
    fn from(it: &Water) -> Self {
        Self(it.sheet.film <= 0.0 && it.sheet.rain <= 0.0)
    }
}

/// The material that is dry while the ground is wet, and wet while it is dry.
#[derive(Resource)]
struct Other(Handle<Wet>);

/// Keeps both shaders of the ground ready.
pub(crate) struct DryGroundPlugin;

impl Plugin for DryGroundPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, wear_the_other.run_if(resource_exists::<RenderDevice>))
            .add_systems(PostUpdate, keep_the_other_ready.run_if(resource_exists::<Other>));
    }
}

/// Triangles without any size, with all that the pieces of the ground have at their corners. The banks of
/// rivers have more there than the streets and the fields.
pub(crate) fn nothings() -> [Mesh; 2] {
    let street = Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::RENDER_WORLD)
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, vec![[0.0; 3]; 3])
        .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, vec![[0.0, 1.0, 0.0]; 3])
        .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, vec![[0.0; 2]; 3])
        .with_inserted_indices(Indices::U32(vec![0, 1, 2]));
    let bank = street
        .clone()
        .with_inserted_attribute(Mesh::ATTRIBUTE_UV_1, vec![[0.0; 2]; 3])
        .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, vec![[1.0; 4]; 3]);
    [street, bank]
}

fn wear_the_other(
    mut commands: Commands,
    earth: Res<Earth>,
    mut grounds: ResMut<Assets<Wet>>,
    mut meshes: ResMut<Assets<Mesh>>,
) {
    let Some(ground) = grounds.get(&earth.0).cloned() else { return };
    let other = grounds.add(ground);
    let always = (NoFrustumCulling, NotShadowCaster, Stays, not_mirrored());
    // Some pieces of the ground fade out with the distance. That is another shader too.
    let fades = VisibilityRange {
        start_margin: 0.0..0.0,
        end_margin: EVERYWHERE..2.0 * EVERYWHERE,
        use_aabb: false,
    };
    for nothing in nothings() {
        let look = (Mesh3d(meshes.add(nothing)), MeshMaterial3d(other.clone()));
        commands.spawn((Name::new("The other ground"), look.clone(), always.clone()));
        let far = (look, always.clone(), fades.clone());
        commands.spawn((Name::new("The other ground, far away"), far));
    }
    commands.insert_resource(Other(other));
}

fn keep_the_other_ready(earth: Res<Earth>, other: Res<Other>, mut grounds: ResMut<Assets<Wet>>) {
    let dry = |ground: Option<&Wet>| ground.map(|it| Dry::from(&it.extension));
    let now = dry(grounds.get(&earth.0));
    if now == dry(grounds.get(&other.0))
        && let Some(Dry(is_dry)) = now
        && let Some(mut spare) = grounds.get_mut(&other.0)
    {
        spare.extension.sheet.film = f32::from(u8::from(is_dry));
        spare.extension.sheet.rain = 0.0;
    }
}

#[cfg(test)]
mod tests {
    use bevy::ecs::system::RunSystemOnce;

    use super::*;

    #[test]
    fn one_of_the_two_grounds_is_always_wet_and_the_other_dry() {
        let mut world = World::new();
        world.init_resource::<Assets<Mesh>>();
        let mut grounds = Assets::<Wet>::default();
        let earth = grounds.add(Wet::default());
        world.insert_resource(grounds);
        world.insert_resource(Earth(earth.clone()));
        world.run_system_once(wear_the_other).unwrap();
        for film in [0.0, 0.02, 1.0, 0.0] {
            let mut grounds = world.resource_mut::<Assets<Wet>>();
            grounds.get_mut(&earth).unwrap().extension.sheet.film = film;
            world.run_system_once(keep_the_other_ready).unwrap();
            let grounds = world.resource::<Assets<Wet>>();
            let dry = |it: &Handle<Wet>| Dry::from(&grounds.get(it).unwrap().extension).0;
            assert_eq!(dry(&earth), film == 0.0);
            assert_eq!(dry(&world.resource::<Other>().0), film > 0.0);
        }
    }
}
