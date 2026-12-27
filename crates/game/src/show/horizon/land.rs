//! The shape of the country around a map, as one sees it from there.

use benskin_sim::{
    country::{MOUNTAINS, Mountain},
    region::Region,
};
use bevy::{
    asset::RenderAssetUsages,
    mesh::{Indices, MeshVertexAttribute, PrimitiveTopology},
    prelude::*,
    render::render_resource::VertexFormat,
};

/// Where a corner is in the country: `x` in kilometres, its height in hundreds of metres, `z` in
/// kilometres, and how far away it is, also in kilometres.
pub(super) const ATTRIBUTE_PLACE: MeshVertexAttribute =
    MeshVertexAttribute::new("Place in the country", 0x6e6c_6f6e, VertexFormat::Float32x4);

/// The country starts here, past the edge of the largest map, and ends behind the last mountain, both in
/// kilometres.
const FROM: f32 = 1.2;
const UP_TO: f32 = 24.0;
/// The shell that carries it, in metres from the eye. What is further away in the country is further here
/// too, so that nothing shows through a nearer hill.
const SHELL: (f32, f32) = (840.0, 885.0);
/// Corners around the eye, and from the first row to the last one.
const CORNERS: (usize, usize) = (900, 56);
/// The same on a light level.
const FEW_CORNERS: (usize, usize) = (240, 16);
/// So many meshes share the country, unless the level is light: one for each side.
const SIDES: usize = 16;
/// How deep the first row lies, in metres: under the edge of every map.
const DEEP: f32 = 90.0;
/// The height of the wooded hills between the mountains, in metres.
const LOW_HILLS: f32 = 95.0;

fn hash(cell: IVec2) -> f32 {
    let mut bits = cell.x as u32 ^ (cell.y as u32).rotate_left(16) ^ 0x9e37_79b9;
    for _ in 0..2 {
        bits = (bits ^ (bits >> 15)).wrapping_mul(0x2c1b_3c6d);
        bits = (bits ^ (bits >> 12)).wrapping_mul(0x297a_2d39);
    }
    (bits ^ (bits >> 15)) as f32 / u32::MAX as f32
}

/// Smooth noise from -1 to 1, with one wave in each step of 1.
fn noise(at: Vec2) -> f32 {
    let cell = at.floor();
    let part = at - cell;
    let ease = part * part * part * (part * (part * 6.0 - 15.0) + 10.0);
    let corner = |x, y| hash(cell.as_ivec2() + IVec2::new(x, y));
    let near = corner(0, 0) + (corner(1, 0) - corner(0, 0)) * ease.x;
    let far = corner(0, 1) + (corner(1, 1) - corner(0, 1)) * ease.x;
    2.0 * (near + (far - near) * ease.y) - 1.0
}

/// Sharp backs with wide folds between them, from 0 to 1, as rain cuts them into a volcano.
fn backs(at: Vec2) -> f32 {
    let (mut sum, mut size, mut weight, mut place) = (0.0, 0.5, 1.0, at);
    for _ in 0..5 {
        let back = (1.0 - noise(place).abs()).powi(2) * weight;
        sum += back * size;
        // A back only has smaller backs on it, and the bottom of a fold stays smooth.
        weight = (back * 1.6).min(1.0);
        size *= 0.5;
        place =
            Vec2::new(place.x * 0.8 - place.y * 0.6, place.x * 0.6 + place.y * 0.8) * 2.03 + 7.3;
    }
    sum
}

fn smooth(share: f32) -> f32 {
    let share = share.clamp(0.0, 1.0);
    share * share * (3.0 - 2.0 * share)
}

/// How high this mountain stands here, in metres.
fn rises(mountain: &Mountain, at: Vec2) -> f32 {
    let from = at - Vec2::from(mountain.middle);
    // Its foot is no circle.
    let bent = 1.0 + 0.2 * noise(at * 0.35 + 3.0) + 0.09 * noise(at * 1.1);
    let share = from.length() / (mountain.radius * bent);
    if share >= 1.0 {
        return 0.0;
    }
    let slope = ((share - mountain.crater) / (1.0 - mountain.crater)).max(0.0);
    // Steep below the top, and flatter towards the foot.
    let cone = (1.0 - slope).powf(1.55) * smooth((1.0 - share) * 6.0);
    // The rim stands over the crater, and is broken here and there.
    let rim = if mountain.crater > 0.0 {
        0.06 * smooth(1.0 - (share - mountain.crater).abs() / 0.12)
    } else {
        0.0
    };
    let folds = backs(at * 0.62 + mountain.radius);
    let folded = 0.7 + 0.5 * folds;
    mountain.height * (cone * (folded + 0.3 * (1.0 - smooth(slope * 3.0)) * (1.0 - folded)) + rim)
}

