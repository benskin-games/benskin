//! What is solid of each building: the bike stops there, and nowhere before it.

use avian3d::prelude::Collider;
use benskin_sim::map::BuildingKind;
use bevy::prelude::*;

use super::{FOOT, arena};

type Solid = (Vec3, Quat, Collider);

/// What is solid at the gate of the bus station: the middle and the width of its left pillar, and of
/// its right one together with the booth and the mast.
const GATE: [(f32, f32); 2] = [(-7.1, 1.4), (4.2, 5.6)];
/// The two sides of the gate tower of a market: how far their middles are from that of the tower, and
/// half the width and half the depth of each. Its roof is wider.
const MARKET_GATE: [f32; 2] = [-2.6, 2.6];
const MARKET_TOWER: Vec2 = Vec2::new(0.9, 2.4);
/// The long body of each ministry with flags: from its back to its front, seen from the middle of
/// its ground, in metres. The first one has its folded roof.
const LONG_BODIES: [(f32, f32); 2] = [(-10.6, 3.8), (-7.0, 7.6)];
/// Its stairs or its roof over the door: half their width, and where they end.
const LONG_DOOR: (f32, f32) = (5.6, 10.6);
/// Of each office behind railings: from the back to the front of the house, and the middle of the
/// railings.
const OFFICES: [((f32, f32), f32); 2] = [((-10.7, 4.1), 10.2), ((-10.6, 3.9), 9.9)];
/// From the middle of the gate to the first pillar, half the length of the railings and their height,
/// and how long an open leaf of the gate is.
const RAILINGS: (f32, f32, f32, f32) = (2.05, 13.3, 2.4, 2.0);
/// The booth of the guard: its middle, seen from the railings, and half its sides.
const BOOTH: (Vec2, Vec2) = (Vec2::new(4.1, -1.75), Vec2::new(0.95, 0.85));
/// How far from the middle of a round hall its blades stand, and from the middle of the carved poles
/// the kerb and the foot of the poles.
const HALL: f32 = 11.3;
const POLES: [(f32, f32); 2] = [(5.0, 0.5), (2.4, 10.6)];

/// The solid parts of this building. Its front looks towards `+z`.
pub(super) fn of(kind: BuildingKind, variant: u8, height: f32) -> Vec<Solid> {
    let (width, depth, _) = kind.size();
    let half = Vec2::new(width, depth) / 2.0;
    let wall = |x: f32, half_width: f32, (back, front): (f32, f32)| {
        boxed(Vec3::new(x - half_width, -FOOT, back), Vec3::new(x + half_width, height, front))
    };
    match kind {
        BuildingKind::Veranda => veranda(),
        BuildingKind::StadiumGate => arena::gate(),
        BuildingKind::Goal => arena::goal(),
        BuildingKind::Floodlight => arena::mast(),
        // The way through the gate stays free.
        BuildingKind::StationGate => {
            GATE.map(|(x, width)| wall(x, width / 2.0, (-half.y, half.y))).to_vec()
        }
        BuildingKind::MarketGate => {
            MARKET_GATE.map(|x| wall(x, MARKET_TOWER.x, (-MARKET_TOWER.y, MARKET_TOWER.y))).to_vec()
        }
        BuildingKind::MinistrySlab => {
            let body = LONG_BODIES[usize::from(variant % 2)];
            let (aside, end) = LONG_DOOR;
            vec![wall(0.0, half.x, body), wall(0.0, aside, (body.1, end))]
        }
        BuildingKind::MinistryOffice => {
            let (house, z) = OFFICES[usize::from(variant % 2)];
            let mut parts = vec![wall(0.0, half.x, house)];
            parts.extend(yard(z));
            parts
        }
        BuildingKind::CouncilHall => vec![round(HALL, height)],
        BuildingKind::CarvedPoles => POLES.map(|(radius, height)| round(radius, height)).to_vec(),
        _ => vec![wall(0.0, half.x, (-half.y, half.y))],
    }
}

