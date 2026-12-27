//! The cattle market, the dryers and the banana shed from far. The game shows these pieces together
//! with the models, so each piece lies inside its model.

use benskin_sim::map::BuildingKind;
use bevy::prelude::*;

use super::Look;

const SHEETS: Color = Color::srgb_u8(0x9f, 0xa8, 0xab);
const POLE: Color = Color::srgb_u8(0xa0, 0x74, 0x55);
const CEMENT: Color = Color::srgb_u8(0xbf, 0xb9, 0xac);
const WALL: Color = Color::srgb_u8(0xea, 0xdf, 0xc8);
const EARTH: Color = Color::srgb_u8(0xbb, 0x74, 0x49);
const HAY: Color = Color::srgb_u8(0xe0, 0xb4, 0x78);
const BEANS: Color = Color::srgb_u8(0x67, 0x33, 0x1c);
const PLANK: Color = Color::srgb_u8(0xbe, 0x96, 0x69);
const STATUE: Color = Color::srgb_u8(0xdb, 0xd4, 0xc2);
/// How thick a slope of a roof is from far, in metres.
const THIN: f32 = 0.02;

/// The middle and the size of a box, and its colour.
type Filled = (Vec3, Vec3, Option<Color>);
/// A box that leans.
type Leaning = (Transform, Vec3, Color);

/// How many triangles the two farther looks may have. The first is that of
/// their light copies: with fewer, the game joins the poles of a gate into one plank, and the roofs
/// lose their sheets. The second is that of the pieces in this file.
pub(super) fn most_from_afar(kind: BuildingKind) -> Option<[usize; 2]> {
    match kind {
        BuildingKind::CattleShed | BuildingKind::CocoaDryer | BuildingKind::BananaShed => {
            Some([3_000, 192])
        }
        BuildingKind::CattlePen | BuildingKind::CattleRamp => Some([1_500, 192]),
        BuildingKind::ZebuStatue => Some([400, 144]),
        _ => None,
    }
}

/// The posts, the floors and the walls.
pub(super) fn frame(kind: BuildingKind) -> Vec<Filled> {
    match kind {
        BuildingKind::CattlePen => pen(),
        BuildingKind::CattleShed => shed(),
        BuildingKind::CattleRamp => ramp(),
        BuildingKind::CocoaDryer => dryer(),
        BuildingKind::BananaShed => banana_shed(),
        BuildingKind::ZebuStatue => statue(),
        _ => Vec::new(),
    }
}

impl Look {
    /// The slopes of its roof or its way up, which no upright box can stand in for. They show with
    /// its [`frame`](Look::frame).
    pub(crate) fn slopes(self) -> Vec<Leaning> {
        let Self::Building(kind, _) = self else { return Vec::new() };
        match kind {
            // Just under the sheets, so that nobody sees them from above.
            BuildingKind::CattleShed => roof(0.0, 6.55, &[(3.9, 2.72), (0.0, 4.12)]),
            BuildingKind::CocoaDryer => roof(-2.33, 2.4, &[(1.55, 1.78), (0.0, 2.83)]),
            BuildingKind::BananaShed => roof(0.0, 7.0, &[(4.2, 3.5), (2.98, 4.69), (0.0, 5.2)]),
            BuildingKind::CattleRamp => way_up(),
            _ => Vec::new(),
        }
    }
}

/// A box between these corners.
fn filled(x: (f32, f32), y: (f32, f32), z: (f32, f32), color: Color) -> Filled {
    let (low, high) = (Vec3::new(x.0, y.0, z.0), Vec3::new(x.1, y.1, z.1));
    (low.midpoint(high), high - low, Some(color))
}

/// A square post around this place.
fn post((x, z): (f32, f32), up: (f32, f32), thick: f32) -> Filled {
    let half = thick / 2.0;
    filled((x - half, x + half), up, (z - half, z + half), POLE)
}

/// Both sides of a roof around `x`: how far each edge is from its ridge, and how high it is.
fn roof(x: f32, half: f32, edges: &[(f32, f32)]) -> Vec<Leaning> {
    let slope = |side: f32, from: (f32, f32), to: (f32, f32)| {
        let (from, to) = (Vec2::new(from.0 * side, from.1), Vec2::new(to.0 * side, to.1));
        let (middle, along) = (from.midpoint(to), to - from);
        let place = Transform::from_xyz(x, middle.y, middle.x)
            .with_rotation(Quat::from_rotation_x(-(along.y / along.x).atan()));
        (place, Vec3::new(2.0 * half, THIN, along.length()), SHEETS)
    };
    let sides = [-1.0, 1.0].into_iter();
    sides.flat_map(|side| edges.windows(2).map(move |it| slope(side, it[0], it[1]))).collect()
}

/// The fence with its gate, and the heap of hay.
fn pen() -> Vec<Filled> {
    let mut parts = vec![filled((-2.7, -1.7), (0.05, 0.5), (-2.1, -1.4), HAY)];
    for y in [0.82, 1.24] {
        let up = (y - 0.02, y + 0.02);
        parts.extend([
            filled((-3.9, 3.9), up, (-3.25, -3.21), POLE),
            filled((-3.9, 3.9), up, (2.95, 2.99), POLE),
            filled((-3.95, -3.91), up, (-3.2, 3.2), POLE),
            filled((3.91, 3.95), up, (-3.2, 3.2), POLE),
        ]);
    }
    let corners = [(-3.8, -3.1), (3.8, -3.1), (-3.8, 3.1), (3.8, 3.1), (-0.95, 3.1), (0.95, 3.1)];
    parts.extend(corners.map(|at| post(at, (0.05, 1.35), 0.09)));
    parts
}

