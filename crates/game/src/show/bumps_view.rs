//! How the speed bumps look: a hump of asphalt with teeth of white paint, or blocks of rubber in black and
//! yellow.

use benskin_sim::map::{BumpKind, SpeedBump};
use bevy::{
    asset::RenderAssetUsages,
    light::NotShadowCaster,
    mesh::{Indices, PrimitiveTopology},
    prelude::*,
};

use crate::{
    bumps::{Bump, SIDE_SLOPE, radius},
    ground_look::PAINTED,
    mirror::not_mirrored,
    small::Small,
    view::{Earth, matte, show_slope},
};

/// How far the foot of a hump goes under the road, so that no gap shows.
const UNDER: f32 = 0.01;
/// How far the second mark falls for each metre above the road. Water stands in ruts, where this mark
/// is high, so none stands on a hump.
const DRAINS: f32 = 60.0;
/// Rows of corners from the foot of a hump to its other foot, less one.
const HUMP_ROWS: u16 = 12;

/// Teeth of paint on each side of a hump, and which ones are gone.
const TEETH: u16 = 6;
const LOST_TEETH: [u16; 3] = [2, 7, 9];
/// Half the width of a tooth at the foot of the hump, in metres.
const TOOTH: f32 = 0.42;
/// How much of the way to the top a tooth takes.
const TOOTH_REACH: (f32, f32) = (0.12, 0.8);
const TOOTH_ROWS: u16 = 4;
/// Paint lies this much above the asphalt, so that both never flicker.
const PAINT_ABOVE: f32 = 0.006;

/// Length of one block of rubber across the road, in metres.
const BLOCK: f32 = 0.5;
/// The flat top of a block is this part of its depth.
const FLAT_TOP: f32 = 0.35;
/// The dark gap between two blocks, in metres.
const JOINT: f32 = 0.012;
const RUBBER: Color = Color::srgb_u8(0x2c, 0x2b, 0x2d);
const YELLOW: Color = Color::srgb_u8(0xe3, 0xb0, 0x2c);
const REFLECTOR: Color = Color::srgb_u8(0xf4, 0xe9, 0xd2);
const BOLT: Color = Color::srgb_u8(0x77, 0x74, 0x72);

/// The look of both kinds. Every bump of a kind shares it.
pub(crate) struct Looks {
    hump: Handle<Mesh>,
    blocks: Handle<Mesh>,
    rubber: Handle<StandardMaterial>,
}

/// Shows each new bump.
pub(crate) fn dress(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    earth: Res<Earth>,
    mut looks: Local<Option<Looks>>,
    bumps: Query<(Entity, &Bump), Added<Bump>>,
) {
    for (entity, bump) in &bumps {
        let Looks { hump, blocks, rubber } = looks.get_or_insert_with(|| Looks {
            hump: meshes.add(hump()),
            blocks: meshes.add(blocks()),
            rubber: materials.add(matte(Color::WHITE)),
        });
        let mut bump_look = commands.entity(entity);
        bump_look.insert(Small::BUMP);
        match bump.0 {
            // The shader of the ground draws its asphalt, so no edge shows on the road.
            BumpKind::Built => bump_look.insert((
                Mesh3d(hump.clone()),
                MeshMaterial3d(earth.0.clone()),
                NotShadowCaster,
                not_mirrored(),
            )),
            BumpKind::Laid => bump_look.insert((
                Mesh3d(blocks.clone()),
                MeshMaterial3d(rubber.clone()),
                NotShadowCaster,
                not_mirrored(),
            )),
        };
    }
}

/// Corners, the way each faces, and what else each one knows.
struct Faces<T> {
    corners: Vec<Vec3>,
    normals: Vec<Vec3>,
    own: Vec<T>,
    triangles: Vec<[u32; 3]>,
}

impl<T: Copy> Faces<T> {
    fn new() -> Self {
        Self { corners: Vec::new(), normals: Vec::new(), own: Vec::new(), triangles: Vec::new() }
    }

    /// Adds rows of corners from the left to the right. The first row is the furthest, along `-z`.
    fn grid(&mut self, rows: &[Vec<(Vec3, Vec3)>], own: T) {
        for pair in rows.windows(2) {
            let [far, near] = pair else { continue };
            let first = self.corners.len() as u32;
            let columns = far.len() as u32;
            for &(corner, normal) in far.iter().chain(near) {
                self.corners.push(corner);
                self.normals.push(normal);
                self.own.push(own);
            }
            for left in first..first + columns.saturating_sub(1) {
                let below = left + columns;
                self.triangles.extend([[left, below, left + 1], [left + 1, below, below + 1]]);
            }
        }
    }