/// How high the country is here, in metres, and `eye` is the middle of the map.
fn height(at: Vec2, eye: Vec2, region: Region) -> f32 {
    let ground = region.lies_on(at.x - eye.x, at.y - eye.y);
    let mountains = MOUNTAINS.iter().map(|it| rises(it, at)).fold(0.0, f32::max);
    let mountains = (mountains - ground).max(0.0);
    // The hills start low, so that no wall stands around the town.
    let away = at.distance(eye);
    let hills = LOW_HILLS * smooth((away - FROM) / 3.0) * backs(at * 0.9 + 40.0);
    ground + mountains.max(hills) + 0.35 * mountains.min(hills)
}

fn normal(at: Vec2, eye: Vec2, region: Region, reach: f32) -> Vec3 {
    let rise = |by: Vec2| height(at + by, eye, region) - height(at - by, eye, region);
    let run = 2.0 * reach * 1_000.0;
    Vec3::new(-rise(Vec2::X * reach) / run, 1.0, -rise(Vec2::Y * reach) / run).normalize()
}

/// Everything that one sees of the country from the middle of this map, `eye`, a place in kilometres. On a
/// light level it is one mesh. On the others, each side is a mesh of its own, and those behind the camera
/// cost nothing.
pub(super) fn meshes(eye: Vec2, region: Region, is_light: bool) -> Vec<Mesh> {
    let (around, rows) = if is_light { FEW_CORNERS } else { CORNERS };
    let far = |row: usize| {
        let share = row as f32 / (rows - 1) as f32;
        (FROM * (UP_TO / FROM).powf(share), share)
    };
    let eye_level = region.lies_on(0.0, 0.0);
    let (mut corners, mut places) = (Vec::new(), Vec::new());
    for row in 0..rows {
        let (away, share) = far(row);
        let shell = SHELL.0 + (SHELL.1 - SHELL.0) * share;
        for step in 0..around {
            let way = Vec2::from_angle(std::f32::consts::TAU * step as f32 / around as f32);
            let at = eye + way * away;
            let deep = || region.lies_on(at.x - eye.x, at.y - eye.y) - DEEP;
            let high = if row == 0 { deep() } else { height(at, eye, region) };
            // It lies on the shell in the direction where it is seen.
            let seen =
                Vec3::new(way.x, (high - eye_level) / (away * 1_000.0), way.y).normalize() * shell;
            corners.push(seen);
            places.push([at.x, high / 100.0, at.y, away]);
        }
    }
    let mut sides = vec![Vec::new(); if is_light { 1 } else { SIDES }];
    let count = sides.len();
    for triangle in in_sight(&corners, around, rows) {
        // The last step around ends at the first corner again, and still belongs to the last side.
        let steps = triangle.map(|corner| corner as usize % around);
        let step = if steps.contains(&0) && steps.contains(&(around - 1)) {
            around - 1
        } else {
            steps.into_iter().min().unwrap_or(0)
        };
        sides[step * count / around].extend(triangle);
    }
    let normal = |at: Vec2| {
        // As wide as the space between two corners, or the light would flicker between them.
        normal(at, eye, region, at.distance(eye) * 2.2 / around as f32)
    };
    sides.into_iter().map(|side| shown(&side, &corners, &places, normal)).collect()
}

/// The mesh of these triangles.
fn shown(
    triangles: &[u32],
    corners: &[Vec3],
    places: &[[f32; 4]],
    normal: impl Fn(Vec2) -> Vec3,
) -> Mesh {
    // Only the corners that are left, so that the hidden back of a mountain takes no memory.
    let mut kept = vec![u32::MAX; corners.len()];
    let (mut seen, mut seen_places, mut normals) = (Vec::new(), Vec::new(), Vec::new());
    let indices = triangles.iter().map(|corner| {
        let at = *corner as usize;
        if kept[at] == u32::MAX {
            kept[at] = seen.len() as u32;
            let [x, _, z, _] = places[at];
            normals.push(normal(Vec2::new(x, z)));
            seen.push(corners[at]);
            seen_places.push(places[at]);
        }
        kept[at]
    });
    let indices = Indices::U32(indices.collect());
    Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::RENDER_WORLD)
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, seen)
        .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, normals)
        .with_inserted_attribute(ATTRIBUTE_PLACE, seen_places)
        .with_inserted_indices(indices)
}

