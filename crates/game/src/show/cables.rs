//! Draws the cables between the poles, and the wires to the houses.
//!
//! All cables around the camera are one mesh, so they cost one draw call. It is made again when the
//! camera has moved on, or when a pole moves. Rags hang from a low wire, so that a driver sees it in
//! time.

use benskin_sim::{
    power::{CableKind, IN_THE_WAY, POINTS},
    quality::Level,
};
use bevy::{
    asset::{RenderAssetUsages, embedded_asset, embedded_path},
    camera::visibility::NoFrustumCulling,
    light::{NotShadowCaster, NotShadowReceiver},
    mesh::{Indices, PrimitiveTopology},
    pbr::{ExtendedMaterial, MaterialExtension},
    platform::collections::HashMap,
    prelude::*,
    render::render_resource::AsBindGroup,
    shader::ShaderRef,
};

use crate::{
    ground::Shape,
    mirror::Eye,
    power::{PoleNumber, Power, high_wires},
    quality::{self, QualityChoice},
    travel::Stays,
    wet::embedded,
};

/// The mesh is made again after the camera has moved this far, in metres.
const MOVES_ON: f32 = 12.0;
/// How far along the crossbar the wires of a line hang, in metres: at the insulators of the model.
const ON_THE_BAR: [f32; 4] = [-0.62, 0.62, -0.25, 0.25];
/// Half the width of the wires of a line, of a wire to a house and of a low one, in metres.
const HALF_LINE: f32 = 0.011;
const HALF_SERVICE: f32 = 0.009;
const HALF_LOW: f32 = 0.014;
const HALF_HIGH: f32 = 0.02;
/// Old rubber, dark but not black.
const RUBBER: Color = Color::srgb(0.13, 0.125, 0.12);
/// Bare metal that has seen many years.
const ALUMINIUM: Color = Color::srgb(0.36, 0.37, 0.38);
/// The rags on a low wire: red cloth, then a white plastic bag.
const RAGS: [Color; 2] = [Color::srgb(0.72, 0.12, 0.09), Color::srgb(0.86, 0.85, 0.8)];
/// From one rag to the next, how long one is, and half its width, in metres.
const RAGS_APART: f32 = 0.75;
const RAG: (f32, f32) = (0.34, 0.035);
/// Drawn after the water and the ground, and before the glow of the lamps.
const DRAWN_EARLY: f32 = -10.0;

/// What a level can pay for.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Detail {
    /// How far from the camera a cable shows, in metres.
    reach: f32,
    /// How many wires a line has.
    wires: usize,
    /// How many points a cable has.
    points: u8,
    /// The same for a cable beside the camera, where a corner would show.
    near: u8,
    /// How far from the camera the wires of the high voltage show, in metres.
    high: f32,
}

/// Up to here a cable is beside the camera, in metres.
const BESIDE: f32 = 28.0;

fn detail(level: Level) -> Detail {
    let (reach, wires, points, near, high) = match level {
        Level::Least => (60.0, 2, 5, 9, 180.0),
        Level::Light => (75.0, 2, 7, 13, 220.0),
        Level::Medium => (130.0, 4, 13, 33, 450.0),
        Level::Strong => (190.0, 4, 13, 41, 700.0),
        Level::Full => (240.0, 4, 13, 49, 900.0),
    };
    Detail { reach, wires, points, near, high }
}

type Paint = ExtendedMaterial<StandardMaterial, Strip>;

/// Turns the strips towards the camera.
#[derive(Asset, AsBindGroup, TypePath, Debug, Clone, Default)]
struct Strip {}

impl MaterialExtension for Strip {
    fn vertex_shader() -> ShaderRef {
        embedded(embedded_path!("cables.wesl"))
    }

    fn enable_prepass() -> bool {
        false
    }

    fn enable_shadows() -> bool {
        false
    }
}

/// Shows the cables, and the pylons that carry some of them.
pub struct CablesPlugin;

impl Plugin for CablesPlugin {
    fn build(&self, app: &mut App) {
        // A test has nothing to draw with.
        if app.world().contains_resource::<AssetServer>() {
            embedded_asset!(app, "cables.wesl");
            app.add_plugins(MaterialPlugin::<Paint>::default());
        } else {
            app.init_resource::<Assets<Paint>>();
        }
        app.add_plugins(crate::pylons::PylonsPlugin)
            .add_systems(Startup, prepare)
            .add_systems(Update, draw.run_if(resource_exists::<Power>));
    }
}

