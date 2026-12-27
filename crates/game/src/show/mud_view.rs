//! What the player sees of the mud on the bike, and on the shoes of the driver and his clients.
//!
//! No mud costs a draw: the joined mesh of the bike shows its own mud, and a twin of a person takes
//! the place of their skinned mesh while there is mud on it. The twin follows whatever the first
//! material becomes, so other code changes that one and never the twin.

use benskin_sim::{bike_kind::BikeKind, dirt::Dirt, soil::Soil};
use bevy::{
    asset::{embedded_asset, embedded_path},
    camera::visibility::{RenderLayers, VisibilitySystems},
    math::Affine3A,
    mesh::{VertexAttributeValues, skinning::SkinnedMesh},
    pbr::{ExtendedMaterial, MaterialExtension},
    platform::collections::HashMap,
    prelude::*,
    render::render_resource::{AsBindGroup, ShaderType},
    shader::ShaderRef,
};

use crate::{
    bike::{self, Bike},
    bike_view::{BETWEEN_THE_AXLES, Driver},
    client::Client,
    on_foot::OnFoot,
    runaway::Runner,
    soil_look::look,
    soiled::{DriverShoes, Soiled},
    way_home::WalksHome,
    weather::Wetness,
    wet::embedded,
};

/// A material with mud on it.
pub(crate) type Muddy = ExtendedMaterial<StandardMaterial, Mud>;

/// `muddy.wesl` draws it.
#[derive(Asset, AsBindGroup, TypePath, Debug, Clone, Default)]
pub(crate) struct Mud {
    #[uniform(100)]
    show: Show,
}

#[derive(ShaderType, Debug, Clone, Copy, Default, PartialEq)]
struct Show {
    /// The colour of the soaked earth, then how much mud there is, from 0 to 1.
    soaked: Vec4,
    /// The colour of the same earth once it is dry, then how wet it is, from 0 to 1.
    dry: Vec4,
}

impl MaterialExtension for Mud {
    fn fragment_shader() -> ShaderRef {
        embedded(embedded_path!("muddy.wesl"))
    }
}

/// The mud and its wetness change in steps of this size, so that the graphics chip gets a new
/// material only now and then.
const STEP: f32 = 1.0 / 64.0;
/// The mud on a street this wet does not dry.
const STAYS_WET: f32 = 0.35;

/// Height of an axle above the ground, in metres.
const AXLE: f32 = 0.31;
/// How far the mud gets from an axle: all of it up to the first distance, and none after the other.
const FROM_A_WHEEL: (f32, f32) = (0.32, 0.62);
/// The same for the height above the ground, on the bike and on someone's legs.
const UP_THE_BIKE: (f32, f32) = (0.3, 1.05);
const UP_THE_LEGS: (f32, f32) = (0.13, 0.45);
/// Share of the mud that the low parts between the wheels get.
const BETWEEN_WHEELS: f32 = 0.75;

/// Whose mud a mesh shows.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Whose {
    Bike,
    Driver,
    /// A client, or someone who was one.
    Client(Entity),
}

/// A mesh that shows mud. The rest of its look follows this material.
#[derive(Component, Debug)]
pub(crate) struct Muddied {
    look: Handle<StandardMaterial>,
    whose: Whose,
}

/// The skinned mesh that a twin replaces.
#[derive(Component)]
struct Twinned {
    twin: Entity,
    mesh: AssetId<Mesh>,
    whose: Whose,
}

/// Shows the mud. The joined bike needs it.
pub struct MudViewPlugin;

impl Plugin for MudViewPlugin {
    fn build(&self, app: &mut App) {
        // A test has nothing to draw with.
        if app.world().contains_resource::<AssetServer>() {
            embedded_asset!(app, "muddy.wesl");
            app.add_plugins(MaterialPlugin::<Muddy>::default());
        } else {
            app.init_resource::<Assets<Muddy>>();
        }
        app.init_resource::<DriverShoes>().add_systems(
            PostUpdate,
            (dirty_the_shoes, paint)
                .chain()
                .before(VisibilitySystems::VisibilityPropagate)
                .run_if(resource_exists::<Assets<Mesh>>),
        );
    }
}

/// How much something shows from here to there, from 1 to 0.
fn fades((all, none): (f32, f32), at: f32) -> f32 {
    let share = ((at - all) / (none - all)).clamp(0.0, 1.0);
    1.0 - share * share * (3.0 - 2.0 * share)
}

