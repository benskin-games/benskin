//! What grows on one square of the forest.

use benskin_sim::{
    forest::{Forest, Tree},
    quality::Level,
    relief::Relief,
};
use bevy::prelude::*;

use super::{SQUARE, area_of, steps_at};
use crate::{
    flora::{Detail, Net, Stand, Thicket, holds},
    ground::Piece,
    view::SeenGround,
};

/// From one place for grass or a bush to the next, in metres.
const UNDERGROWTH: f32 = SQUARE / 24.0;

/// Only one in so many places, in each direction, holds something. All of these hold something up close
/// too.
fn stride(detail: Detail) -> u16 {
    match detail {
        Detail::Best | Detail::Good => 1,
        Detail::Some => 2,
        Detail::Far => 4,
    }
}

/// From one place for a young tree to the next, in metres.
const SAPLINGS: f32 = 3.2;

/// Everything that grows on a square, around its middle, on the metres of the country, for a camera
/// about here.
pub(super) fn grown(
    forest: &Forest,
    relief: &Relief,
    pieces: &[Piece],
    (net, (column, row)): (Net, (i32, i32)),
    stand: &Stand,
    (level, camera): (Level, Vec2),
) -> Thicket {
    let area = area_of((column, row));
    let on_map = net.part(&area);
    let seen = SeenGround::within(relief, pieces, &on_map);
    let middle = Vec2::from(area.middle());
    let foot = |at: Vec2| {
        let (away, on_map) = (at - middle, net.back(at));
        Vec3::new(away.x, seen.height(on_map.x, on_map.y), away.y)
    };
    let steps_from = |at: Vec2| steps_at(level, camera.distance(at));
    let mut thicket = Thicket::default();
    for tree in forest.trees(&on_map) {
        let at = net.out(tree.at.into());
        if !holds(&area, at) {
            continue;
        }
        let tree = Tree { turn: net.turned(tree.turn), ..tree };
        for step in steps_from(at) {
            thicket.tree(&tree, foot(at), stand, step);
        }
    }
    let part = forest.within(&on_map);
    let undergrowth = |at: Vec2| {
        let at = net.back(at);
        (part.undergrowth(at.x, at.y), part.light(at.x, at.y))
    };
    let seed = u64::from(column.cast_unsigned()) << 32 | u64::from(row.cast_unsigned());
    // What grows at a place is the same in every step of detail.
    let of_place = |place: u16, kind: u64| {
        let mut rng = fastrand::Rng::with_seed(seed ^ (u64::from(place) << 48) ^ kind);
        rng.u64(..);
        rng
    };
    let count = (SQUARE / UNDERGROWTH).round() as u16;
    let nearest = steps_at(level, area.distance(camera.x, camera.y));
    let nearest = nearest.map(|it| stride(it.1)).min().unwrap_or(1);
    let is_one_of = |place: u16, stride: u16| {
        (place % count).is_multiple_of(stride) && (place / count).is_multiple_of(stride)
    };
    for place in (0..count * count).filter(|it| is_one_of(*it, nearest)) {
        let mut rng = of_place(place, 0x6a55);
        let x = area.low.0 + (f32::from(place % count) + rng.f32()) * UNDERGROWTH;
        let z = area.low.1 + (f32::from(place / count) + rng.f32()) * UNDERGROWTH;
        let at = Vec2::new(x, z);
        let (thick, light) = undergrowth(at);
        // In the shade, less grows.
        if rng.f32() < thick * (0.45 + 0.55 * light) {
            for step in steps_from(at).filter(|it| is_one_of(place, stride(it.1))) {
                thicket.undergrowth(foot(at), (thick, light), step, &mut rng.clone());
            }
        }
    }
    let count = (SQUARE / SAPLINGS) as u16;
    for place in 0..count * count {
        let mut rng = of_place(place, 0x5a91);
        let along = |step: u16, share: f32| (f32::from(step) + share) * SQUARE / f32::from(count);
        let x = area.low.0 + along(place % count, rng.f32());
        let z = area.low.1 + along(place / count, rng.f32());
        let at = Vec2::new(x, z);
        let (thick, light) = undergrowth(at);
        if rng.f32() < thick * (1.0 - light) {
            for step in steps_from(at) {
                thicket.sapling(foot(at), step, &mut rng.clone());
            }
        }
    }
    thicket
}
