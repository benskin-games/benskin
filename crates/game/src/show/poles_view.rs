//! How a fallen pole closes a street: its torn cables on sticks, with red rags on them that a rider
//! sees from far, and its stump. The pole itself is one of the things of the town.

mod button;

use bevy::prelude::*;

pub use self::button::PoleButtonPlugin;
use crate::{
    crossing_view::{EARTH, Looks, RED},
    fallen_poles::{CABLE, Stump, TornCable},
    view::{CHARCOAL, painted},
};

/// Half the width of a stump and its height, in metres.
const STUMP: (f32, f32) = (0.14, 0.4);
/// The same for a stick.
const STICK: (f32, f32) = (0.035, CABLE + 0.12);
/// How thick a cable is, in metres: thicker than a real one, so that a rider sees it.
const THICK: f32 = 0.022;
/// How far the two cables hang down in their middle, in metres. The solid part is as high as their
/// ends.
const HANGS: [f32; 2] = [0.3, 0.5];
/// Straight parts of a cable.
const PARTS: u8 = 10;
/// Someone ties a rag to it this often, in metres.
const RAG_EVERY: f32 = 2.2;
/// The size of a rag, in metres.
const RAG: Vec3 = Vec3::new(0.2, 0.34, 0.015);

/// Shows what is left of a pole.
pub struct PolesViewPlugin;

impl Plugin for PolesViewPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Looks>().add_systems(Update, dress);
    }
}

type Left = (Entity, Option<&'static TornCable>);
type JustLeft = Or<(Added<TornCable>, Added<Stump>)>;

fn dress(
    mut commands: Commands,
    mut looks: ResMut<Looks>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    left: Query<Left, JustLeft>,
) {
    for (entity, cable) in &left {
        let mesh = cable.map_or_else(stump, |cable| cables(cable.length));
        commands.entity(entity).insert((Mesh3d(meshes.add(mesh)), looks.paint(&mut materials)));
    }
}

/// A round piece of this colour from one place to another.
fn round(half: f32, sides: u32, color: Color, [from, to]: [Vec3; 2]) -> Mesh {
    let shape = Cylinder::new(half, from.distance(to)).mesh().resolution(sides).build();
    let turned = Quat::from_rotation_arc(Vec3::Y, (to - from).normalize_or(Vec3::Y));
    painted(shape, color).rotated_by(turned).translated_by(from.midpoint(to))
}

fn stump() -> Mesh {
    round(STUMP.0, 9, EARTH, [Vec3::ZERO, Vec3::Y * STUMP.1])
}

/// Two cables of this length side by side, on a stick at each end.
fn cables(length: f32) -> Mesh {
    let at = |share: f32, hangs: f32| {
        let down = 4.0 * hangs * share * (1.0 - share);
        Vec3::new((share - 0.5) * length, CABLE - down, 0.0)
    };
    let stick = |x: f32| {
        let foot = Vec3::X * x;
        round(STICK.0, 6, EARTH, [foot, foot + Vec3::Y * STICK.1])
    };
    let mut mesh = stick(-length / 2.0);
    // All parts have the same attributes, so merging them cannot fail.
    let mut add = |part: Mesh| _ = mesh.merge(&part);
    add(stick(length / 2.0));
    for hangs in HANGS {
        for part in 0..PARTS {
            let ends = [part, part + 1].map(|it| at(f32::from(it) / f32::from(PARTS), hangs));
            add(round(THICK, 5, CHARCOAL, ends));
        }
    }
    let rags = (length / RAG_EVERY).ceil() as u8;
    for rag in 0..rags {
        let share = (f32::from(rag) + 0.5) / f32::from(rags);
        let middle = at(share, HANGS[0]) - Vec3::Y * RAG.y / 2.0;
        add(painted(Cuboid::from_size(RAG).into(), RED).translated_by(middle));
    }
    mesh
}

#[cfg(test)]
mod tests {
    use bevy::camera::primitives::MeshAabb;

    use super::*;

    #[test]
    fn a_cable_reaches_from_one_side_to_the_other_and_stays_above_the_ground() {
        for length in [1.4, 8.0, 18.0_f32] {
            let mesh = cables(length);
            let bounds = mesh.get_aabb().unwrap();
            assert!((bounds.half_extents.x - length / 2.0).abs() < 0.1, "{length}");
            assert!(bounds.min().y > -0.01 && bounds.max().y < 1.2);
            assert!(mesh.indices().unwrap().len() / 3 < 700);
        }
    }
}