/// The one mesh that shows every cable.
#[derive(Component)]
#[require(Stays)]
struct Drawn;

fn prepare(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut paints: ResMut<Assets<Paint>>,
) {
    let base = StandardMaterial {
        alpha_mode: AlphaMode::Blend,
        perceptual_roughness: 0.9,
        cull_mode: None,
        depth_bias: DRAWN_EARLY,
        ..default()
    };
    commands.spawn((
        Name::new("Cables"),
        Drawn,
        // A mesh with nothing in it makes the engine warn.
        Mesh3d(meshes.add(Rectangle::default())),
        MeshMaterial3d(paints.add(Paint { base, extension: Strip {} })),
        (NotShadowCaster, NotShadowReceiver, NoFrustumCulling),
        Visibility::Hidden,
    ));
}

fn draw(
    (power, shape): (Res<Power>, Res<Shape>),
    choice: Option<Res<QualityChoice>>,
    camera: Single<&Transform, Eye>,
    poles: Query<(&PoleNumber, Ref<Transform>)>,
    mut meshes: ResMut<Assets<Mesh>>,
    drawn: Single<(&Mesh3d, &mut Visibility), With<Drawn>>,
    mut last: Local<Option<(Vec3, Level)>>,
) {
    let level = quality::now(choice);
    let eye = camera.translation;
    let is_fresh = last.is_some_and(|(at, of)| of == level && at.distance(eye) < MOVES_ON);
    if is_fresh && !power.is_changed() && !poles.iter().any(|(_, place)| place.is_changed()) {
        return;
    }
    *last = Some((eye, level));
    let now: HashMap<usize, Transform> = poles.iter().map(|(it, place)| (it.0, *place)).collect();
    let strips = strips(&power, &shape, detail(level), eye, |pole| {
        now.get(&pole).copied().unwrap_or_else(|| power.standing(pole))
    });
    let (mesh, mut visibility) = drawn.into_inner();
    if strips.indices.is_empty() {
        visibility.set_if_neq(Visibility::Hidden);
        return;
    }
    visibility.set_if_neq(Visibility::Inherited);
    // The handle is ours, so the mesh is always there.
    let _ = meshes.insert(mesh.id(), strips.into());
}

fn strips(
    power: &Power,
    shape: &Shape,
    detail: Detail,
    eye: Vec3,
    pole: impl Fn(usize) -> Transform,
) -> Strips {
    let mut strips = Strips::default();
    // A cable that lies on the ground stays above it.
    let lifted = |mut at: Vec3, half: f32| {
        at.y = at.y.max(shape.0.height(at.x, at.z) + half);
        at
    };
    for (number, cable) in power.network.cables.iter().enumerate() {
        let start = Vec2::from(power.network.poles[cable.from].at);
        if start.distance(eye.xz()) > detail.reach {
            continue;
        }
        let (wires, half) = match cable.kind {
            CableKind::Line => (&ON_THE_BAR[..detail.wires], HALF_LINE),
            CableKind::Service => (&[0.0][..], HALF_SERVICE),
            CableKind::Low => (&[0.0][..], HALF_LOW),
        };
        for &aside in wires {
            let points = power.points(number, aside, &pole);
            let is_beside = points.iter().any(|it| it.distance(eye) < BESIDE);
            let count = if is_beside { detail.near } else { detail.points };
            let points: Vec<Vec3> = curve(&points, count).map(|it| lifted(it, half)).collect();
            strips.add(&points, half, RUBBER);
            if cable.kind == CableKind::Low {
                strips.add_rags(&points, |at| at.y - shape.0.height(at.x, at.z));
            }
        }
    }
    for points in high_wires(&power.network.high, eye.xz(), detail.high) {
        let points: Vec<Vec3> = curve(&points, detail.near).collect();
        strips.add(&points, HALF_HIGH, ALUMINIUM);
    }
    strips
}

/// So many points of the same curve as these. A cable hangs in a parabola, and three points say which.
fn curve(points: &[Vec3; POINTS], count: u8) -> impl Iterator<Item = Vec3> {
    let [first, middle, last] = [points[0], points[POINTS / 2], points[POINTS - 1]];
    (0..count).map(move |number| {
        let share = f32::from(number) / f32::from(count - 1);
        first * ((1.0 - share) * (1.0 - 2.0 * share))
            + middle * (4.0 * share * (1.0 - share))
            + last * (share * (2.0 * share - 1.0))
    })
}

