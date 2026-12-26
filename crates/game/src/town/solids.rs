//! What is solid of each building: the bike and the driver stop there, and nowhere before it. Whoever
//! sees a way into a yard, under a roof or between two pillars can take it.

use std::f32::consts::FRAC_PI_2;

use avian3d::prelude::Collider;
use benskin_sim::map::BuildingKind;
use bevy::prelude::*;

use super::{FOOT, arena, campus, quarry};
use crate::parts::{WORKSHOP_BEHIND, WORKSHOP_SIZE};

mod plans;
mod roots;

/// A solid part, seen from the origin of its building.
pub(crate) type Solid = (Vec3, Quat, Collider);

/// How long the slope up to a floor is, for each metre of its height. Half of it lies outside of the
/// edge that the player sees. A steeper one stops a slow bike.
const SLOPE: f32 = 5.0;

/// A part of a building seen from above, from its left, right, back and front ends, and up to its top.
type Block = [f32; 5];
/// As high as the building.
const UP: f32 = f32::INFINITY;

/// Where a building is solid. Its front looks towards `+z`.
#[derive(Clone, Copy, Default)]
struct Plan {
    /// Its floors, which a bike rides on.
    floors: &'static [Block],
    /// Its walls, and what stands inside or before it.
    blocks: &'static [Block],
    /// The middles of its thin posts, and half their thickness.
    posts: (&'static [(f32, f32)], f32),
    /// What hangs over the head of a rider: here the last number is its lower side.
    over: &'static [Block],
}

/// The solid parts of this building. Its front looks towards `+z`.
pub(crate) fn of(kind: BuildingKind, variant: u8, height: f32) -> Vec<Solid> {
    match kind {
        BuildingKind::Veranda => veranda(),
        BuildingKind::CampusGate => campus::gate(),
        BuildingKind::MushroomRoofs => campus::benches(),
        BuildingKind::StadiumGate => arena::gate(),
        BuildingKind::Goal => arena::goal(),
        BuildingKind::Floodlight => arena::mast(),
        BuildingKind::MarketHall => market_hall(height),
        BuildingKind::Monument => monument(height),
        BuildingKind::RiderMonument => on_a_round_foot((4.4, 0.14), 3.65, height),
        BuildingKind::DrumMonument => drums(height),
        BuildingKind::CouncilHall => council_hall(height),
        // The kerb, the plants, and the feet of the poles.
        BuildingKind::CarvedPoles => [(5.0, 0.5), (4.6, 1.8), (2.4, height)]
            .map(|(far, top)| round(Vec2::ZERO, far, top))
            .to_vec(),
        // The wave under the boat, and the foot of the statue at the market.
        BuildingKind::FisherStatue => vec![round(Vec2::new(-0.6, 0.0), 1.7, height)],
        BuildingKind::TraderStatue => vec![round(Vec2::ZERO, 1.07, height)],
        BuildingKind::OldBaobab => roots::baobab(height),
        BuildingKind::KapokTree => roots::kapok(height),
        // Their leaves give way.
        BuildingKind::CocoaTree => vec![round(Vec2::ZERO, 0.2, height)],
        BuildingKind::BananaTree => vec![round(Vec2::new(-0.13, 0.0), 0.25, height)],
        BuildingKind::Lighthouse => {
            let door = block([-0.6, 0.6, 1.2, 1.72, 2.2]);
            vec![round(Vec2::new(0.0, -0.3), 1.7, height), door]
        }
        BuildingKind::Scrapyard => {
            let mut parts = built(&plans::SCRAPYARD, height);
            parts.extend(plans::OLD_BIKES.map(|(from, to)| old_bike(from.into(), to.into())));
            parts
        }
        BuildingKind::LyceeGate => {
            let leaf = open_leaf(Vec2::new(-2.68, -1.0), 2.6, 1.25);
            let gate = plans::of(kind, variant).map(|plan| built(plan, height));
            gate.into_iter().flatten().chain([leaf]).collect()
        }
        BuildingKind::Hospital => {
            let house = plans::of(kind, variant).map(|plan| built(plan, height));
            house.into_iter().flatten().chain(plans::RAMPS.into_iter().filter_map(ramp)).collect()
        }
        BuildingKind::RoundChurch => {
            let floor = round_floor(Vec2::new(1.87, -0.85), 11.1, 23, 0.59);
            built(&plans::ROUND_CHURCH, height).into_iter().chain(floor).collect()
        }
        BuildingKind::WaterTower => {
            const FLOOR: (Vec2, f32, f32) = (Vec2::new(-0.06, 0.0), 3.4, 0.35);
            let (middle, radius, top) = FLOOR;
            let floor = round_floor(middle, radius, 23, top);
            built(&plans::WATER_TOWER, height).into_iter().chain(floor).collect()
        }
        _ => plans::of(kind, variant).map_or_else(
            || {
                let (width, depth, _) = kind.size();
                let (x, z) = (width / 2.0, depth / 2.0);
                vec![block([-x, x, -z, z, height])]
            },
            |plan| built(plan, height).into_iter().chain(quarry::slopes(kind)).collect(),
        ),
    }
}

/// The solid parts of the repair shop. Its origin is in the middle of its box, and it looks towards
/// the main street.
pub(crate) fn workshop() -> Vec<Solid> {
    let turn = Quat::from_rotation_y(FRAC_PI_2);
    let parts = built(&plans::WORKSHOP, WORKSHOP_SIZE.y).into_iter();
    let place =
        |at: Vec3| turn * (at - Vec3::Z * WORKSHOP_BEHIND) - Vec3::Y * WORKSHOP_SIZE.y / 2.0;
    parts.map(|(at, its_turn, shape)| (place(at), turn * its_turn, shape)).collect()
}

fn built(plan: &Plan, height: f32) -> Vec<Solid> {
    let up = |[left, right, back, front, top]: Block| [left, right, back, front, top.min(height)];
    let (posts, half) = plan.posts;
    let floors = plan.floors.iter().filter_map(|&it| floor(it));
    let blocks = plan.blocks.iter().map(|&it| block(up(it)));
    let posts = posts
        .iter()
        .map(|&(x, z)| block(up([x - half, x + half, z - half, z + half, plans::POST])));
    let over = plan.over.iter().map(|&[left, right, back, front, from]| {
        boxed(Vec3::new(left, from, back), Vec3::new(right, height, front))
    });
    floors.chain(blocks).chain(posts).chain(over).collect()
}

fn block([left, right, back, front, top]: Block) -> Solid {
    boxed(Vec3::new(left, -FOOT, back), Vec3::new(right, top, front))
}

fn boxed(low: Vec3, high: Vec3) -> Solid {
    let size = high - low;
    ((low + high) / 2.0, Quat::IDENTITY, Collider::cuboid(size.x, size.y, size.z))
}

/// A floor whose edges slope down to the ground on every side.
fn floor([left, right, back, front, top]: Block) -> Option<Solid> {
    let corners = [(left, back), (left, front), (right, back), (right, front)].map(Vec2::from);
    let middle = Vec2::new(left + right, back + front) / 2.0;
    let aside = |it: Vec2| SLOPE / 2.0 * top * (it - middle).signum();
    slab(&corners.map(|it| (it - aside(it), it + aside(it))), 0.0, top)
}

/// A ramp that goes down towards the front, from its top at the back.
fn ramp([left, right, back, front, top]: Block) -> Option<Solid> {
    let sides = [left, right].into_iter().flat_map(|x| {
        [(back, top), (back, -FOOT), (front, 0.0), (front, -FOOT)].map(|(z, y)| Vec3::new(x, y, z))
    });
    let hull = Collider::convex_hull(&sides.collect::<Vec<_>>())?;
    Some((Vec3::ZERO, Quat::IDENTITY, hull))
}

/// A flat top over these corners, with sides that go down to the second ones at this height, and from
/// there straight into the earth.
fn slab(corners: &[(Vec2, Vec2)], low: f32, top: f32) -> Option<Solid> {
    let points = corners.iter().flat_map(|&(inner, outer)| {
        [inner.extend(top).xzy(), outer.extend(low).xzy(), outer.extend(low - FOOT).xzy()]
    });
    let hull = Collider::convex_hull(&points.collect::<Vec<_>>())?;
    Some((Vec3::ZERO, Quat::IDENTITY, hull))
}

/// Points on an arc around `middle`, from `+x` over `+z`, this many steps of 15 degrees long.
fn arc(middle: Vec2, radius: f32, steps: u8) -> impl Iterator<Item = Vec2> {
    let angle = |step: u8| (15.0 * f32::from(step)).to_radians();
    (0..=steps).map(move |step| middle + radius * Vec2::from_angle(angle(step)))
}

/// A round floor with a slope all around.
fn round_floor(middle: Vec2, radius: f32, steps: u8, top: f32) -> Option<Solid> {
    let aside = SLOPE / 2.0 * top;
    let edge = arc(middle, radius - aside, steps).zip(arc(middle, radius + aside, steps));
    slab(&edge.collect::<Vec<_>>(), 0.0, top)
}

/// One of the old bikes of the scrapyard, from wheel to wheel.
fn old_bike(from: Vec2, to: Vec2) -> Solid {
    const THICK: f32 = 0.35;
    const HIGH: f32 = 0.9;
    let (middle, along) = (from.midpoint(to), to - from);
    let shape = Collider::cuboid(along.length(), HIGH, THICK);
    (middle.extend(HIGH / 2.0).xzy(), Quat::from_rotation_y((-along.y).atan2(along.x)), shape)
}

/// A leaf of a gate that is open by this angle, as wide as this, from its hinge towards the front.
fn open_leaf(hinge: Vec2, width: f32, angle: f32) -> Solid {
    const THICK: f32 = 0.1;
    const HIGH: f32 = 2.5;
    let turn = Quat::from_rotation_y(-angle);
    let middle = hinge.extend((HIGH - FOOT) / 2.0).xzy() + turn * Vec3::X * width / 2.0;
    (middle, turn, Collider::cuboid(width, HIGH + FOOT, THICK))
}

/// The half-round hall, and the way under its arches: between its wall and its pillars.
fn market_hall(height: f32) -> Vec<Solid> {
    /// The middle of its straight back, which is a little thicker than its round wall.
    const MIDDLE: Vec2 = Vec2::new(0.0, -6.91);
    const FLOOR: (f32, f32) = (14.0, 0.22);
    const WALL: f32 = 11.6;
    /// The middle of each pillar is on this arc. It is this long and this wide.
    const PILLARS: (f32, Vec2) = (12.5, Vec2::new(1.05, 0.34));
    /// The first floor starts here, over the arches, and its wall is this far out.
    const OVER: (f32, f32) = (2.9, 13.1);
    let half = |radius: f32, low: f32, top: f32| {
        let edge: Vec<_> = arc(MIDDLE, radius, 12).map(|it| (it, it)).collect();
        slab(&edge, low, top)
    };
    let (far, size) = PILLARS;
    let pillars = arc(Vec2::ZERO, 1.0, 12).map(|out| {
        let turn = Quat::from_rotation_y((-out.y).atan2(out.x));
        let shape = Collider::cuboid(size.x, OVER.0 + FOOT, size.y);
        ((MIDDLE + far * out).extend((OVER.0 - FOOT) / 2.0).xzy(), turn, shape)
    });
    let solids = [
        round_floor(MIDDLE, FLOOR.0, 12, FLOOR.1),
        half(WALL, 0.0, height),
        half(OVER.1, OVER.0 + FOOT, height),
        Some(block([-2.5, 2.5, -7.41, MIDDLE.y, UP.min(height)])),
    ];
    solids.into_iter().flatten().chain(pillars).collect()
}

/// The round wall, twelve blades of concrete around it, and two pots with plants beside the door.
fn council_hall(height: f32) -> Vec<Solid> {
    const MIDDLE: Vec2 = Vec2::new(0.0, -0.2);
    const WALL: f32 = 6.8;
    /// The middle of each blade is this far out. It is this long and this wide.
    const BLADES: (f32, Vec2) = (10.15, Vec2::new(1.6, 0.7));
    const POTS: [Vec2; 2] = [Vec2::new(-6.6, 3.8), Vec2::new(6.6, 3.8)];
    let (far, size) = BLADES;
    let blades = arc(Vec2::ZERO, 1.0, 23).skip(1).step_by(2).map(|out| {
        let turn = Quat::from_rotation_y((-out.y).atan2(out.x));
        let shape = Collider::cuboid(size.x, height + FOOT, size.y);
        ((MIDDLE + far * out).extend((height - FOOT) / 2.0).xzy(), turn, shape)
    });
    let pots = POTS.map(|at| round(at, 0.75, 1.6));
    blades.chain([round(MIDDLE, WALL, height)]).chain(pots).collect()
}

/// Something round that stands on the ground.
fn round(at: Vec2, radius: f32, top: f32) -> Solid {
    let middle = at.extend((top - FOOT) / 2.0).xzy();
    (middle, Quat::IDENTITY, Collider::cylinder(radius, top + FOOT))
}

/// The round steps, the foot of the monument, and three stones.
fn monument(height: f32) -> Vec<Solid> {
    const STONES: [(f32, f32); 3] = [(-3.76, -0.53), (0.33, 3.59), (1.4, -3.61)];
    let mut parts = on_a_round_foot((4.6, 0.33), 2.45, height);
    parts.extend(STONES.map(|at| round(at.into(), 0.3, 0.7)));
    parts
}

/// A monument on a round foot, with a step around it of this radius and height.
fn on_a_round_foot(step: (f32, f32), foot: f32, height: f32) -> Vec<Solid> {
    let step = round_floor(Vec2::ZERO, step.0, 23, step.1);
    step.into_iter().chain([round(Vec2::ZERO, foot, height)]).collect()
}

/// The four drums as one block with twelve corners, on a round foot with a step around it.
fn drums(height: f32) -> Vec<Solid> {
    const AROUND: [(f32, f32); 12] = [
        (3.77, 0.47),
        (2.32, 2.98),
        (1.38, 3.53),
        (-1.16, 3.53),
        (-2.81, 2.57),
        (-3.16, 1.97),
        (-3.16, 1.0),
        (-1.85, -1.0),
        (0.2, -2.25),
        (1.75, -2.25),
        (3.37, -1.31),
        (3.77, -0.61),
    ];
    let mut parts = on_a_round_foot((4.57, 0.14), 3.85, 0.48);
    parts.extend(slab(&AROUND.map(|it| (it.into(), it.into())), 0.0, height));
    parts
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
