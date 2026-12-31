//! What a driver sees in front of the car: everything solid on its way, and the cars that come onto it.

use avian3d::prelude::*;
use benskin_sim::cars::{BESIDE, InFront, Lane, SEES};
use bevy::prelude::*;

use super::{FEELER, Passed};

/// The feeler looks straight on, and the way of the car may bend. What it touches further than this outside of
/// the way is beside it, in metres.
const OUTSIDE: f32 = 0.1;
/// So many things beside the way are passed over in one step.
const BESIDE_THE_WAY: u8 = 6;
/// Two cars go the same way when the cosine of the angle between them is more than this.
const SAME_WAY: f32 = 0.5;

/// Two cars block each other when their middles are nearer than this, in metres.
const BLOCKS: f32 = 9.0;

/// A car that drives, as the others see it.
#[derive(Debug, Clone, Copy)]
pub(super) struct Other {
    pub(super) entity: Entity,
    pub(super) at: Vec3,
    pub(super) turned: Quat,
    pub(super) speed: f32,
    /// Whether it stands for so long that a car that blocks it has to go on.
    pub(super) gives_up: bool,
    /// Half its width and half its length.
    pub(super) half: Vec2,
}

impl Other {
    /// Which way it looks.
    pub(super) fn way(&self) -> Vec3 {
        self.turned * Vec3::Z
    }
}

/// The first solid thing on the way of this car, if there is one. `moves` says how fast a thing that is not a
/// car goes.
pub(super) fn feels(
    (space, passed): (&SpatialQuery, &Query<(), Passed>),
    (car, lane): (&Other, &Lane),
    others: &[Other],
    moves: impl Fn(Entity) -> Vec3,
) -> Option<InFront> {
    let Other { entity, at, turned, half, .. } = *car;
    let way = car.way();
    let (low, high, long) = FEELER;
    let feeler = Collider::cuboid(2.0 * (half.x + BESIDE), high, long);
    let ahead = Dir3::new(way).ok()?;
    // It starts inside the car, which it does not feel. Nor does it feel a car that is further behind: when two
    // cars meet, only the last one waits.
    let from = at + way * (half.y - long / 2.0) + Vec3::Y * (low + high / 2.0);
    let is_behind = |it: &&Other| (it.at - at).dot(way) < 0.0 || lets_pass(it, car);
    let mut beside: Vec<Entity> = others.iter().filter(is_behind).map(|it| it.entity).collect();
    beside.push(entity);
    for _ in 0..BESIDE_THE_WAY {
        let hit = space.cast_shape_predicate(
            &feeler,
            from,
            turned,
            ahead,
            &ShapeCastConfig::from_max_distance(SEES),
            &SpatialQueryFilter::default(),
            &|it| !beside.contains(&it) && !passed.contains(it),
        )?;
        if lane.locate(hit.point1.xz().into()).1 > half.x + BESIDE + OUTSIDE {
            beside.push(hit.entity);
            continue;
        }
        let other = others.iter().find(|it| it.entity == hit.entity);
        let speed = other.map_or_else(|| moves(hit.entity), |it| it.way() * it.speed).dot(way);
        return Some(InFront { gap: hit.distance, speed, is_expected: other.is_some() });
    }
    None
}

/// Whether the first car stands for long because the second one is in its way, and the second one is the one
/// that goes on. Two cars that turn towards each other would both stand there for ever.
fn lets_pass(stands: &Other, car: &Other) -> bool {
    let to_it = car.at - stands.at;
    let is_blocked = to_it.length() < BLOCKS && to_it.dot(stands.way()) > 0.0;
    let crosses = car.way().dot(stands.way()) < SAME_WAY;
    // Where two roads join, both may look nearly the same way, each with the other one in front.
    let blocks_each_other = to_it.dot(car.way()) < 0.0;
    let has_to_go = crosses || blocks_each_other;
    stands.gives_up && is_blocked && has_to_go && car.entity < stands.entity
}

/// The cars that this one meets on its way after a bend, where the feeler does not look. One that already
/// touches it goes first.
pub(super) fn joins<'a>(
    (car, lane): (&'a Other, &'a Lane),
    others: &'a [Other],
) -> impl Iterator<Item = InFront> + 'a {
    let along = lane.locate(car.at.xz().into()).0;
    let near = others.iter().filter(|it| it.entity != car.entity && it.at.distance(car.at) < SEES);
    near.filter_map(move |other| {
        let (there, aside) = lane.locate(other.at.xz().into());
        let ahead = (there - along) * lane.towards;
        let goes = other.way().xz().dot(Vec2::from(lane.ahead(there)));
        let meets = ahead > 0.0 && aside < car.half.x + other.half.x && goes > SAME_WAY;
        let gap = ahead - car.half.y - other.half.y;
        let speed = if gap < 0.0 { 0.0 } else { other.speed };
        meets.then_some(InFront { gap, speed, is_expected: true })
    })
}