fn boxed(low: Vec3, high: Vec3) -> Solid {
    let size = high - low;
    ((low + high) / 2.0, Quat::IDENTITY, Collider::cuboid(size.x, size.y, size.z))
}

/// The railings `z` metres in front of the middle, with an open gate, and the booth of the guard.
fn yard(z: f32) -> [Solid; 5] {
    let (gate, end, height, leaf) = RAILINGS;
    let part = |from: Vec2, to: Vec2| {
        boxed(Vec3::new(from.x, -FOOT, from.y), Vec3::new(to.x, height, to.y))
    };
    let (booth, sides) = (BOOTH.0 + Vec2::Y * z, BOOTH.1);
    let line = |from: f32, to: f32| part(Vec2::new(from, z - 0.2), Vec2::new(to, z + 0.2));
    let leaf = |x: f32| part(Vec2::new(x - 0.1, z - leaf), Vec2::new(x + 0.1, z - 0.2));
    [
        line(-end, -gate),
        line(gate, end),
        leaf(-gate - 0.1),
        leaf(gate + 0.1),
        part(booth - sides, booth + sides),
    ]
}

fn round(radius: f32, height: f32) -> Solid {
    let middle = Vec3::Y * (height - FOOT) / 2.0;
    (middle, Quat::IDENTITY, Collider::cylinder(radius, height + FOOT))
}

/// The walls, the floor, the ramps and the posts of the house with a veranda, where the model has
/// them. A bike goes up one ramp, along the wall behind the posts, and down the other ramp.
fn veranda() -> Vec<Solid> {
    /// Half the length of the house, and where its front wall and the edge of its floor are.
    const HOUSE: (f32, f32, f32) = (5.0, 1.3, 3.87);
    const FLOOR: f32 = 0.16;
    /// Where the ramps end.
    const RAMP: f32 = 6.1;
    const POSTS: ([f32; 4], f32, f32) = ([-4.85, -1.62, 1.62, 4.85], 3.73, 0.26);
    let (half, wall, edge) = HOUSE;
    let mut parts = vec![
        boxed(Vec3::new(-half, -FOOT, -3.82), Vec3::new(half, 4.0, wall)),
        boxed(Vec3::new(-half, -FOOT, wall), Vec3::new(half, FLOOR, edge)),
    ];
    parts.extend(POSTS.0.map(|x| {
        let (z, thick) = (POSTS.1, POSTS.2 / 2.0);
        boxed(Vec3::new(x - thick, 0.0, z - thick), Vec3::new(x + thick, 2.6, z + thick))
    }));
    for side in [-1.0, 1.0] {
        let corners = [wall, edge].into_iter().flat_map(|z| {
            [(half, FLOOR), (half, -FOOT), (RAMP, -FOOT), (RAMP, 0.0)]
                .map(|(x, y)| Vec3::new(side * x, y, z))
        });
        let ramp = Collider::convex_hull(&corners.collect::<Vec<_>>());
        parts.extend(ramp.map(|ramp| (Vec3::ZERO, Quat::IDENTITY, ramp)));
    }
    parts
}

#[cfg(test)]
mod tests {
    use avian3d::prelude::SimpleCollider;

    use super::*;

    #[test]
    fn nothing_solid_reaches_out_of_the_ground_of_a_building() {
        for kind in BuildingKind::ALL {
            // The ramps of the veranda end beside its own ground.
            let more = if kind == BuildingKind::Veranda { 0.1 } else { 0.01 };
            let (width, depth, height) = kind.size();
            for variant in 0..4 {
                for (middle, turn, shape) in of(kind, variant, height) {
                    let around = shape.aabb(middle, turn, 0.0);
                    let far = around.min.abs().max(around.max.abs());
                    let fits = far.x <= width / 2.0 + more && far.z <= depth / 2.0 + more;
                    assert!(fits, "{kind:?} {variant}: {around:?}");
                }
            }
        }
    }
}
