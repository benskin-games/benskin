//! The line of the bank around ground that ends in open land. The border of the ground goes in steps
//! along its squares. The bank goes round the corners in a bend, always on the inner side.

use std::collections::HashMap;

use benskin_sim::map::Map;
use bevy::prelude::*;

use crate::ground::PIECE_LENGTH;

/// The bank stands this far inside the border, in metres, so that its foot still has ground.
const INSIDE: f32 = 1.2;
/// How often the line gets smoother.
const TIMES: usize = 2;

/// A place on the line.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Post {
    /// Where it is, along `x` and `z`.
    pub(crate) at: Vec2,
    /// The way out of the map, with the length 1.
    pub(crate) out: Vec2,
}

/// Each closed line around the ground, with a place about every 20 metres.
pub(crate) fn around(map: &Map) -> Vec<Vec<Post>> {
    let is_ground = |at: Vec2| map.ground.iter().any(|area| area.contains(at.x, at.y));
    rings(map)
        .into_iter()
        .map(|corners| {
            let mut line = corners.clone();
            for _ in 0..TIMES {
                let smoother = each(&line, |before, at, after| (before + 2.0 * at + after) / 4.0);
                // At an inner corner, a bend would leave the ground.
                line = smoother
                    .into_iter()
                    .zip(&line)
                    .map(|(new, &old)| if is_ground(new) { new } else { old })
                    .collect();
            }
            let outs = each(&line, |before, _, after| -(after - before).perp().normalize_or_zero());
            let posts = line.into_iter().zip(outs);
            posts.map(|(at, out)| Post { at: at - out * INSIDE, out }).collect()
        })
        .collect()
}

/// Something about each place of a closed line, from the one before it and the one after it.
fn each(line: &[Vec2], of: impl Fn(Vec2, Vec2, Vec2) -> Vec2) -> Vec<Vec2> {
    let count = line.len();
    let at = |number: usize| line[number % count];
    (0..count).map(|number| of(at(number + count - 1), at(number), at(number + 1))).collect()
}

/// The border of the ground as closed lines from square to square. The way out is always on the
/// same side.
fn rings(map: &Map) -> Vec<Vec<Vec2>> {
    let mut next: HashMap<IVec2, Vec<Vec2>> = HashMap::new();
    let mut starts = Vec::new();
    let is_ground = |at: Vec2| map.ground.iter().any(|area| area.contains(at.x, at.y));
    for (from, to) in map.outline() {
        let (mut from, mut to) = (Vec2::from(from), Vec2::from(to));
        let way_out = -(to - from).perp().normalize_or_zero();
        if is_ground(from.midpoint(to) + way_out * 0.5) {
            (from, to) = (to, from);
        }
        let count = (from.distance(to) / PIECE_LENGTH).round().max(1.0) as u16;
        let at = |number: u16| from.lerp(to, f32::from(number) / f32::from(count));
        for number in 0..count {
            next.entry(at(number).round().as_ivec2()).or_default().push(at(number + 1));
            starts.push(at(number));
        }
    }
    let mut rings = Vec::new();
    for start in starts {
        let mut ring = Vec::new();
        let mut at = start;
        while let Some(to) = next.get_mut(&at.round().as_ivec2()).and_then(Vec::pop) {
            ring.push(at);
            at = to;
        }
        if ring.len() > 2 {
            rings.push(ring);
        }
    }
    rings
}

#[cfg(test)]
mod tests {
    use benskin_sim::region::Region;

    use super::*;
    use crate::{edge::goes_on, street::SEED};

    #[test]
    fn the_bank_closes_around_the_ground_and_keeps_off_roads_and_houses() {
        for map in Region::ALL.map(|region| Map::of(region, SEED)).into_iter().filter(goes_on) {
            let lines = around(&map);
            assert!(!lines.is_empty());
            let houses = map.buildings();
            for line in &lines {
                for (one, next) in line.iter().zip(line.iter().cycle().skip(1)) {
                    let length = one.at.distance(next.at);
                    assert!((5.0..29.0).contains(&length), "{:?}: {length} m", map.region);
                    for share in [0.0, 0.25, 0.5, 0.75] {
                        let Vec2 { x, y: z } = one.at.lerp(next.at, share);
                        let near = map.ground.iter().map(|it| it.distance(x, z));
                        let near = near.fold(f32::MAX, f32::min);
                        assert!(near < 0.5, "{:?}: nothing under the bank at {x}, {z}", map.region);
                        let hit = houses.iter().find(|it| it.area.distance(x, z) < 1.0);
                        assert!(hit.is_none(), "{:?}: {hit:?} in the bank", map.region);
                    }
                }
            }
        }
    }
}