/// The triangles between the rows that face the player and do not hide behind a nearer slope.
fn in_sight(corners: &[Vec3], around: usize, rows: usize) -> Vec<[u32; 3]> {
    let up = |row: usize, step: usize| corners[row * around + step % around].normalize().y;
    let mut skyline = vec![f32::MIN; around];
    let mut triangles = Vec::new();
    for row in 0..rows - 1 {
        for step in 0..around {
            let next = (step + 1) % around;
            let hidden = up(row + 1, step).max(up(row, step)) < skyline[step]
                && up(row + 1, next).max(up(row, next)) < skyline[next];
            if hidden {
                continue;
            }
            let [a, b] = [step, next].map(|step| (row * around + step) as u32);
            let [c, d] = [a, b].map(|corner| corner + around as u32);
            // The far side of a hill looks away from the player.
            let looks_here = |triangle: &[u32; 3]| {
                let [a, b, c] = triangle.map(|corner| corners[corner as usize]);
                (b - a).cross(c - a).dot(a) < 0.0
            };
            triangles.extend([[a, b, c], [b, d, c]].into_iter().filter(looks_here));
        }
        for (step, line) in skyline.iter_mut().enumerate() {
            *line = line.max(up(row, step));
        }
    }
    triangles
}

#[cfg(test)]
mod tests {
    use super::*;

    fn eyes() -> impl Iterator<Item = (Vec2, Region)> {
        Region::ALL.into_iter().filter_map(|region| Some((region.lies_at()?.into(), region)))
    }

    /// All sides in one mesh.
    fn mesh(eye: Vec2, region: Region, is_light: bool) -> Mesh {
        let join = |mut all: Mesh, side: Mesh| {
            all.merge(&side).unwrap();
            all
        };
        meshes(eye, region, is_light).into_iter().reduce(join).unwrap()
    }

    #[test]
    fn the_camera_leaves_out_the_sides_behind_it() {
        for (eye, region) in eyes() {
            let sides = meshes(eye, region, false);
            assert_eq!((sides.len(), meshes(eye, region, true).len()), (SIDES, 1));
            for (number, side) in sides.iter().enumerate() {
                let middle = (number as f32 + 0.5) / SIDES as f32 * std::f32::consts::TAU;
                let ahead = Vec2::from_angle(middle);
                let corners = side.attribute(Mesh::ATTRIBUTE_POSITION).unwrap();
                for corner in corners.as_float3().unwrap() {
                    let away = Vec2::new(corner[0], corner[2]).angle_to(ahead).abs();
                    assert!(away < std::f32::consts::PI / SIDES as f32 + 0.01, "side {number}");
                }
            }
        }
    }

    #[test]
    fn the_player_sees_the_front_of_the_slopes() {
        for (eye, region) in eyes() {
            let mesh = mesh(eye, region, true).clone();
            for triangle in mesh.triangles().unwrap() {
                let [a, b, c] = triangle.vertices;
                let faces = (b - a).cross(c - a);
                assert!(faces.dot(a) < 0.0, "{triangle:?}");
            }
        }
    }

    #[test]
    fn a_phone_gets_few_triangles_and_a_computer_gets_a_fine_line() {
        for (eye, region) in eyes() {
            let count = |is_light| mesh(eye, region, is_light).indices().unwrap().len() / 3;
            let (few, many) = (count(true), count(false));
            assert!(few < 4_000 && many < 45_000, "{few} and {many} triangles");
        }
    }

    /// How far over the horizon the country stands on this side of a map, in degrees.
    fn highest(region: Region, towards: Mountain) -> f32 {
        let eye = Vec2::from(region.lies_at().unwrap());
        let way = (Vec2::from(towards.middle) - eye).normalize();
        let seen = (1..200).map(|step| {
            let away = f32::from(step as u16) * 0.1 + FROM;
            let high = height(eye + way * away, eye, region) - region.lies_on(0.0, 0.0);
            high / (away * 1_000.0)
        });
        seen.fold(0.0, f32::max).atan().to_degrees()
    }

    #[test]
    fn the_mountain_stands_well_over_the_roofs_of_nkongsamba() {
        let ahead = highest(Region::MountainTown, MOUNTAINS[0]);
        assert!((7.0..14.0).contains(&ahead), "{ahead} degrees over the end of the main street");
    }

    #[test]
    fn no_town_is_as_close_to_its_mountain_as_buea() {
        let ahead = highest(Region::SlopeTown, MOUNTAINS[6]);
        assert!((16.0..26.0).contains(&ahead), "{ahead} degrees over the end of the main street");
    }
}
