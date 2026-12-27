//! The soft dark patch on the ground under everything that stands on it. Without it, things float
//! whenever no sun casts a shadow: that is most of the time, and always on the lowest tier.

mod together;

use benskin_sim::bike_kind::BikeKind;
use bevy::{
    asset::{RenderAssetUsages, embedded_asset, embedded_path},
    light::{NotShadowCaster, NotShadowReceiver},
    mesh::{Indices, PrimitiveTopology, VertexAttributeValues},
    pbr::{ExtendedMaterial, MaterialExtension},
    prelude::*,
    render::render_resource::AsBindGroup,
    shader::ShaderRef,
};

use crate::{
    bike::{self, Bike, Fitted},
    hazard::GOAT_SIZE,
    moving::Pile,
    shade::Tree,
    walking::Model,
    wet::embedded,
};

pub(crate) use together::Lying;

/// How dark a place is that sees nothing of the sky, from 0 to 1.
const DARKEST: f32 = 0.62;
/// A patch lies this far above the ground, in metres: the real ground is never quite level.
const ABOVE: f32 = 0.03;
/// The chip draws a patch as if it were closer than the ground.
const CLOSER: f32 = 40.0;
/// How far a patch reaches out from under a thing, in metres.
const OUT: f32 = 1.2;
/// The most cells along each side of a patch. Each cell has two triangles.
const CELLS: f32 = 11.0;
/// Weaker than this, nobody sees it.
const FAINT: f32 = 0.03;
/// Half the size of the patch under someone's things, in metres.
const UNDER_A_PILE: Vec2 = Vec2::new(0.5, 0.42);
/// The patch of what moves shows up to this far, in metres.
const MOVING_SHOWS: f32 = 70.0;
/// The rings of a round patch, as shares of its radius, and how dark each one is.
const RINGS: [(f32, f32); 3] = [(0.45, 0.8), (0.75, 0.3), (1.0, 0.0)];
const SIDES: u16 = 12;
/// The patch of a vehicle is as dark as this many patches on top of each other: asphalt is dark, and
/// nearly no light comes under a low floor. With less, a car seems to float.
const UNDER_A_VEHICLE: f32 = 4.5;

type Paint = ExtendedMaterial<StandardMaterial, Fading>;

/// Lets a patch fade out with the distance.
#[derive(Asset, AsBindGroup, TypePath, Debug, Clone, Default)]
struct Fading {}

impl MaterialExtension for Fading {
    fn vertex_shader() -> ShaderRef {
        embedded(embedded_path!("patch.wesl"))
    }

    fn enable_prepass() -> bool {
        false
    }

    fn enable_shadows() -> bool {
        false
    }
}

/// The round patch of whatever moves, and the material of every patch.
#[derive(Resource)]
struct Patches {
    round: Handle<Mesh>,
    material: Handle<Paint>,
}

/// Puts a patch under the bike, the people and the animals.
pub(crate) struct PatchPlugin;

impl Plugin for PatchPlugin {
    fn build(&self, app: &mut App) {
        // A test has nothing to draw with.
        if app.world().contains_resource::<AssetServer>() {
            embedded_asset!(app, "patch.wesl");
            app.add_plugins(MaterialPlugin::<Paint>::default());
        } else {
            app.init_resource::<Assets<Paint>>();
        }
        app.add_plugins(together::plugin)
            .add_systems(Startup, prepare)
            .add_systems(Update, (stretch, lay_them).chain().run_if(resource_exists::<Patches>));
    }
}

fn prepare(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<Paint>>,
) {
    let base = StandardMaterial {
        unlit: true,
        alpha_mode: AlphaMode::Blend,
        depth_bias: CLOSER,
        ..default()
    };
    commands.insert_resource(Patches {
        round: meshes.add(round_patch()),
        material: materials.add(Paint { base, extension: Fading {} }),
    });
}