/// How much of the mud reaches a place on the model of the bike, from 0 to 1.
fn on_the_bike(at: Vec3) -> f32 {
    let half = bike::WHEELBASE / 2.0;
    let rear = BETWEEN_THE_AXLES + half;
    // The rear wheel of the long bike is further back, where the others have nothing.
    let from_a_wheel = [BETWEEN_THE_AXLES - half, rear, rear + BikeKind::Giant.longer()]
        .map(|x| at.xy().distance(Vec2::new(x, AXLE)))
        .into_iter()
        .fold(f32::MAX, f32::min);
    fades(FROM_A_WHEEL, from_a_wheel).max(BETWEEN_WHEELS * fades(UP_THE_BIKE, at.y))
}

/// The same on a body whose feet are at the height 0.
fn on_a_body(at: Vec3) -> f32 {
    fades(UP_THE_LEGS, at.y)
}

/// Writes in each corner its place and how much of the mud reaches it: `muddy.wesl` reads both from
/// its colour. `place` says where the corner with this number is.
fn mark(mesh: &mut Mesh, place: impl Fn(usize, Vec3) -> Vec3, reaches: impl Fn(Vec3) -> f32) {
    let corners = mesh.attribute(Mesh::ATTRIBUTE_POSITION).and_then(|it| it.as_float3());
    let Some(corners) = corners else { return };
    let marks: Vec<[f32; 4]> = corners
        .iter()
        .enumerate()
        .map(|(number, &corner)| {
            let at = place(number, corner.into());
            at.extend(reaches(at)).into()
        })
        .collect();
    mesh.insert_attribute(Mesh::ATTRIBUTE_COLOR, marks);
}

/// Makes the joined parts of the bike ready for mud. `places` says where each part is on its model.
pub(crate) fn mark_the_bike(mesh: &mut Mesh, places: &[Affine3A]) {
    let joints = match mesh.attribute(Mesh::ATTRIBUTE_JOINT_INDEX) {
        Some(VertexAttributeValues::Uint16x4(joints)) => joints.clone(),
        _ => return,
    };
    let part = |number: usize| places.get(usize::from(joints.get(number)?[0]));
    let place = |number, at| part(number).map_or(at, |part| part.transform_point3(at));
    mark(mesh, place, on_the_bike);
}

/// What the joined parts of the bike show: this look, with the mud of the bike.
pub(crate) fn of_the_bike(
    look: &Handle<StandardMaterial>,
    looks: &Assets<StandardMaterial>,
    paints: &mut Assets<Muddy>,
) -> impl Bundle + use<> {
    let base = looks.get(look).cloned().unwrap_or_default();
    let paint = paints.add(Muddy { base, extension: Mud::default() });
    (Muddied { look: look.clone(), whose: Whose::Bike }, MeshMaterial3d(paint))
}

/// Whether the bike has mud that can be seen.
pub(crate) fn is_dirty(dirt: &Dirt) -> bool {
    dirt.is_seen()
}

/// The colours and the shares that the shader reads.
fn show(dirt: &Dirt, wetness: f32) -> Show {
    let in_steps = |share: f32| (share / STEP).round() * STEP;
    let mixed = |of: fn(Soil) -> Vec4| -> Vec3 {
        dirt.mix().map(|(soil, share)| of(soil).truncate() * share).sum()
    };
    let wet = in_steps((wetness / STAYS_WET).clamp(0.0, 1.0));
    // A thin layer is a little lighter than the deep mud of the street.
    let soaked = mixed(|soil| look(soil).mud.lerp(look(soil).firm, 0.12));
    Show {
        soaked: soaked.extend(in_steps(dirt.amount())),
        dry: mixed(|soil| look(soil).loose.lerp(look(soil).firm, 0.45)).extend(wet),
    }
}

