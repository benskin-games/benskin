//! What flies off the player's bike when a part breaks: fragments cut out of the part itself, so they
//! have its shape and its colours.

use avian3d::prelude::LinearVelocity;
use benskin_sim::parts::Part;
use bevy::{
    asset::RenderAssetUsages,
    mesh::{PrimitiveTopology, VertexAttributeValues},
    prelude::*,
};
use fastrand::Rng;

use crate::{
    bike::Bike,
    ground::Shape,
    knock::Knocked,
    quality::{self, QualityChoice},
    seeds::{Behaviour, Dice, Seeds},
};

/// Fragments are a little larger than the part, so the player sees them behind a moving bike.
const FRAGMENT_SCALE: f32 = 1.3;
/// How fast a fragment flies off to each side and up, and a whole part to the left and up, in
/// metres per second.
const SCATTER: Vec3 = Vec3::new(2.6, 3.8, 1.5);
const THROW: Vec3 = Vec3::new(-2.2, 4.0, 0.0);
/// How fast pieces turn, in radians per second.
const TUMBLE: f32 = 9.0;
/// How long a piece stays, in seconds.
const PIECE_SECONDS: f32 = 4.0;
const GRAVITY: f32 = 9.81;
/// Share of the speed of the bike that a piece keeps when the bike stops.
const FLIES_ON: f32 = 0.4;
/// Share of its speed that comes back when a piece hits the ground, up and along it.
const BOUNCES: f32 = 0.4;
const RUBS: f32 = 0.6;
/// A slower bounce ends, in metres per second.
const RESTS: f32 = 0.5;

/// So many fragments are there at once on the levels of the weakest devices. Each one is a mesh of its
/// own, and a hard crash breaks many parts in one moment.
const MOST_ON_LIGHT: usize = 4;

/// A part broke, and this flies off.
#[derive(Message)]
pub(crate) struct Thrown {
    pub(crate) part: Part,
    /// The part that breaks into fragments.
    pub(crate) smashed: Option<Lost>,
    /// A part that falls off in one piece.
    pub(crate) whole: Option<Lost>,
}

/// A part that the bike lost.
pub(crate) struct Lost {
    pub(crate) mesh: Mesh3d,
    pub(crate) paint: MeshMaterial3d<StandardMaterial>,
    /// Where the middle of the mesh is.
    pub(crate) middle: Vec3,
}

/// A piece that flew off the bike.
#[derive(Component)]
pub struct Piece {
    velocity: Vec3,
    /// In seconds.
    age: f32,
}

/// Into how many fragments a part breaks, and how many of them fly off. The rest is what still
/// shows on the bike.
fn fragments_of(part: Part) -> (usize, usize) {
    match part {
        Part::Headlamp => (7, 7),
        Part::Wheel => (26, 7),
        Part::Mudguard => (10, 5),
        Part::Seat => (14, 5),
        Part::Mirror => (4, 4),
        Part::Engine => (40, 5),
        Part::Chain => (10, 4),
        Part::Brakes => (6, 3),
        Part::Shocks => (6, 3),
        Part::TailLamp => (5, 5),
    }
}

/// Where this part is on the bike, seen from its middle, in metres.
fn origin(part: Part) -> Vec3 {
    match part {
        Part::Headlamp => Vec3::new(0.0, 0.3, -0.6),
        Part::Wheel => Vec3::new(0.0, -0.2, -0.7),
        Part::Mudguard => Vec3::new(0.0, 0.1, -0.7),
        Part::Seat => Vec3::new(0.0, 0.2, 0.4),
        Part::Mirror => Vec3::new(-0.3, 0.6, -0.3),
        Part::Engine => Vec3::new(0.0, -0.1, 0.0),
        Part::Chain => Vec3::new(-0.1, -0.2, 0.3),
        Part::Brakes => Vec3::new(0.1, -0.2, 0.4),
        Part::Shocks => Vec3::new(-0.15, 0.0, 0.5),
        Part::TailLamp => Vec3::new(0.0, 0.15, 0.9),
    }
}

/// Corners of a mesh, three for each triangle.
struct Corners {
    positions: Vec<Vec3>,
    normals: Vec<Vec3>,
    uvs: Vec<[f32; 2]>,
}