/// A patch as large as a circle of 1 metre, darkest in its middle.
fn round_patch() -> Mesh {
    let mut corners = vec![([0.0; 3], 1.0)];
    let mut order = Vec::new();
    for (ring, (radius, dark)) in (0u16..).zip(RINGS) {
        for side in 0..SIDES {
            let turn = f32::from(side) / f32::from(SIDES) * std::f32::consts::TAU;
            corners.push(([radius * turn.cos(), 0.0, radius * turn.sin()], dark));
            let next = (side + 1) % SIDES;
            let at = |ring: u16, side: u16| u32::from(1 + ring * SIDES + side);
            if ring == 0 {
                order.extend([0, at(0, next), at(0, side)]);
            } else {
                let (one, other) = (at(ring - 1, side), at(ring - 1, next));
                let (out, beside) = (at(ring, side), at(ring, next));
                order.extend([one, other, out, other, beside, out]);
            }
        }
    }
    mesh(corners, order)
}

/// The patch that a thing with these triangles leaves on the ground around its origin, or nothing
/// when it is too small.
pub(crate) fn patch_under(tree: &Tree) -> Option<Mesh> {
    let (low, high) = tree.bounds()?;
    let (low, size) = (low.xz() - OUT, (high - low).xz() + 2.0 * OUT);
    let cell = (size.max_element() / CELLS).max(0.3);
    let count = (size / cell).ceil().as_uvec2();
    let mut corners = Vec::new();
    for (z, x) in (0..=count.y).flat_map(|z| (0..=count.x).map(move |x| (z, x))) {
        let at = low + UVec2::new(x, z).as_vec2() * cell;
        let at = Vec3::new(at.x, 0.0, at.y);
        let is_edge = x == 0 || z == 0 || x == count.x || z == count.y;
        // Under a floor, no ray gets out: the patch ends in the dark there, and nobody sees it.
        let dark = if is_edge { 0.0 } else { 1.0 - tree.light_at(at, Vec3::Y) };
        corners.push((at.to_array(), dark));
    }
    let wide = count.x + 1;
    let mut order = Vec::new();
    for (z, x) in (0..count.y).flat_map(|z| (0..count.x).map(move |x| (z, x))) {
        let a = z * wide + x;
        let (b, c, d) = (a + 1, a + wide, a + wide + 1);
        if [a, b, c, d].iter().any(|&it| corners[it as usize].1 > FAINT) {
            order.extend([a, c, b, b, c, d]);
        }
    }
    (!order.is_empty()).then(|| {
        let mut patch = mesh(corners, order);
        // The chip only gets the mesh of all patches together.
        patch.asset_usage = RenderAssetUsages::MAIN_WORLD;
        patch
    })
}

/// The same patch, as dark as a vehicle needs it.
pub(crate) fn under_a_vehicle(mut patch: Mesh) -> Mesh {
    if let Some(VertexAttributeValues::Float32x4(colors)) =
        patch.attribute_mut(Mesh::ATTRIBUTE_COLOR)
    {
        for [.., dark] in colors {
            *dark = 1.0 - (1.0 - *dark).powf(UNDER_A_VEHICLE);
        }
    }
    patch
}

/// Black, and more or less of it at each corner.
fn mesh(corners: Vec<([f32; 3], f32)>, order: Vec<u32>) -> Mesh {
    let colors: Vec<_> = corners.iter().map(|it| [0.0, 0.0, 0.0, DARKEST * it.1]).collect();
    let normals = vec![[0.0, 1.0, 0.0]; corners.len()];
    let corners: Vec<_> = corners.into_iter().map(|it| it.0).collect();
    Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::default())
        .with_inserted_indices(Indices::U32(order))
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, corners)
        .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, normals)
        .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, colors)
}

/// How a patch is drawn, whatever its shape.
fn look(mesh: Handle<Mesh>, patches: &Patches) -> impl Bundle + use<> {
    let material = MeshMaterial3d(patches.material.clone());
    (Mesh3d(mesh), material, NotShadowCaster, NotShadowReceiver)
}