    /// A flat face with these corners, counter-clockwise from outside.
    fn flat(&mut self, [a, b, c, d]: [Vec3; 4], own: T) {
        let normal = (b - a).cross(c - a).normalize_or(Vec3::Y);
        let shown = if normal.y > 0.0 { show_slope(normal.xz() / normal.y) } else { normal };
        self.grid(&[vec![(a, shown), (d, shown)], vec![(b, shown), (c, shown)]], own);
    }

    fn mesh(self) -> (Mesh, Vec<T>) {
        let mesh = Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::RENDER_WORLD)
            .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, self.corners)
            .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, self.normals)
            .with_inserted_indices(Indices::U32(self.triangles.into_flattened()));
        (mesh, self.own)
    }
}

/// Height of a hump of asphalt at a place across the road and along it, and the way it faces.
fn on_the_hump(x: f32, z: f32) -> (Vec3, Vec3) {
    let kind = BumpKind::Built;
    let radius = radius(kind.height(), kind.length());
    let arch = |z: f32| (radius * radius - z * z).max(0.0).sqrt() - radius + kind.height();
    let height = |x: f32, z: f32| {
        let side = ((SpeedBump::WIDTH / 2.0 - x.abs()) / SIDE_SLOPE).clamp(0.0, 1.0);
        arch(z) * side - UNDER * (1.0 - (arch(z) * side * 100.0).clamp(0.0, 1.0))
    };
    let reach = 0.02;
    let fall = Vec2::new(
        height(x - reach, z) - height(x + reach, z),
        height(x, z - reach) - height(x, z + reach),
    );
    (Vec3::new(x, height(x, z), z), show_slope(fall / (2.0 * reach)))
}

/// Places from `from` to `to`, both with it.
fn steps(from: f32, to: f32, count: u16) -> impl Iterator<Item = f32> {
    (0..=count).map(move |step| from + (to - from) * f32::from(step) / f32::from(count))
}

/// A hump of asphalt with its paint, for the material of the ground.
fn hump() -> Mesh {
    let mut faces = Faces::new();
    let half_width = SpeedBump::WIDTH / 2.0;
    let columns = [-half_width, SIDE_SLOPE - half_width, half_width - SIDE_SLOPE, half_width];
    let half_length = BumpKind::Built.length() / 2.0;
    let rows: Vec<Vec<_>> = steps(-half_length, half_length, HUMP_ROWS)
        .map(|z| columns.iter().map(|&x| on_the_hump(x, z)).collect())
        .collect();
    faces.grid(&rows, [0.0, 0.0]);

    let apart = (SpeedBump::WIDTH - 2.0 * SIDE_SLOPE) / f32::from(TEETH);
    for tooth in (0..TEETH * 2).filter(|tooth| !LOST_TEETH.contains(tooth)) {
        let middle = (f32::from(tooth % TEETH) + 0.5) * apart - half_width + SIDE_SLOPE;
        let (foot, tip) = TOOTH_REACH;
        // Each tooth points to the top, on the side from which the drivers of its lane come.
        let near = tooth >= TEETH;
        let mut rows: Vec<Vec<_>> = steps(foot, tip, TOOTH_ROWS)
            .map(|share| {
                let z = half_length * (1.0 - share) * if near { 1.0 } else { -1.0 };
                let half = TOOTH * (tip - share) / (tip - foot);
                [-half, half]
                    .map(|aside| {
                        let (corner, normal) = on_the_hump(middle + aside, z);
                        (corner + Vec3::Y * PAINT_ABOVE, normal)
                    })
                    .to_vec()
            })
            .collect();
        if near {
            rows.reverse();
        }
        faces.grid(&rows, [PAINTED, 0.0]);
    }
    for (mark, corner) in faces.own.iter_mut().zip(&faces.corners) {
        mark[1] = -DRAINS * corner.y.max(0.0);
    }
    let (mesh, marks) = faces.mesh();
    mesh.with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, marks)
}