/// The floor, the posts and the half walls under the roof.
fn shed() -> Vec<Filled> {
    let mut parts = vec![
        filled((-6.2, 6.2), (0.03, 0.15), (-3.4, 3.4), CEMENT),
        filled((-5.9, 5.9), (0.15, 1.24), (-2.9, -2.83), WALL),
    ];
    for x in [-5.8, 0.0, 5.8] {
        parts.push(filled((x - 0.05, x + 0.05), (0.15, 1.2), (-2.75, 2.8), WALL));
        parts.extend([-3.05, 3.05].map(|z| post((x, z), (0.15, 2.9), 0.12)));
    }
    parts
}

/// Under the end of the way up, and the rails beside it.
fn ramp() -> Vec<Filled> {
    let mut parts = vec![filled((0.9, 2.5), (0.03, 1.1), (-0.9, 0.9), EARTH)];
    for z in [-1.0, 1.0] {
        parts.push(filled((0.85, 2.6), (2.45, 2.49), (z - 0.02, z + 0.02), POLE));
        let posts = [(-2.65, 1.35), (0.05, 2.2), (2.5, 2.4)];
        parts.extend(posts.map(|(x, high)| post((x, 1.15 * z), (0.05, high), 0.09)));
    }
    parts
}

/// The way up itself and its upper rails.
fn way_up() -> Vec<Leaning> {
    let turn = Quat::from_rotation_z((1.15_f32 / 3.7).atan());
    let at = |y, z| Transform::from_xyz(-0.95, y, z).with_rotation(turn);
    let rail = |z| (at(1.815, z), Vec3::new(3.7, 0.04, 0.04), POLE);
    vec![(at(0.42, 0.0), Vec3::new(3.5, 0.2, 1.8), EARTH), rail(-1.01), rail(1.01)]
}

/// The two trays full of beans, the empty one under the roof, and the posts.
fn dryer() -> Vec<Filled> {
    let mut parts = vec![
        filled((0.35, 4.65), (1.04, 1.085), (-1.18, 1.18), BEANS),
        filled((-4.1, -0.1), (1.045, 1.06), (-1.18, 1.18), PLANK),
    ];
    for z in [-1.15, 1.15] {
        parts.extend([-4.33, -1.36].map(|x| post((x, z), (0.05, 1.8), 0.09)));
        parts.extend([1.6, 4.57].map(|x| post((x, z), (0.05, 0.78), 0.09)));
    }
    parts
}

/// The floor, the posts, the wall and the two basins under the round roof.
fn banana_shed() -> Vec<Filled> {
    let mut parts = vec![
        filled((-6.8, 6.8), (0.03, 0.18), (-4.1, 4.1), CEMENT),
        filled((-6.1, 6.1), (0.18, 1.28), (-3.43, -3.37), WALL),
        filled((-5.1, -2.1), (0.18, 0.7), (-1.65, -0.1), CEMENT),
        filled((-0.8, 2.2), (0.18, 0.7), (-1.65, -0.1), CEMENT),
    ];
    for x in [-6.25, -2.08, 2.08, 6.25] {
        parts.extend([-3.6, 3.6].map(|z| {
            let (at, size, _) = post((x, z), (0.18, 3.45), 0.1);
            (at, size, Some(SHEETS))
        }));
    }
    parts
}

/// The steps, the column, and the zebu that one knows the market by.
fn statue() -> Vec<Filled> {
    let mut parts = vec![
        filled((-2.1, 2.1), (0.03, 0.28), (-1.6, 1.6), CEMENT),
        filled((-1.4, 1.4), (0.3, 3.9), (-0.9, 0.9), WALL),
        filled((-1.6, 1.6), (3.93, 4.15), (-1.0, 1.0), CEMENT),
        filled((-1.7, 1.0), (5.7, 6.85), (-0.3, 0.22), STATUE),
        filled((0.45, 0.9), (6.85, 7.25), (-0.15, 0.15), STATUE),
        filled((0.9, 2.0), (6.35, 6.95), (-0.2, 0.15), STATUE),
        filled((1.75, 1.85), (7.0, 7.2), (-0.35, 0.5), STATUE),
    ];
    let legs = [(-2.15, -0.42), (-2.1, 0.3), (0.56, -0.38), (0.5, 0.15)];
    parts.extend(legs.map(|at| {
        let (at, size, _) = post(at, (4.2, 5.8), 0.1);
        (at, size, Some(STATUE))
    }));
    parts
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_roof_leans_down_from_its_ridge_on_both_sides() {
        for (place, size, _) in Look::Building(BuildingKind::CattleShed, 0).slopes() {
            let edges = [-0.5, 0.5].map(|end| place.transform_point(Vec3::Z * size.z * end));
            for edge in edges {
                let high = if edge.z.abs() < 0.1 { 4.12 } else { 2.72 };
                assert!((edge.y - high).abs() < 0.01, "{edge}");
            }
        }
    }
}
