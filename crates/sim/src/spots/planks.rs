//! Where thieves in uniform stop riders on a boardwalk.
//!
//! A real check has a car and cones, and needs a road. Two thieves only need a branch across the planks.
//! No colleague warns a rider there: beside the planks is only water.

use super::{APPEARS, LENGTH, STEP, Spot, Stand, lanes::OnLane, ways::Ways};
use crate::{
    checkpoint::WATCHED,
    map::{Life, Lot, Map},
    water::DeckKind,
};

/// Half the width of the planks that have room for thieves and for a bike that passes them, in metres.
const WIDE: f32 = 1.9;
/// From the middle of a boardwalk to the thieves, in metres.
pub const ON_PLANKS: f32 = 1.35;
/// How far behind the line the planks go on, for the bike and the thief who waits with it, in metres.
pub const PLANKS_BEHIND: f32 = 5.4;
/// How far a boardwalk may bend away from the thieves where they first see a rider, in metres.
const BENDS: f32 = 20.0;
/// No other boardwalk joins this near the thieves, in metres.
const OFF_A_CROSSING: f32 = 8.0;

/// Every place on a wide boardwalk where thieves can stand, for both directions.
pub(super) fn stands(map: &Map, ways: &Ways, solid: &[Lot]) -> Vec<Stand> {
    let mut stands = Vec::new();
    let lanes = ways.lanes.iter().enumerate();
    let streets = lanes.flat_map(|(at, lane)| lane.parts().iter().map(move |it| (at, lane, it)));
    let wide = streets.filter(|it| it.2.life == Life::Stilts && it.2.half_width >= WIDE);
    for (number, lane, street) in wide {
        let (x, z) = street.ahead();
        let here = street.area(WIDE);
        let walks = map.waters.decks().iter().filter(|it| it.kind == DeckKind::Walk);
        let walks: Vec<Lot> = walks.map(|it| it.area).filter(|it| it.overlaps(here)).collect();
        for step in 0..=(street.length() / STEP) as u16 {
            let along = f32::from(step) * STEP;
            let line = OnLane { lane: number, along: street.before + along };
            if ways.before(line, 1.0).any(|(away, _)| away.abs() < OFF_A_CROSSING) {
                continue;
            }
            let at = street.point(along, 0.0);
            let road = map.quality(at.0, at.1);
            for (from, towards) in [((x, z), 1.0), ((-x, -z), -1.0)] {
                let before = if towards > 0.0 { lane.length() - line.along } else { line.along };
                let spot = |side| Spot { at, from, side, road, around: None, on_planks: true };
                let first_seen = lane.at(line.along + towards * WATCHED).0;
                let bends = spot(1.0).seen_from(first_seen.0, first_seen.1).1.abs();
                if before < APPEARS.0 || bends > BENDS {
                    continue;
                }
                let has_room = |spot: &Spot| {
                    let needed = spot.ground((-PLANKS_BEHIND, LENGTH.0), (-WIDE, WIDE));
                    // One deck is a rectangle: with its corners on it, all of the place is on it.
                    let corners = needed.grown(-0.05).corners();
                    let holds = |deck: &Lot| corners.iter().all(|&(x, z)| deck.contains(x, z));
                    walks.iter().any(holds) && solid.iter().all(|it| !it.overlaps(needed))
                };
                let free = [1.0, -1.0].map(spot).into_iter().filter(has_room);
                stands.extend(free.map(|spot| Stand { street: *street, line, spot }));
            }
        }
    }
    stands
}
