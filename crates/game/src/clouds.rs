//! Soft clouds in a ring around the player, far beyond the street.
//! `assets/models/SOURCES.txt` says where their models come from.

use std::{
    f32::consts::{PI, TAU},
    ops::Range,
};

use bevy::{
    asset::RenderAssetUsages,
    mesh::{Indices, PrimitiveTopology},
    prelude::*,
};
use fastrand::Rng;

use crate::smooth;

/// From the player to the nearest and to the furthest cloud, in metres.
const DISTANCE: Range<f32> = 380.0..600.0;

/// One long cloud, one tall and one small.
const MODELS: [&str; 3] =
    ["models/cloud-long.glb", "models/cloud-tall.glb", "models/cloud-small.glb"];

/// Half the length of the long cloud, the largest model, in metres.
const HALF_LENGTH: f32 = 60.0;

/// How far a cloud turns away from the player, in radians. From its end, a long cloud looks small.
const TURN: f32 = 0.4;

/// The light flows over an edge that bends less than this, in radians. Their flat bottom keeps its
/// own.
const SOFT: f32 = 1.2;

/// The triangles of one model, with its flat bottom at a height of 0.
type Shape = Vec<[Vec3; 3]>;

/// Clouds of one kind, all around the player. No two of them are alike.
#[derive(Component, Debug, Clone)]
#[require(Transform, Visibility)]
pub struct Clouds {
    /// The same seed always gives the same clouds.
    pub seed: u64,
    /// How many of them.
    pub count: u16,
    /// Half the width of the smallest and of the largest long cloud, in metres. The other two
    /// models keep their size beside it.
    pub half_width: Range<f32>,
    /// From the eye of the player up to the flat bottom of the lowest and of the highest cloud, in
    /// degrees.
    pub above: Range<f32>,
}

/// The clouds of an ordinary day.
pub const FAIR: Clouds = Clouds { seed: 5, count: 30, half_width: 22.0..130.0, above: 2.8..7.5 };
/// Dark and wide clouds that hide most of the sky.
pub const STORM: Clouds = Clouds { seed: 8, count: 30, half_width: 60.0..200.0, above: 3.2..7.5 };

/// Gives the clouds of `SkyPlugin` their shapes. Until the models are loaded, and when one is
/// missing, the sky has no clouds.
pub struct CloudsViewPlugin;

impl Plugin for CloudsViewPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, load).add_systems(Update, shape_the_clouds);
    }
}

/// The models of the clouds, until every ring has its mesh.
#[derive(Resource)]
pub(crate) struct Models([Handle<Mesh>; 3]);

impl Models {
    /// Whether one of them cannot load, so the clouds never come.
    #[cfg(feature = "bench")]
    pub(crate) fn missing(&self, assets: &AssetServer) -> bool {
        self.0.iter().any(|model| assets.load_state(model).is_failed())
    }
}

fn load(mut commands: Commands, assets: Res<AssetServer>) {
    let first = GltfAssetLabel::Primitive { mesh: 0, primitive: 0 };
    commands.insert_resource(Models(MODELS.map(|path| assets.load(first.from_asset(path)))));
}

/// Once every model is loaded, each ring becomes one mesh: one draw for all its clouds.
fn shape_the_clouds(
    mut commands: Commands,
    models: Option<Res<Models>>,
    mut meshes: ResMut<Assets<Mesh>>,
    rings: Query<(Entity, &Clouds)>,
) {
    let Some(models) = models else { return };
    let shapes: Option<Vec<Shape>> =
        models.0.iter().map(|model| meshes.get(model).map(shape_of)).collect();
    let Some(shapes) = shapes else { return };
    for (ring, clouds) in &rings {
        commands.entity(ring).insert(Mesh3d(meshes.add(clouds.mesh(&shapes))));
    }
    commands.remove_resource::<Models>();
}

fn shape_of(model: &Mesh) -> Shape {
    let Ok(triangles) = model.triangles() else { return Shape::new() };
    triangles.map(|triangle| triangle.vertices).collect()
}