type Riders<'w, 's> = (
    Query<'w, 's, Entity, Or<(With<Driver>, With<OnFoot>)>>,
    Query<'w, 's, (Entity, &'static Soiled), Or<(With<Client>, With<WalksHome>, With<Runner>)>>,
);
type Body = (
    &'static Mesh3d,
    &'static MeshMaterial3d<StandardMaterial>,
    &'static SkinnedMesh,
    Option<&'static Twinned>,
);

/// Gives everyone with mud on their shoes a twin that shows it, and takes it away once they are clean.
fn dirty_the_shoes(
    mut commands: Commands,
    driver: Res<DriverShoes>,
    (drivers, clients): Riders,
    (children, bodies): (Query<&Children>, Query<Body>),
    looks: Res<Assets<StandardMaterial>>,
    (mut meshes, mut paints): (ResMut<Assets<Mesh>>, ResMut<Assets<Muddy>>),
    mut marked: Local<HashMap<AssetId<Mesh>, Handle<Mesh>>>,
) {
    let of_the_driver = drivers.iter().map(|it| (it, Whose::Driver, driver.0));
    let of_clients = clients.iter().map(|(it, soiled)| (it, Whose::Client(it), soiled.0));
    let mut someone = false;
    for (person, whose, dirt) in of_the_driver.chain(of_clients) {
        let is_dirty = is_dirty(&dirt);
        someone |= is_dirty;
        for part in children.iter_descendants(person) {
            let Ok((mesh, look, skin, twinned)) = bodies.get(part) else { continue };
            if let Some(now) = twinned {
                if is_dirty && now.mesh == mesh.id() && now.whose == whose {
                    continue;
                }
                commands.entity(now.twin).try_despawn();
                commands.entity(part).try_remove::<(Twinned, RenderLayers)>();
            }
            // Clean shoes need no twin.
            if !is_dirty {
                continue;
            }
            let copy = if let Some(known) = marked.get(&mesh.id()) {
                known.clone()
            } else {
                let Some(mut copy) = meshes.get(mesh).cloned() else { continue };
                mark(&mut copy, |_, at| at, on_a_body);
                let copy = meshes.add(copy);
                marked.insert(mesh.id(), copy.clone());
                copy
            };
            let Some(base) = looks.get(look).cloned() else { continue };
            let paint = paints.add(Muddy { base, extension: Mud::default() });
            let twin = commands.spawn((
                Name::new("Muddy shoes"),
                Muddied { look: look.0.clone(), whose },
                Mesh3d(copy),
                MeshMaterial3d(paint),
                skin.clone(),
                ChildOf(part),
            ));
            let twinned = Twinned { twin: twin.id(), mesh: mesh.id(), whose };
            commands.entity(part).try_insert((twinned, RenderLayers::none()));
        }
    }
    if !someone {
        marked.clear();
    }
}

/// Keeps the look of each muddy thing up to date.
fn paint(
    wetness: Option<Res<Wetness>>,
    driver: Res<DriverShoes>,
    (bikes, soiled): (Query<&Soiled, With<Bike>>, Query<&Soiled>),
    originals: Query<&MeshMaterial3d<StandardMaterial>>,
    looks: Res<Assets<StandardMaterial>>,
    mut paints: ResMut<Assets<Muddy>>,
    muddied: Query<(&Muddied, &MeshMaterial3d<Muddy>, Option<&ChildOf>)>,
) {
    let wetness = wetness.map_or(0.0, |wetness| wetness.0);
    for (muddied, paint, original) in &muddied {
        let dirt = match muddied.whose {
            Whose::Bike => bikes.iter().next().map(|soiled| soiled.0),
            Whose::Driver => Some(driver.0),
            Whose::Client(client) => soiled.get(client).ok().map(|soiled| soiled.0),
        };
        let Some(dirt) = dirt else { continue };
        // Someone else may give a person another material at any time.
        let look = original.and_then(|it| originals.get(it.parent()).ok());
        let look = looks.get(look.map_or(&muddied.look, |look| &look.0));
        let (Some(look), Some(now)) = (look, paints.get(&paint.0)) else { continue };
        let show = show(&dirt, wetness);
        if now.extension.show == show && looks_like(&now.base, look) {
            continue;
        }
        let base = look.clone();
        if let Some(mut paint) = paints.get_mut(&paint.0) {
            *paint = Muddy { base, extension: Mud { show } };
        }
    }
}

/// Whether two materials have the same of everything that changes during a ride.
fn looks_like(one: &StandardMaterial, other: &StandardMaterial) -> bool {
    let of = |it: &StandardMaterial| {
        (it.base_color, it.perceptual_roughness, it.metallic, it.reflectance, it.emissive)
    };
    one.base_color_texture == other.base_color_texture && of(one) == of(other)
}

#[cfg(test)]
mod tests;