impl Corners {
    /// Nothing for a mesh without a texture layout, or whose data is only on the graphics chip.
    fn of(mesh: &Mesh) -> Option<Self> {
        let read = |id| mesh.try_attribute(id).ok();
        let positions = read(Mesh::ATTRIBUTE_POSITION)?.as_float3()?;
        let normals = read(Mesh::ATTRIBUTE_NORMAL)?.as_float3()?;
        let VertexAttributeValues::Float32x2(uvs) = read(Mesh::ATTRIBUTE_UV_0)? else {
            return None;
        };
        let order: Vec<usize> = match mesh.try_indices().ok() {
            Some(indices) => indices.iter().collect(),
            None => (0..positions.len()).collect(),
        };
        Some(Self {
            positions: order.iter().map(|&at| positions[at].into()).collect(),
            normals: order.iter().map(|&at| normals[at].into()).collect(),
            uvs: order.iter().map(|&at| uvs[at]).collect(),
        })
    }

    fn middle_of(&self, triangle: usize) -> Vec3 {
        self.positions[3 * triangle..3 * triangle + 3].iter().sum::<Vec3>() / 3.0
    }

    /// A mesh of these triangles, around its own middle.
    fn cut(&self, triangles: &[usize]) -> Mesh {
        let corners = || triangles.iter().flat_map(|triangle| 3 * triangle..3 * triangle + 3);
        let middle = triangles.iter().map(|&it| self.middle_of(it)).sum::<Vec3>()
            / triangles.len().max(1) as f32;
        let positions: Vec<Vec3> = corners().map(|at| self.positions[at] - middle).collect();
        let normals: Vec<Vec3> = corners().map(|at| self.normals[at]).collect();
        let uvs: Vec<[f32; 2]> = corners().map(|at| self.uvs[at]).collect();
        Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::default())
            .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, positions)
            .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, normals)
            .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, uvs)
    }
}

/// Breaks a mesh into at most `count` fragments. Each triangle goes to the nearest of some random
/// ones, so all of the mesh is in exactly one fragment.
fn shatter(mesh: &Mesh, count: usize, dice: &mut Rng) -> Vec<Mesh> {
    let Some(corners) = Corners::of(mesh) else { return Vec::new() };
    let triangles = corners.positions.len() / 3;
    let seeds = dice.choose_multiple(0..triangles, count);
    let seeds: Vec<Vec3> = seeds.into_iter().map(|it| corners.middle_of(it)).collect();
    let mut fragments = vec![Vec::new(); seeds.len()];
    for triangle in 0..triangles {
        let away = |seed: &Vec3| seed.distance_squared(corners.middle_of(triangle));
        let nearest = (0..seeds.len()).min_by(|&a, &b| away(&seeds[a]).total_cmp(&away(&seeds[b])));
        if let Some(nearest) = nearest {
            fragments[nearest].push(triangle);
        }
    }
    fragments.iter().filter(|it| !it.is_empty()).map(|it| corners.cut(it)).collect()
}