impl Clouds {
    /// All the clouds as one mesh, around the eye of the player.
    fn mesh(&self, shapes: &[Shape]) -> Mesh {
        let faces: Vec<_> = self.each(shapes).into_iter().flatten().collect();
        let normals = smooth::normals(&faces, |_| SOFT).into_flattened();
        let corners = Indices::U32((0..normals.len() as u32).collect());
        Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::default())
            .with_inserted_indices(corners)
            .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, faces.into_flattened())
            .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, normals)
    }

    /// The triangles of each cloud.
    fn each(&self, shapes: &[Shape]) -> Vec<Shape> {
        let mut rng = Rng::with_seed(self.seed);
        (0..self.count)
            .filter_map(|number| {
                let shape = rng.choice(shapes)?;
                Some(self.cloud(number, shape, &mut rng))
            })
            .collect()
    }

    /// One model at its own place, turned and resized.
    fn cloud(&self, number: u16, shape: &Shape, rng: &mut Rng) -> Shape {
        let distance = between(&DISTANCE, rng);
        let bottom = distance * between(&self.above, rng).to_radians().tan();
        // Anywhere in its own share of the sky, so no side of the street stays empty.
        let turn = TAU * (f32::from(number) + rng.f32()) / f32::from(self.count);

        // Many small clouds and a few large ones.
        let large = rng.f32() * rng.f32();
        let half_width =
            self.half_width.start + (self.half_width.end - self.half_width.start) * large;
        let size = half_width / HALF_LENGTH * Vec3::new(1.0, between(&(0.7..1.1), rng), 1.0);
        // The player sees the front of some clouds and the back of others.
        let facing = between(&(-TURN..TURN), rng) + if rng.bool() { PI } else { 0.0 };
        let place = Transform::from_rotation(Quat::from_rotation_y(turn))
            * Transform::from_xyz(0.0, bottom, -distance)
            * Transform::from_rotation(Quat::from_rotation_y(facing)).with_scale(size);
        shape.iter().map(|face| face.map(|corner| place.transform_point(corner))).collect()
    }
}

fn between(range: &Range<f32>, rng: &mut Rng) -> f32 {
    range.start + (range.end - range.start) * rng.f32()
}

#[cfg(test)]
mod tests {
    use super::*;

    const EVERY_KIND: [Clouds; 2] = [FAIR, STORM];

    /// Boxes as large as the three models, on the same flat bottom.
    fn boxes() -> Vec<Shape> {
        [(120.0, 30.2, 34.5), (60.0, 45.0, 46.0), (40.0, 21.6, 24.6)]
            .map(|(x, y, z)| {
                shape_of(&Cuboid::new(x, y, z).mesh().build().translated_by(Vec3::Y * y / 2.0))
            })
            .to_vec()
    }

    fn corners(clouds: &Clouds) -> Vec<Vec3> {
        let mesh = clouds.mesh(&boxes());
        let corners = mesh.attribute(Mesh::ATTRIBUTE_POSITION).unwrap().as_float3().unwrap();
        corners.iter().copied().map(Vec3::from).collect()
    }

    /// The corners of each cloud alone.
    fn each_cloud(clouds: &Clouds) -> Vec<Vec<Vec3>> {
        clouds.each(&boxes()).into_iter().map(|cloud| cloud.into_flattened()).collect()
    }

    fn degrees_above(corner: Vec3) -> f32 {
        (corner.y / corner.xz().length()).atan().to_degrees()
    }

    #[test]
    fn the_same_seed_gives_the_same_clouds_and_another_seed_gives_others() {
        assert_eq!(corners(&FAIR), corners(&FAIR));
        assert_ne!(corners(&FAIR), corners(&Clouds { seed: FAIR.seed + 1, ..FAIR }));
    }

    #[test]
    fn clouds_stand_beyond_the_street_and_inside_the_view_of_the_camera() {
        let far = PerspectiveProjection::default().far;
        for corner in EVERY_KIND.iter().flat_map(corners) {
            let away = corner.xz().length();
            assert!(away > 300.0 && corner.length() < far, "a cloud at {corner}");
        }
    }

    #[test]
    fn no_cloud_touches_the_ground() {
        let lowest =
            EVERY_KIND.iter().flat_map(corners).map(degrees_above).fold(f32::MAX, f32::min);
        assert!(lowest > 2.0, "the lowest cloud is {lowest} degrees above the horizon");
    }

    #[test]
    fn clouds_differ_in_size_height_and_the_gap_between_them() {
        let spread = |values: Vec<f32>| {
            let most = values.iter().copied().fold(f32::MIN, f32::max);
            most / values.iter().copied().fold(f32::MAX, f32::min)
        };
        let bottom = |cloud: &Vec<Vec3>| cloud.iter().map(|at| at.y).fold(f32::MAX, f32::min);
        let top = |cloud: &Vec<Vec3>| cloud.iter().map(|at| at.y).fold(f32::MIN, f32::max);
        let middle = |cloud: &Vec<Vec3>| {
            let sum: Vec3 = cloud.iter().sum();
            sum.xz().normalize()
        };
        for kind in &EVERY_KIND {
            let clouds = each_cloud(kind);
            let gaps = clouds.windows(2).map(|it| middle(&it[0]).angle_to(middle(&it[1])).abs());
            let bottoms = clouds.iter().map(bottom);
            let heights = clouds.iter().map(|cloud| top(cloud) - bottom(cloud));
            let spreads =
                [spread(gaps.collect()), spread(bottoms.collect()), spread(heights.collect())];
            assert!(spreads.iter().all(|&spread| spread > 2.0), "{spreads:?}");
        }
    }

    #[test]
    fn there_is_a_cloud_in_every_direction() {
        let corners = corners(&FAIR);
        for step in 0..4u8 {
            let direction = Vec2::from_angle(f32::from(step) * TAU / 4.0);
            let near = corners.iter().any(|at| at.xz().normalize().dot(direction) > 0.8);
            assert!(near, "no cloud towards {direction}");
        }
    }
}