/// Blocks of rubber side by side, with a slope at each end of the row.
fn blocks() -> Mesh {
    let mut faces = Faces::new();
    let kind = BumpKind::Laid;
    let (half_length, height) = (kind.length() / 2.0, kind.height());
    let top = half_length * FLAT_TOP;
    let half_width = SpeedBump::WIDTH / 2.0;
    let count = (SpeedBump::WIDTH / BLOCK) as u16;
    for (number, left) in (0..count).zip(steps(-half_width, half_width, count)) {
        let color = if number % 2 == 0 { YELLOW } else { RUBBER };
        let (left, right) = (left + JOINT / 2.0, left + BLOCK - JOINT / 2.0);
        // The first and the last block go down to the road at their outer end.
        let (low_left, low_right) = (number == 0, number == count - 1);
        let top_left = if low_left { left + BLOCK * 0.45 } else { left };
        let top_right = if low_right { right - BLOCK * 0.45 } else { right };
        let ground = |x: f32, z: f32| Vec3::new(x, 0.0, z);
        let above = |x: f32, z: f32| Vec3::new(x, height, z);
        // The far slope, the top and the near slope.
        faces.flat(
            [
                ground(left, -half_length),
                above(top_left, -top),
                above(top_right, -top),
                ground(right, -half_length),
            ],
            color,
        );
        faces.flat(
            [
                above(top_left, -top),
                above(top_left, top),
                above(top_right, top),
                above(top_right, -top),
            ],
            color,
        );
        faces.flat(
            [
                above(top_left, top),
                ground(left, half_length),
                ground(right, half_length),
                above(top_right, top),
            ],
            color,
        );
        if low_left {
            let foot = [ground(left, -half_length), ground(left, half_length)];
            faces.flat([foot[0], foot[1], above(top_left, top), above(top_left, -top)], color);
        }
        if low_right {
            let foot = [ground(right, half_length), ground(right, -half_length)];
            faces.flat([foot[0], foot[1], above(top_right, -top), above(top_right, top)], color);
        }
        let middle = f32::midpoint(left, right);
        // A bolt on the top of each block.
        let bolt = |x: f32, z: f32| Vec3::new(middle + x * 0.028, height + 0.002, z * 0.028);
        faces.flat([bolt(-1.0, -1.0), bolt(-1.0, 1.0), bolt(1.0, 1.0), bolt(1.0, -1.0)], BOLT);
        // A reflector on each slope of the dark ones, where the headlamp finds it.
        if number % 2 == 1 {
            for side in [-1.0, 1.0] {
                let on_the_slope = |x: f32, share: f32| {
                    let z = half_length + (top - half_length) * share;
                    Vec3::new(middle + x * side * 0.07, height * share + 0.003, z * side)
                };
                let corners = [
                    on_the_slope(-1.0, 0.75),
                    on_the_slope(-1.0, 0.3),
                    on_the_slope(1.0, 0.3),
                    on_the_slope(1.0, 0.75),
                ];
                faces.flat(corners, REFLECTOR);
            }
        }
    }
    let (mesh, colors) = faces.mesh();
    let colors: Vec<_> = colors.into_iter().map(|color| color.to_linear().to_f32_array()).collect();
    mesh.with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, colors)
}

#[cfg(test)]
mod tests {
    use bevy::mesh::VertexAttributeValues;

    use super::*;
    use crate::bumps::collider;

    fn triangles(mesh: &Mesh) -> Vec<Triangle3d> {
        mesh.triangles().unwrap().collect()
    }

    #[test]
    fn the_looks_are_as_high_as_they_say_and_no_face_looks_down() {
        for (kind, mesh) in [(BumpKind::Built, hump()), (BumpKind::Laid, blocks())] {
            let faces = triangles(&mesh);
            let top = faces.iter().flat_map(|it| it.vertices).map(|at| at.y).fold(0.0, f32::max);
            assert!((top - kind.height()).abs() < 0.01, "{kind:?} is {top} m high");
            for face in faces.iter().filter(|face| face.area() > 1e-6) {
                assert!(face.normal().unwrap().y > 0.0, "{kind:?} has {face:?}");
            }
            assert!(faces.len() < 250, "{kind:?} has {} triangles", faces.len());
        }
    }

    #[test]
    fn water_stands_beside_a_hump_and_never_on_it() {
        let hump = hump();
        let corners = hump.attribute(Mesh::ATTRIBUTE_POSITION).unwrap().as_float3().unwrap();
        let Some(VertexAttributeValues::Float32x2(marks)) = hump.attribute(Mesh::ATTRIBUTE_UV_0)
        else {
            panic!("the hump has no marks");
        };
        for ([_, height, _], [_, stands]) in corners.iter().zip(marks) {
            // `wet.wesl` takes a sixth of the mark. The highest water needs 0.5 of 1.
            assert!(*height < 0.05 || stands * 0.16 < -0.4, "{stands} at {height} m");
            assert!(*height > 0.0 || *stands == 0.0, "{stands} at the foot");
        }
    }

    /// The wheels must not go through what the player sees.
    #[test]
    fn a_bike_rides_over_the_hump_that_the_player_sees() {
        let collider = collider(BumpKind::Built);
        for z in steps(-0.9, 0.9, 18) {
            let from = Vec3::new(0.0, 1.0, z);
            let hit = collider.cast_ray(Vec3::ZERO, Quat::IDENTITY, from, Vec3::NEG_Y, 2.0, true);
            let (ridden, seen) = (1.0 - hit.unwrap().0, on_the_hump(0.0, z).0.y);
            assert!((ridden - seen).abs() < 0.01, "{ridden} m is not {seen} m at {z}");
        }
    }
}
