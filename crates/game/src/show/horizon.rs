//! The mountains behind the towns, and the wooded hills between them and the edge of a map.
//!
//! One mesh shows them all. They are kilometres away, further than the camera sees, so each corner
//! stands in its true direction on a shell just inside the sky, and the shell follows the player.
//! That is how it looks from the middle of the map: one kilometre of riding hardly turns a mountain.

use benskin_sim::{quality::Level, region::Region};
use bevy::{
    asset::{embedded_asset, embedded_path},
    camera::visibility::NoFrustumCulling,
    light::{NotShadowCaster, NotShadowReceiver},
    mesh::MeshVertexBufferLayoutRef,
    pbr::{MaterialPipeline, MaterialPipelineKey},
    prelude::*,
    render::render_resource::{
        AsBindGroup, RenderPipelineDescriptor, ShaderType, SpecializedMeshPipelineError,
    },
    shader::ShaderRef,
};

use crate::{
    daylight::Daylight,
    ground::{Shape, Town},
    mirror::Eye,
    quality::{self, QualityChoice},
    sky::{Air, StreetLight},
    travel::{MakesAhead, MapStage, OfAMap, OnEachMap, Stays, ThisMap},
    weather::Day,
    wet::embedded,
};

mod land;

/// How far one sees through the air, in kilometres: there, about two thirds of a colour is gone. On a dry
/// day, and in the heaviest rain.
const CLEAR_FOR: (f32, f32) = (10.0, 1.3);
/// The same in the thickest fog of the morning, which hides every mountain.
const IN_THE_FOG: f32 = 0.25;

/// The mountains around one map.
#[derive(Component, Debug, Clone, Copy, PartialEq)]
#[require(Stays)]
pub(crate) struct Horizon {
    region: Region,
    is_light: bool,
}

/// How the light falls on them. `horizon.wesl` says what each number is.
#[derive(Asset, AsBindGroup, TypePath, Debug, Clone, Default)]
pub(crate) struct Slopes {
    #[uniform(0)]
    look: Look,
}

#[derive(ShaderType, Debug, Clone, Copy, Default, PartialEq)]
struct Look {
    sun: Vec4,
    to_the_sun: Vec4,
    sky: Vec4,
    air: Vec4,
    high_air: Vec4,
}

impl Material for Slopes {
    fn vertex_shader() -> ShaderRef {
        embedded(embedded_path!("horizon/horizon.wesl"))
    }

    fn fragment_shader() -> ShaderRef {
        embedded(embedded_path!("horizon/horizon.wesl"))
    }

    fn enable_prepass() -> bool {
        false
    }

    fn enable_shadows() -> bool {
        false
    }

    fn specialize(
        _pipeline: &MaterialPipeline,
        descriptor: &mut RenderPipelineDescriptor,
        layout: &MeshVertexBufferLayoutRef,
        _key: MaterialPipelineKey<Self>,
    ) -> Result<(), SpecializedMeshPipelineError> {
        let corners = layout.0.get_layout(&[
            Mesh::ATTRIBUTE_POSITION.at_shader_location(0),
            Mesh::ATTRIBUTE_NORMAL.at_shader_location(1),
            land::ATTRIBUTE_PLACE.at_shader_location(2),
        ])?;
        descriptor.vertex.buffers = vec![corners];
        Ok(())
    }
}

/// Draws the horizon of each map that has one.
pub(crate) struct HorizonPlugin;

impl Plugin for HorizonPlugin {
    fn build(&self, app: &mut App) {
        // A test has nothing to draw with.
        if app.world().contains_resource::<AssetServer>() {
            embedded_asset!(app, "horizon/horizon.wesl");
            app.add_plugins(MaterialPlugin::<Slopes>::default());
        } else {
            app.init_resource::<Assets<Slopes>>();
        }
        app.makes_ahead::<Raised>()
            .on_each_map(MapStage::After, || raise)
            .add_systems(Update, raise);
    }
}

/// The meshes of the horizon of a map: for a light level, and for the others.
struct Raised(Option<[Mesh; 2]>);

impl OfAMap for Raised {
    fn of(town: &Town, _: &Shape) -> Self {
        let region = town.0.region;
        let mesh = |eye: (f32, f32), is_light| land::mesh(eye.into(), region, is_light);
        Self(region.lies_at().map(|eye| [mesh(eye, false), mesh(eye, true)]))
    }
}

/// Another map has another horizon, and a light level has fewer triangles.
fn raise(
    mut commands: Commands,
    map: Option<ThisMap>,
    tier: Option<Res<QualityChoice>>,
    old: Query<(Entity, &Horizon)>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<Slopes>>,
) {
    let Some(map) = map else { return };
    let wanted =
        Horizon { region: map.town.0.region, is_light: quality::now(tier) < Level::Medium };
    let middle = wanted.region.lies_at();
    if old.iter().any(|(_, it)| *it == wanted) || (middle.is_none() && old.is_empty()) {
        return;
    }
    for (entity, _) in &old {
        commands.entity(entity).despawn();
    }
    let Some(middle) = middle else { return };
    let ready = map.ready_part().and_then(|Raised(meshes)| meshes);
    let mesh = ready.map_or_else(
        || land::mesh(middle.into(), wanted.region, wanted.is_light),
        |[full, light]| if wanted.is_light { light } else { full },
    );
    commands.spawn((
        Name::new("Horizon"),
        wanted,
        Mesh3d(meshes.add(mesh)),
        MeshMaterial3d(materials.add(Slopes::default())),
        NotShadowCaster,
        NotShadowReceiver,
        NoFrustumCulling,
    ));
}

/// The horizon follows the player, and shows the hour and the weather.
pub(crate) fn color(
    (light, air, day): (Res<StreetLight>, Res<Air>, Res<Day>),
    camera: Single<&Transform, (Eye, Without<Horizon>)>,
    mut materials: ResMut<Assets<Slopes>>,
    mut horizons: Query<(&MeshMaterial3d<Slopes>, &mut Transform, &Horizon)>,
) {
    for (material, mut place, horizon) in &mut horizons {
        place.translation = camera.translation;
        // A town on a slope takes the eye up with it. A level one does not.
        let is_level = horizon.region.lies_on(0.0, 0.0) == 0.0;
        if is_level {
            place.translation.y = 0.0;
        }
        let mut look = Look::of(&Daylight::at(day.hour()), &light, &air);
        look.sky.w = if is_level { 0.0 } else { 1.0 };
        if materials.get(&material.0).is_some_and(|it| it.look != look)
            && let Some(mut slopes) = materials.get_mut(&material.0)
        {
            slopes.look = look;
        }
    }
}

impl Look {
    fn of(hour: &Daylight, light: &StreetLight, air: &Air) -> Self {
        let sun = hour.sun.to_vec3() * hour.sunlight * air.through(hour);
        let sky = hour.glow.to_vec3() * hour.skylight * air.sky_light;
        let (dry, wet) = CLEAR_FOR;
        let clear_for = dry + (wet - dry) * air.rain().max(0.6 * air.storm);
        // A little fog already hides what is kilometres away.
        let clear_for = clear_for * (IN_THE_FOG / clear_for).powf(air.fog.sqrt());
        // What lies between the eye and a slope has the colour of the sky behind it.
        let high = light.horizon.to_vec3().lerp(light.sky.to_vec3(), 0.8 * (1.0 - air.fog));
        Self {
            sun: sun.extend(0.0),
            to_the_sun: hour.to_the_sun.extend(0.0),
            sky: sky.extend(0.0),
            air: light.horizon.to_vec3().extend(clear_for),
            high_air: high.extend(0.0),
        }
    }
}