pub(crate) fn spawn(
    mut commands: Commands,
    mut thrown: MessageReader<Thrown>,
    mut meshes: ResMut<Assets<Mesh>>,
    (seeds, mut dice): (Res<Seeds>, Local<Dice>),
    bike: Single<(&Transform, &LinearVelocity, Option<&Knocked>), With<Bike>>,
    (choice, there): (Option<Res<QualityChoice>>, Query<(), (With<Piece>, With<Mesh3d>)>),
) {
    let (place, velocity, knocked) = *bike;
    // The bike has stopped, and what came off it goes on.
    let ridden = velocity.0 + knocked.map_or(Vec3::ZERO, |it| it.came * FLIES_ON);
    let dice = dice.of(seeds.of(Behaviour::Pieces));
    let is_light = quality::now(choice).is_light();
    let mut left = if is_light { MOST_ON_LIGHT } else { usize::MAX }.saturating_sub(there.count());
    for Thrown { part, smashed, whole } in thrown.read() {
        let at = place.transform_point(origin(*part));
        let (count, flying) = fragments_of(*part);
        let fragments = smashed.iter().flat_map(|lost| {
            let mesh = meshes.get(&lost.mesh.0);
            let fragments = mesh.map(|mesh| shatter(mesh, count, dice)).unwrap_or_default();
            fragments
                .into_iter()
                .take(flying.min(left))
                .map(|fragment| (fragment, lost.paint.clone()))
        });
        for (fragment, paint) in fragments.collect::<Vec<_>>() {
            left -= 1;
            let mut side = || dice.f32() * 2.0 - 1.0;
            let push = SCATTER * Vec3::new(side(), 0.75 + 0.25 * side(), side());
            let turn = Quat::from_euler(EulerRot::XYZ, 3.0 * side(), 3.0 * side(), 0.0);
            commands.spawn((
                Name::new("Fragment"),
                Piece { velocity: ridden + place.rotation * push, age: 0.0 },
                Mesh3d(meshes.add(fragment)),
                paint,
                Transform::from_translation(at)
                    .with_rotation(turn)
                    .with_scale(Vec3::splat(FRAGMENT_SCALE)),
            ));
        }
        if let Some(Lost { mesh, paint, middle }) = whole {
            commands
                .spawn((
                    Name::new("Lost part"),
                    Piece { velocity: ridden + place.rotation * THROW, age: 0.0 },
                    Transform::from_translation(at).with_rotation(place.rotation),
                    Visibility::default(),
                ))
                .with_child((mesh.clone(), paint.clone(), Transform::from_translation(-*middle)));
        }
    }
}

pub(crate) fn fly(
    mut commands: Commands,
    time: Res<Time>,
    shape: Res<Shape>,
    mut pieces: Query<(Entity, &mut Piece, &mut Transform)>,
) {
    let seconds = time.delta_secs();
    for (entity, mut piece, mut place) in &mut pieces {
        piece.age += seconds;
        if piece.age > PIECE_SECONDS {
            commands.entity(entity).despawn();
            continue;
        }
        if piece.velocity == Vec3::ZERO {
            continue;
        }
        piece.velocity.y -= GRAVITY * seconds;
        place.translation += piece.velocity * seconds;
        place.rotate_x(TUMBLE * seconds);
        let Vec3 { x, y, z } = place.translation;
        let ground = shape.0.height(x, z) + 0.05;
        if y <= ground {
            place.translation.y = ground;
            piece.velocity = bounced(piece.velocity);
        }
    }
}

/// How a piece leaves the ground that it hit. A slow one stays there.
fn bounced(velocity: Vec3) -> Vec3 {
    let up = -velocity.y * BOUNCES;
    if up < RESTS { Vec3::ZERO } else { (velocity * RUBS).with_y(up) }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_fragments_are_the_whole_mesh_and_each_one_is_small() {
        let whole = Mesh::from(Sphere::new(0.3));
        let triangles = whole.triangles().map_or(0, Iterator::count);
        let corners = |fragment: &Mesh| fragment.count_vertices();
        let fragments = shatter(&whole, 8, &mut Rng::with_seed(69));
        assert_eq!(fragments.len(), 8);
        assert!(triangles > 0);
        assert_eq!(fragments.iter().map(corners).sum::<usize>(), triangles * 3);
        for corners in fragments.iter().filter_map(Corners::of) {
            let widest = corners.positions.iter().map(|at| at.length()).fold(0.0, f32::max);
            assert!((0.01..0.45).contains(&widest), "{widest} m");
        }
    }

    #[test]
    fn a_fragment_keeps_the_place_of_its_colours_on_the_texture() {
        let whole = Mesh::from(Sphere::new(0.3));
        let layout = |mesh: &Mesh| Corners::of(mesh).map(|it| it.uvs).unwrap_or_default();
        let known = layout(&whole);
        for fragment in shatter(&whole, 5, &mut Rng::with_seed(69)) {
            assert!(layout(&fragment).iter().all(|uv| known.contains(uv)));
        }
    }

    #[test]
    fn a_piece_bounces_lower_each_time_and_then_lies_still() {
        let first = bounced(Vec3::new(2.0, -4.0, 0.0));
        assert!(first.y > 0.0 && first.y < 4.0 && first.x < 2.0);
        assert_eq!(bounced(Vec3::new(2.0, -1.0, 0.0)), Vec3::ZERO);
    }
}
