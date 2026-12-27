//! Streets that meet beside a bridge, and not on it, where its rails would close one of them.

use super::Point;
use crate::{
    map::Street,
    water::{Bridge, River, Waters},
};

/// From the end of a bridge to the middle of the crossroads behind it, in metres: a small street
/// turns there without a rail in its way.
const PAST_THE_RAILS: f32 = 3.5;
/// A crossroads that moved can lie on the bridge of the next street, but not for long.
const ROUNDS: usize = 4;

/// Moves each place where streets meet, or where one bends, off the bridges: along the road of the
/// bridge, to its nearer end.
pub(super) fn meet_beside_the_bridges(lanes: &mut [Vec<Street>], rivers: &[River]) {
    for _ in 0..ROUNDS {
        let moves = off_the_bridges(lanes, rivers);
        if moves.is_empty() {
            return;
        }
        for street in lanes.iter_mut().flatten() {
            let moved = |end: Point| {
                moves.iter().find(|(from, _)| *from == end).map_or(end, |(_, place)| *place)
            };
            let (from, to) = (moved(street.from), moved(street.to));
            if (from, to) != (street.from, street.to) {
                *street = street.between(from, to);
            }
        }
    }
}

/// The ends of streets on a bridge, and where each one goes.
fn off_the_bridges(lanes: &[Vec<Street>], rivers: &[River]) -> Vec<(Point, Point)> {
    let streets: Vec<Street> = lanes.iter().flatten().copied().collect();
    let waters = Waters::new(rivers.to_vec(), &[]).with_bridges(&streets, &[]);
    let mut moves: Vec<(Point, Point)> = Vec::new();
    for bridge in &waters.bridges {
        for street in &streets {
            for (end, other) in [(street.from, street.to), (street.to, street.from)] {
                if closes(bridge, end, other) && moves.iter().all(|(from, _)| *from != end) {
                    // Nobody lives over the middle of a river: there, the street says which end.
                    let here = bridge.locate(end.0, end.1).0;
                    let is_at_an_end = here.abs() > bridge.half_length / 2.0;
                    let side = if is_at_an_end { here } else { bridge.locate(other.0, other.1).0 };
                    let along = (bridge.half_length + PAST_THE_RAILS).copysign(side);
                    moves.push((end, bridge.point(along, 0.0)));
                }
            }
        }
    }
    moves
}

/// Whether a rail of this bridge lies across a street that ends on the bridge, or just past it.
fn closes(bridge: &Bridge, end: Point, other: Point) -> bool {
    let (along, across) = bridge.locate(end.0, end.1);
    if along.abs() >= bridge.half_length + PAST_THE_RAILS || across.abs() >= bridge.half_width {
        return false;
    }
    let (to_along, to_across) = bridge.locate(other.0, other.1);
    let rail = (bridge.half_width + Bridge::RAIL).copysign(to_across - across);
    // Where the street leaves the ground between the two rails.
    let out = (rail - across) / (to_across - across);
    out < 1.0 && (along + (to_along - along) * out).abs() < bridge.half_length + Bridge::RAIL
}

#[cfg(test)]
mod tests {
    use crate::{map::Map, region::Region};

    #[test]
    fn no_rail_of_a_bridge_closes_a_street() {
        let mut closed = Vec::new();
        for region in Region::ALL {
            let map = Map::of(region, 21);
            for bridge in &map.waters.bridges {
                let rails = bridge.rails();
                for street in &map.streets {
                    let steps = (street.length() / 0.15) as u16;
                    let is_closed = (0..=steps).any(|step| {
                        let (x, z) = street.point(f32::from(step) * 0.15, 0.0);
                        rails.iter().any(|rail| rail.contains(x, z))
                    });
                    if is_closed {
                        closed.push((region, bridge.at, street.from, street.to));
                    }
                }
            }
        }
        assert!(closed.is_empty(), "{closed:#?}");
    }
}