/// The patch of whatever stands `above` its origin.
pub(crate) fn raised() -> Transform {
    Transform::from_xyz(0.0, ABOVE, 0.0)
}

/// Half the width and half the length of the patch under a model, in metres.
fn half_size(model: Model) -> Option<Vec2> {
    Some(match model {
        Model::Zebu => Vec2::new(0.65, 1.3),
        Model::Goat => GOAT_SIZE.xz() * 0.8,
        Model::Hen => Vec2::splat(0.22),
        Model::Handcart => Vec2::new(0.8, 1.3),
        // They roll or bounce: their own turn would turn the patch.
        Model::Football | Model::Tyre => return None,
        _ => Vec2::splat(0.5),
    })
}

/// What has its patch, or needs none.
#[derive(Component)]
pub(crate) struct HasPatch;

/// Drawn, and new. The bike of another rider can wait some frames before it is drawn, and a patch
/// under something that is not drawn would never show.
type IsNew = (With<InheritedVisibility>, Without<HasPatch>);

fn lay_them(
    mut commands: Commands,
    patches: Res<Patches>,
    models: Query<(Entity, &Model), IsNew>,
    bikes: Query<(Entity, &Fitted), (With<Bike>, IsNew)>,
    piles: Query<(Entity, &Pile), IsNew>,
) {
    let round = |half: Vec2| {
        let place = raised().with_scale(Vec3::new(half.x, 1.0, half.y));
        let patch = Lying { mesh: patches.round.clone(), reach: MOVING_SHOWS, moves: true };
        (Name::new("Patch"), patch, place)
    };
    // Someone else may take a new thing away in this very step. Then it needs no patch.
    let mut lay = |under: Entity, patch: Option<_>| {
        commands.entity(under).queue_silenced(move |mut it: EntityWorldMut| {
            it.insert(HasPatch);
            if let Some(patch) = patch {
                it.with_child(patch);
            }
        });
    };
    for (entity, &model) in &models {
        // Some models look along `x` in their file.
        let along_x = matches!(model, Model::Handcart);
        let half = half_size(model).map(|half| if along_x { half.yx() } else { half });
        lay(entity, half.map(round));
    }
    for (entity, pile) in &piles {
        // An animal has its own.
        let is_alive = pile.0.iter().any(|piece| piece.is_alive());
        lay(entity, (!is_alive).then(|| round(UNDER_A_PILE)));
    }
    for (bike, fitted) in &bikes {
        let (name, patch, _) = round(Vec2::ONE);
        lay(bike, Some((name, patch, under(fitted.0.rides()))));
    }
}

/// Where the patch of the player's bike lies, and how large it is.
fn under(kind: BikeKind) -> Transform {
    let half = bike::SIZE.z * 0.62 + kind.longer() / 2.0;
    let wide = if kind.balances() { 0.55 } else { kind.width() * 0.62 };
    let mut place = raised().with_scale(Vec3::new(wide, 1.0, half));
    place.translation += Vec3::new(0.0, -bike::SIZE.y / 2.0, kind.longer() / 2.0);
    place
}

type OtherBike = (With<Bike>, With<HasPatch>, Changed<Fitted>);

