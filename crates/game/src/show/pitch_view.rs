//! The white lines on the pitch of the stadium. The shader of the ground draws its grass, but one
//! texel of the ground covers a metre, and a line is only a few centimetres wide.

use std::f32::consts::{PI, TAU};

use benskin_sim::arena::Arena;
use bevy::{light::NotShadowCaster, prelude::*};

use crate::{
    ground::Town,
    mirror::not_mirrored,
    soup::Soup,
    travel::{MapStage, OnEachMap},
    view::matte,
};

/// Old chalk.
const CHALK: Color = Color::srgb_u8(0xe9, 0xe6, 0xd6);
/// Half the width of a line, wider than in the rules: from a bike, a true one is hard to see.
const HALF: f32 = 0.08;
/// The ground of the pitch is level. The lines lie this much above it, so that both never flicker.
const ABOVE: f32 = 0.02;
/// The large and the small box in front of a goal: how deep it is, and half its width.
const BOXES: [(f32, f32); 2] = [(13.0, 16.0), (4.5, 7.5)];
/// Around the middle, and from the point of a penalty.
const CIRCLE: f32 = 7.5;
const PENALTY: f32 = 9.0;
/// Straight parts of a whole circle.
const PARTS: u8 = 36;

/// Marks the pitch.
pub struct PitchPlugin;

impl Plugin for PitchPlugin {
    fn build(&self, app: &mut App) {
        app.on_each_map(MapStage::Now, || mark);
    }
}

fn mark(
    mut commands: Commands,
    town: Res<Town>,
    meshes: Option<ResMut<Assets<Mesh>>>,
    materials: Option<ResMut<Assets<StandardMaterial>>>,
) {
    // A test may have nothing to draw with.
    let (Some(mut meshes), Some(mut materials)) = (meshes, materials) else { return };
    let Some(pitch) = Arena::of(&town.0.places).map(|it| it.pitch()) else { return };
    let (x, z) = pitch.middle();
    commands.spawn((
        Name::new("Lines of the pitch"),
        Mesh3d(meshes.add(lines(Vec2::from(pitch.size()) / 2.0).mesh())),
        MeshMaterial3d(materials.add(matte(Color::WHITE))),
        Transform::from_xyz(x, ABOVE, z),
        NotShadowCaster,
        not_mirrored(),
    ));
}

/// Every line, around the middle of a pitch of this half size.
fn lines(half: Vec2) -> Soup {
    let at = |x: f32, z: f32| Vec2::new(x, z);
    let mut ways: Vec<Vec<Vec2>> = vec![
        vec![-half, at(half.x, -half.y), half, at(-half.x, half.y), -half],
        vec![at(0.0, -half.y), at(0.0, half.y)],
        arc(Vec2::ZERO, CIRCLE, 0.0, TAU),
    ];
    for side in [-1.0, 1.0] {
        for (deep, wide) in BOXES {
            let (line, front) = (side * half.x, side * (half.x - deep));
            ways.push(vec![at(line, -wide), at(front, -wide), at(front, wide), at(line, wide)]);
        }
        // The part of the circle around the point that is outside the large box.
        let spread = ((BOXES[0].0 - PENALTY) / CIRCLE).acos();
        let towards = if side > 0.0 { PI } else { 0.0 };
        ways.push(arc(at(side * (half.x - PENALTY), 0.0), CIRCLE, towards - spread, 2.0 * spread));
        let point = at(side * (half.x - PENALTY), 0.0);
        ways.push(vec![point - Vec2::X * HALF, point + Vec2::X * HALF]);
    }
    let chalk = CHALK.to_linear().to_f32_array();
    let parts = ways.iter().flat_map(|way| way.windows(2)).flat_map(|ends| {
        let along = (ends[1] - ends[0]).normalize_or_zero() * HALF;
        // Each part ends half a line later, so that corners are whole.
        let (from, to) = (ends[0] - along, ends[1] + along);
        let aside = along.perp();
        let [a, b, c, d] = [from - aside, from + aside, to + aside, to - aside]
            .map(|it| Vec3::new(it.x, 0.0, it.y));
        [([a, b, c], chalk), ([a, c, d], chalk)]
    });
    Soup::flat(parts)
}

/// Points on a circle, from one angle over another one.
fn arc(middle: Vec2, far: f32, from: f32, over: f32) -> Vec<Vec2> {
    let count = (f32::from(PARTS) * over / TAU).ceil().max(1.0);
    (0..=count as u8)
        .map(|part| middle + far * Vec2::from_angle(from + over * f32::from(part) / count))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_lines_come_back_when_the_player_comes_back_to_the_town() {
        let mut app = App::new();
        app.add_plugins(PitchPlugin)
            .init_resource::<Town>()
            .init_resource::<Assets<Mesh>>()
            .init_resource::<Assets<StandardMaterial>>();
        app.update();
        let mut drawn = app.world_mut().query_filtered::<Entity, With<Mesh3d>>();
        let lines = drawn.single(app.world()).unwrap();
        // They leave with their map.
        app.world_mut().despawn(lines);
        app.world_mut().run_schedule(MapStage::Now);
        assert_eq!(drawn.iter(app.world()).count(), 1);
    }

    #[test]
    fn the_lines_face_up_and_stay_on_the_pitch() {
        let half = Vec2::new(42.0, 26.0);
        let mesh = lines(half).mesh();
        let read = |name| mesh.attribute(name).unwrap().as_float3().unwrap().to_vec();
        assert!(read(Mesh::ATTRIBUTE_NORMAL).iter().all(|normal| normal[1] > 0.9));
        let edge = half + HALF + 0.001;
        let is_on_it = |at: &[f32; 3]| at[0].abs() <= edge.x && at[2].abs() <= edge.y;
        assert!(read(Mesh::ATTRIBUTE_POSITION).iter().all(is_on_it));
        let triangles = mesh.indices().unwrap().len() / 3;
        assert!(triangles < 200, "{triangles} triangles");
    }
}