/// Strips along lines, for the shader to turn towards the camera.
#[derive(Default)]
struct Strips {
    middles: Vec<Vec3>,
    ways: Vec<Vec3>,
    sides: Vec<Vec2>,
    colors: Vec<[f32; 4]>,
    indices: Vec<u32>,
}

impl Strips {
    fn add(&mut self, points: &[Vec3], half: f32, color: Color) {
        let first = self.middles.len() as u32;
        for (number, &at) in points.iter().enumerate() {
            let before = points[number.saturating_sub(1)];
            let after = points[(number + 1).min(points.len() - 1)];
            let way = (after - before).normalize_or(Vec3::X);
            for side in [-1.0, 1.0] {
                self.middles.push(at);
                self.ways.push(way);
                self.sides.push(Vec2::new(side, half));
                self.colors.push(color.to_linear().to_f32_array());
            }
        }
        for number in 1..points.len() as u32 {
            let near = first + 2 * (number - 1);
            self.indices.extend([0, 1, 2, 2, 1, 3].map(|corner| near + corner));
        }
    }

    /// Rags where the wire is in the way of a driver. `height` is that of a place over the ground.
    fn add_rags(&mut self, points: &[Vec3], height: impl Fn(Vec3) -> f32) {
        let mut since = 0.0;
        let mut count = 0;
        for two in points.windows(2) {
            let (from, to) = (two[0], two[1]);
            let long = from.distance(to);
            while since < long {
                let at = from.lerp(to, since / long);
                if height(at) < IN_THE_WAY {
                    // Each one is a little shorter or longer than the last one.
                    let down = RAG.0 * (1.0 + 0.3 * f32::from(count % 3) - 0.3);
                    let end = at - Vec3::new(0.04, down, 0.03);
                    self.add(&[at, end], RAG.1, RAGS[usize::from(count % 2)]);
                    count += 1u8;
                }
                since += RAGS_APART;
            }
            since -= long;
        }
    }
}

impl From<Strips> for Mesh {
    fn from(strips: Strips) -> Self {
        Self::new(PrimitiveTopology::TriangleList, RenderAssetUsages::RENDER_WORLD)
            .with_inserted_attribute(Self::ATTRIBUTE_POSITION, strips.middles)
            .with_inserted_attribute(Self::ATTRIBUTE_NORMAL, strips.ways)
            .with_inserted_attribute(Self::ATTRIBUTE_UV_0, strips.sides)
            .with_inserted_attribute(Self::ATTRIBUTE_COLOR, strips.colors)
            .with_inserted_indices(Indices::U32(strips.indices))
    }
}

#[cfg(test)]
mod tests {
    use benskin_sim::power::hang;

    use super::*;

    #[test]
    fn a_strip_has_two_corners_for_each_point_and_its_way() {
        let mut strips = Strips::default();
        strips.add(&[Vec3::ZERO, Vec3::X, Vec3::X * 2.0], 0.01, RUBBER);
        assert_eq!((strips.middles.len(), strips.indices.len()), (6, 12));
        assert!(strips.ways.iter().all(|way| way.distance(Vec3::X) < 1e-6));
    }

    #[test]
    fn a_finer_curve_goes_through_the_same_points() {
        let points = hang([0.0, 7.0, 0.0], [30.0, 6.0, 4.0], 32.0).map(Vec3::from);
        for (one, other) in curve(&points, POINTS as u8).zip(points) {
            assert!(one.distance(other) < 1e-4, "{one} {other}");
        }
        let fine: Vec<Vec3> = curve(&points, 49).collect();
        assert!(fine[48].distance(points[12]) < 1e-4 && fine[4].distance(points[1]) < 1e-4);
    }

    #[test]
    fn rags_hang_only_where_the_wire_is_in_the_way() {
        let points: [Vec3; POINTS] =
            std::array::from_fn(|at| Vec3::new(at as f32, 0.5 * at as f32, 0.0));
        let mut strips = Strips::default();
        strips.add_rags(&points, |at| at.y);
        assert!(!strips.middles.is_empty());
        assert!(strips.middles.iter().all(|at| at.y < IN_THE_WAY));
    }
}