/// Another bike of the player can be longer.
fn stretch(
    bikes: Query<(&Fitted, &Children), OtherBike>,
    mut patches: Query<&mut Transform, With<Lying>>,
) {
    for (fitted, children) in &bikes {
        for &child in children {
            if let Ok(mut patch) = patches.get_mut(child) {
                patch.set_if_neq(under(fitted.0.rides()));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn darkness(mesh: &Mesh) -> Vec<(Vec3, f32)> {
        let corners = mesh.attribute(Mesh::ATTRIBUTE_POSITION).unwrap().as_float3().unwrap();
        let Some(VertexAttributeValues::Float32x4(colors)) = mesh.attribute(Mesh::ATTRIBUTE_COLOR)
        else {
            return Vec::new();
        };
        corners.iter().zip(colors).map(|(at, color)| (Vec3::from(*at), color[3])).collect()
    }

    #[test]
    fn a_patch_is_dark_under_a_table_and_fades_out_around_it() {
        let top = Mesh::from(Cuboid::new(2.0, 0.05, 1.0)).translated_by(Vec3::Y * 0.6);
        let triangles = top.triangles().unwrap().map(|it| it.vertices).collect();
        let patch = patch_under(&Tree::new(triangles)).unwrap();
        let dark = darkness(&patch);
        let under = dark.iter().filter(|(at, _)| at.x.abs() < 0.6 && at.z.abs() < 0.3);
        assert!(under.clone().count() > 0 && under.clone().all(|(_, dark)| *dark > 0.1));
        let edge = dark.iter().map(|it| it.0.x).fold(f32::MIN, f32::max);
        assert!(dark.iter().filter(|(at, _)| at.x == edge).all(|(_, dark)| *dark == 0.0));
    }

    #[test]
    fn a_vehicle_leaves_a_darker_patch_that_still_ends_in_nothing() {
        let (plain, dark) = (darkness(&round_patch()), darkness(&under_a_vehicle(round_patch())));
        assert!(dark[0].1 > plain[0].1 + 0.2);
        assert!(plain.iter().zip(&dark).all(|(one, other)| one.1 > 0.0 || other.1 == 0.0));
    }

    #[test]
    fn a_parasol_high_above_the_ground_leaves_little_and_nothing_leaves_none() {
        assert!(patch_under(&Tree::new(Vec::new())).is_none());
        let high = Mesh::from(Cuboid::new(2.0, 0.05, 2.0)).translated_by(Vec3::Y * 3.0);
        let triangles = high.triangles().unwrap().map(|it| it.vertices).collect();
        assert!(patch_under(&Tree::new(triangles)).is_none());
    }

    #[test]
    fn an_animal_gets_one_patch_once_it_is_drawn() {
        let mut app = App::new();
        app.init_resource::<Assets<Mesh>>().init_resource::<Assets<Paint>>();
        app.add_systems(Startup, prepare).add_systems(Update, lay_them);
        let zebu = app.world_mut().spawn(Model::Zebu).id();
        app.world_mut().entity_mut(zebu).remove::<(Visibility, InheritedVisibility)>();
        app.update();
        assert!(app.world().get::<Children>(zebu).is_none());
        app.world_mut().entity_mut(zebu).insert(Visibility::default());
        app.update();
        app.update();
        assert_eq!(app.world().get::<Children>(zebu).map(|it| it.len()), Some(1));
    }

    #[test]
    fn someone_who_leaves_as_soon_as_he_is_drawn_does_not_stop_the_game() {
        let mut app = App::new();
        app.init_resource::<Assets<Mesh>>().init_resource::<Assets<Paint>>();
        let leave = |mut commands: Commands, all: Query<Entity, With<Model>>| {
            all.iter().for_each(|it| commands.entity(it).despawn());
        };
        app.add_systems(Startup, prepare)
            .add_systems(Update, (leave, lay_them).chain_ignore_deferred());
        app.world_mut().spawn((Model::Zebu, Visibility::default()));
        app.update();
        let mut left = app.world_mut().query_filtered::<(), Or<(With<Model>, With<Lying>)>>();
        assert_eq!(left.iter(app.world()).count(), 0);
    }

    #[test]
    fn the_round_patch_looks_up_and_ends_in_nothing() {
        let patch = round_patch();
        for [a, b, c] in patch.triangles().unwrap().map(|it| it.vertices) {
            assert!((b - a).cross(c - a).y > 0.0);
        }
        assert!(darkness(&patch).iter().all(|(at, dark)| at.length() < 0.99 || *dark == 0.0));
    }
}
