//! Where each thing stands: one above the other on a rack, and side by side in the box of a tricycle.

use benskin_sim::moving::Piece;
use bevy::prelude::*;

use super::things::height;

/// Half of the distance between two things that stand side by side, and between two that stand one behind
/// the other, in metres.
const ASIDE: f32 = 0.3;
const BEHIND: f32 = 0.23;
/// The four places on the floor of a box, two in front and two behind.
const PLACES: usize = 4;

/// A thing, its number from the bottom and its place, seen from the middle of the floor.
pub(super) type Placed = (Piece, usize, Transform);

/// How the things lie on the ground beside someone. Nobody piles heavy ones up.
pub(super) fn on_the_ground(pieces: &[Piece]) -> Vec<Placed> {
    if pieces.len() > 1 && pieces.iter().any(|it| it.is_heavy()) {
        side_by_side(pieces)
    } else {
        stacked(pieces)
    }
}

/// The things from the bottom to the top.
pub(super) fn stacked(pieces: &[Piece]) -> Vec<Placed> {
    let mut top = 0.0;
    let place = |(number, &piece): (usize, &Piece)| {
        let at = Vec3::Y * top;
        top += height(piece);
        (piece, number, placed(number, at))
    };
    pieces.iter().enumerate().map(place).collect()
}

/// Each thing goes where the pile is lowest.
pub(super) fn side_by_side(pieces: &[Piece]) -> Vec<Placed> {
    let mut tops = [0.0_f32; PLACES];
    let mut all = Vec::new();
    for (number, &piece) in pieces.iter().enumerate() {
        let width = places(piece);
        let starts = (0..PLACES).step_by(width);
        let top = |start: usize| tops[start..start + width].iter().copied().fold(0.0, f32::max);
        let Some(start) = starts.min_by(|&one, &other| top(one).total_cmp(&top(other))) else {
            continue;
        };
        let at = top(start);
        tops[start..start + width].fill(at + height(piece));
        let aside = match (width, start % 2) {
            (1, 0) => -ASIDE,
            (1, _) => ASIDE,
            _ => 0.0,
        };
        let behind = match (width, start / 2) {
            (PLACES, _) => 0.0,
            (_, 0) => -BEHIND,
            _ => BEHIND,
        };
        // Things that touch the walls lie straight.
        all.push((piece, number, Transform::from_xyz(aside, at, behind)));
    }
    all
}

/// How many of the four places it needs.
fn places(piece: Piece) -> usize {
    match piece {
        Piece::Suitcase | Piece::Bag => 1,
        Piece::Mattress | Piece::Sack | Piece::Fridge => 2,
        Piece::Pig => PLACES,
    }
}

/// Nobody piles things up quite straight.
fn placed(number: usize, at: Vec3) -> Transform {
    let turned = [0.03, -0.06, 0.05, -0.03][number % 4];
    Transform::from_translation(at).with_rotation(Quat::from_rotation_y(turned))
}

#[cfg(test)]
mod tests {
    use benskin_sim::moving::Luggage;

    use super::*;
    use crate::moving_view::things::thing;

    /// The room behind the bench of `player-cargo.glb`: half of its width and of its length, in metres.
    const ROOM: Vec2 = Vec2::new(0.62, 0.5);

    /// The corners of the box around each thing.
    fn boxes(luggage: Luggage) -> Vec<(Vec3, Vec3)> {
        let placed = side_by_side(luggage.pieces()).into_iter();
        let solid = placed.filter(|(piece, ..)| !piece.is_alive());
        let around = solid.map(|(piece, number, place)| {
            let shape = thing(piece, number, true);
            let corners = shape.corners.iter().map(|&it| place.transform_point(it));
            corners.fold((Vec3::MAX, Vec3::MIN), |(low, high), it| (low.min(it), high.max(it)))
        });
        around.collect()
    }

    #[test]
    fn every_load_fits_in_the_box() {
        for luggage in Luggage::ALL {
            for (low, high) in boxes(luggage) {
                let far = low.abs().max(high.abs()).xz();
                assert!(far.cmple(ROOM).all(), "{luggage:?}: {far}");
                assert!(low.y > -0.01, "{luggage:?}: {low}");
            }
        }
    }

    #[test]
    fn nothing_goes_through_its_neighbour() {
        // Soft things give way a little.
        const SOFT: f32 = 0.03;
        for luggage in Luggage::ALL {
            let all = boxes(luggage);
            for (at, one) in all.iter().enumerate() {
                for other in &all[at + 1..] {
                    let shared = one.1.min(other.1) - one.0.max(other.0);
                    assert!(shared.min_element() < SOFT, "{luggage:?}: {one:?} and {other:?}");
                }
            }
        }
    }

    #[test]
    fn a_heavy_load_is_low_enough_to_look_over() {
        for luggage in [Luggage::Sacks, Luggage::WholeHome] {
            let top = boxes(luggage).iter().map(|it| it.1.y).fold(0.0, f32::max);
            assert!((0.5..1.0).contains(&top), "{luggage:?}: {top} m");
        }
    }
}
