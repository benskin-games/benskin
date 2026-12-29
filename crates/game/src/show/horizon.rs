//! The mountains behind the towns, and the wooded hills between them and the edge of a map.
//!
//! One mesh shows each side of them. They are kilometres away, further than the camera sees, so each corner
//! stands in its true direction on a shell just inside the sky, and the shell follows the player.
//! That is how it looks from the middle of the map: one kilometre of riding hardly turns a mountain.

use benskin_sim::{quality::Level, region::Region};
use bevy::{
    asset::{embedded_asset, embedded_path},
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
    travel::Journey,
    travel::{MakesAhead, MapStage, OfAMap, OnEachMap, SkyTurn, Stays, ThisMap, rides_over},
    weather::Day,
    wet::embedded,
};

mod land;

/// How far one sees through the air, in kilometres: there, about two thirds of a colour is gone. On a dry
/// day, and in the heaviest rain.
const CLEAR_FOR: (f32, f32) = (10.0, 1.3);
/// The same in the thickest fog of the morning, which hides every mountain.
const IN_THE_FOG: f32 = 0.25;

/// One side of the mountains around one map, or all of them on a light level.
#[derive(Component, Debug, Clone, Copy, PartialEq)]
#[require(Stays)]
pub(crate) struct Horizon {
    region: Region,
    is_light: bool,
}

/// The mountains of one map take the place of the others while a rider goes on for so long, in seconds.
const COMES: f32 = 20.0;

/// How much of the mountains shows, from 0 to 1, and whether it gets less.
#[derive(Component, Debug, Clone, Copy)]
pub(crate) struct Fades {
    share: f32,
    goes: bool,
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
    /// The share of the pixels that show it, then 1 where the others show another horizon, then how much
    /// the haze before it hides.
    shown: Vec4,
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

/// The meshes of the horizon of a map: for a strong level, and for a light one.
struct Raised(Option<[Vec<Mesh>; 2]>);

impl OfAMap for Raised {
    fn of(town: &Town, _: &Shape) -> Self {
        let region = town.0.region;
        let sides = |eye: (f32, f32), is_light| land::meshes(eye.into(), region, is_light);
        Self(region.lies_at().map(|eye| [sides(eye, false), sides(eye, true)]))
    }
}

/// Another map has another horizon, and a light level has fewer triangles.
fn raise(
    mut commands: Commands,
    map: Option<ThisMap>,
    tier: Option<Res<QualityChoice>>,
    mut old: Query<(Entity, &Horizon, &mut Fades)>,
    journey: Option<Res<Journey>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<Slopes>>,
) {
    let Some(map) = map else { return };
    let wanted =
        Horizon { region: map.town.0.region, is_light: quality::now(tier) < Level::Medium };
    let middle = wanted.region.lies_at();
    let is_old = |fades: &Fades| !fades.goes;
    if old.iter().any(|(_, it, fades)| *it == wanted && is_old(fades))
        || (middle.is_none() && !old.iter().any(|(.., fades)| is_old(fades)))
    {
        return;
    }
    let little_by_little = rides_over(journey);
    for (entity, _, mut fades) in &mut old {
        if little_by_little {
            fades.goes = true;
        } else {
            commands.entity(entity).despawn();
        }
    }
    let Some(middle) = middle else { return };
    let ready = map.ready_part().and_then(|Raised(meshes)| meshes);
    let sides = ready.map_or_else(
        || land::meshes(middle.into(), wanted.region, wanted.is_light),
        |[full, light]| if wanted.is_light { light } else { full },
    );
    let slopes = materials.add(Slopes::default());
    for side in sides {
        commands.spawn((
            Name::new("Horizon"),
            wanted,
            Fades { share: if little_by_little { 0.0 } else { 1.0 }, goes: false },
            Mesh3d(meshes.add(side)),
            MeshMaterial3d(slopes.clone()),
            NotShadowCaster,
            NotShadowReceiver,
        ));
    }
}

/// How each horizon looks.
type Looks = (
    Entity,
    &'static MeshMaterial3d<Slopes>,
    &'static mut Transform,
    &'static Horizon,
    &'static mut Fades,
);

/// The horizon follows the player, and shows the hour and the weather.
pub(crate) fn color(
    (mut commands, time): (Commands, Res<Time>),
    (light, air, day, turn): (Res<StreetLight>, Res<Air>, Res<Day>, Option<Res<SkyTurn>>),
    camera: Single<&Transform, (Eye, Without<Horizon>)>,
    mut materials: ResMut<Assets<Slopes>>,
    mut horizons: Query<Looks>,
) {
    let turn = turn.map_or(Quat::IDENTITY, |it| it.turn());
    for (entity, material, mut place, horizon, mut fades) in &mut horizons {
        let step = time.delta_secs() / COMES;
        if fades.goes {
            fades.share -= step;
            if fades.share <= 0.0 {
                commands.entity(entity).despawn();
                continue;
            }
        } else if fades.share < 1.0 {
            fades.share = (fades.share + step).min(1.0);
        }
        place.translation = camera.translation;
        // A town on a slope takes the eye up with it. A level one does not.
        let is_level = horizon.region.lies_on(0.0, 0.0) == 0.0;
        if is_level {
            place.translation.y = 0.0;
        }
        let mut look = Look::of(&Daylight::at(day.hour()), &light, &air);
        // The mountains of the last map keep their directions.
        let to_the_sun = place.rotation.inverse() * turn * look.to_the_sun.xyz();
        look.to_the_sun = to_the_sun.extend(0.0);
        look.shown = Vec4::new(fades.share, f32::from(u8::from(fades.goes)), air.closes(), 0.0);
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
            shown: Vec4::X,
        }
    }
}
