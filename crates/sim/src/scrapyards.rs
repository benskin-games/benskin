//! The yards of the scrapyards: a fence of old sheets, a gate, and wrecks and parts behind it.
//!
//! Anybody may ride in. The gate looks at one lane, and a piece of the fence is missing towards the
//! next one, so each yard is also a short way around the crossing. Lengths are in metres.

use crate::map::{Building, BuildingKind, Lot, PASSAGE, Place, PlaceKind};

/// Where something is in a yard: aside from the gate, and behind the middle of the fence in front.
/// Aside is negative towards the piece that is missing.
type Spot = (f32, f32);

/// From the middle of the road to the middle of the fence.
const FROM_THE_ROAD: f32 = 9.2;
/// From one piece of the fence to the next.
const PIECE: f32 = 6.32;
/// Between two parts of the fence that meet in a corner.
const JOINT: f32 = 0.03;
/// How many pieces stand on each side of the gate, and along each side of the yard.
const BESIDE_THE_GATE: u8 = 2;
const DEEP: u8 = 5;
/// The piece that is missing in the side, counted from the front.
const MISSING: u8 = 3;
/// How many pieces the back has, between two stacks of wrecks.
const BACK: u8 = 4;
/// How far the way behind the missing piece goes, up to the next lane.
const BEHIND: f32 = 13.0;

/// The yards beside the crossing of the lanes: the way along the lane of the gate, away from the
/// crossing, which side of it the yard is on, and how far from the crossing the gate is.
const YARDS: [((f32, f32), f32, f32); 2] =
    [((130.0, -20.0), -1.0, 30.0), ((-130.0, -20.0), -1.0, 29.0)];

/// What stands in each yard: what it is, where, and which way it looks.
const INSIDE: [(BuildingKind, Spot, Spot); 15] = [
    (BuildingKind::PartsShop, (-14.0, 9.0), (1.0, 0.0)),
    (BuildingKind::EngineRow, (-9.0, 9.2), (1.0, 0.1)),
    (BuildingKind::PanelRack, (-13.6, 15.9), (0.1, 1.0)),
    (BuildingKind::MechanicShed, (8.5, 27.8), (0.0, -1.0)),
    (BuildingKind::WreckCar, (11.6, 5.4), (0.3, -1.0)),
    (BuildingKind::WreckHatchback, (7.4, 12.0), (-1.0, -0.6)),
    (BuildingKind::WreckMinibus, (13.6, 15.4), (-1.0, 0.2)),
    (BuildingKind::ScrapHeap, (-11.0, 29.0), (0.3, -1.0)),
    (BuildingKind::ScrapHeap, (-7.2, 3.0), (-0.2, 1.0)),
    (BuildingKind::ScrapHeap, (13.9, 10.3), (-1.0, 0.1)),
    (BuildingKind::WreckStack, (15.2, 21.0), (-1.0, 0.0)),
    (BuildingKind::WreckStack, (-5.2, 29.9), (0.1, -1.0)),
    (BuildingKind::WreckStack, (0.2, 30.0), (0.0, -1.0)),
    (BuildingKind::WreckMinibus, (6.4, 5.2), (0.1, 1.0)),
    (BuildingKind::WreckCar, (-7.4, 14.8), (0.1, -1.0)),
];

/// One yard with its fence.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Yard {
    /// The middle of the road, in front of the gate.
    gate: (f32, f32),
    /// Along the road, away from the missing piece, and from the road into the yard. Both have the
    /// length 1.
    aside: (f32, f32),
    inward: (f32, f32),
}

/// The yards of a map with these places.
#[must_use]
pub fn yards(places: &[Place]) -> Vec<Yard> {
    let Some(place) = places.iter().find(|it| it.kind == PlaceKind::Scrapyards) else {
        return Vec::new();
    };
    let yard = |((x, z), side, along): ((f32, f32), f32, f32)| {
        let length = f32::hypot(x, z);
        let aside = (x / length, z / length);
        let gate = (place.at.0 + aside.0 * along, place.at.1 + aside.1 * along);
        Yard { gate, aside, inward: (-aside.1 * side, aside.0 * side) }
    };
    YARDS.map(yard).to_vec()
}

impl Yard {
    /// A place of the map: this far aside from the gate, and behind the fence in front.
    fn at(&self, (aside, behind): Spot) -> (f32, f32) {
        let ahead = FROM_THE_ROAD + behind;
        (
            self.gate.0 + self.aside.0 * aside + self.inward.0 * ahead,
            self.gate.1 + self.aside.1 * aside + self.inward.1 * ahead,
        )
    }

    fn lot(&self, low: Spot, high: Spot) -> Lot {
        let middle = (f32::midpoint(low.0, high.0), f32::midpoint(low.1, high.1));
        Lot::around(self.at(middle), ((high.0 - low.0) / 2.0, (high.1 - low.1) / 2.0), self.aside)
    }

    /// Half its width, and how deep it is up to the middle of the fence at the back.
    fn size() -> (f32, f32) {
        let thick = BuildingKind::ScrapFence.size().1;
        let half = BuildingKind::ScrapGate.size().0 / 2.0 + f32::from(BESIDE_THE_GATE) * PIECE;
        (half, f32::from(DEEP) * PIECE + thick + 2.0 * JOINT)
    }

    /// From where to where the piece of the fence is missing, behind the front.
    fn hole() -> (f32, f32) {
        let from = Self::beside(MISSING) - PIECE / 2.0;
        (from, from + PIECE)
    }

    /// The middle of this piece of a side, behind the front.
    fn beside(piece: u8) -> f32 {
        let thick = BuildingKind::ScrapFence.size().1;
        thick / 2.0 + JOINT + (f32::from(piece) + 0.5) * PIECE
    }

    /// The ground inside the fence.
    #[must_use]
    pub fn ground(&self) -> Lot {
        let (half, deep) = Self::size();
        self.lot((-half, 0.0), (half, deep))
    }

    /// The way that must stay open: from the road through the gate, and out where a piece of the
    /// fence is missing.
    #[must_use]
    pub fn way(&self) -> [(f32, f32); 4] {
        let out = f32::midpoint(Self::hole().0, Self::hole().1);
        let half = Self::size().0;
        [(0.0, -FROM_THE_ROAD), (0.0, out), (-half, out), (-half - BEHIND, out)]
            .map(|it| self.at(it))
    }

    /// Where nothing else may stand: the yard, and the ways to its two openings.
    pub(crate) fn free(&self) -> [Lot; 3] {
        let ((half, _), (from, to)) = (Self::size(), Self::hole());
        let gate = BuildingKind::ScrapGate.size().0 / 2.0;
        [
            self.ground().grown(PASSAGE),
            self.lot((-gate, -FROM_THE_ROAD), (gate, 0.0)),
            self.lot((-half - BEHIND, from), (-half, to)),
        ]
    }

    /// Whether something on this ground leaves the yard and the ways to it free.
    pub(crate) fn is_clear_of(&self, area: &Lot) -> bool {
        self.free().iter().all(|lot| !lot.overlaps(area))
    }

    /// Whether something here that needs this much room does so.
    pub(crate) fn leaves_a_way(&self, (x, z): (f32, f32), room: f32) -> bool {
        self.free().iter().all(|lot| lot.distance(x, z) >= room)
    }

    /// Builds it. It takes the place of the houses there, so that all others stay where they are.
    pub(crate) fn raise(&self, buildings: &mut Vec<Building>) {
        buildings.retain(|it| self.is_clear_of(&it.area));
        buildings.extend(self.fence());
        buildings.extend(INSIDE.map(|(kind, at, towards)| self.standing(kind, at, towards)));
    }

    fn fence(&self) -> Vec<Building> {
        use BuildingKind::{ScrapFence, ScrapGate, WreckStack};
        let ((half, deep), thick) = (Self::size(), ScrapFence.size().1);
        let mut fence = vec![self.standing(ScrapGate, (0.0, 0.0), (0.0, -1.0))];
        let mut add = |kind, at, towards| fence.push(self.standing(kind, at, towards));
        for side in [-1.0, 1.0] {
            for piece in 0..BESIDE_THE_GATE {
                let from_the_corner = (f32::from(piece) + 0.5) * PIECE;
                add(ScrapFence, (side * (half - from_the_corner), 0.0), (0.0, -1.0));
            }
            for piece in (0..DEEP).filter(|&it| side > 0.0 || it != MISSING) {
                add(ScrapFence, (side * (half - thick / 2.0), Self::beside(piece)), (side, 0.0));
            }
            // A stack closes the corner. It is thicker than the fence, and stands behind it.
            let (wide, across, _) = WreckStack.size();
            let stack = f32::from(BACK) * PIECE / 2.0 + JOINT + wide / 2.0;
            add(WreckStack, (side * stack, deep + (across - thick) / 2.0), (0.0, 1.0));
        }
        for piece in 0..BACK {
            let aside = (f32::from(piece) + 0.5 - f32::from(BACK) / 2.0) * PIECE;
            add(ScrapFence, (aside, deep), (0.0, 1.0));
        }
        fence
    }

    fn standing(&self, kind: BuildingKind, at: Spot, (right, behind): Spot) -> Building {
        let (width, depth, height) = kind.size();
        let length = right.hypot(behind);
        let towards = (
            (self.aside.0 * right + self.inward.0 * behind) / length,
            (self.aside.1 * right + self.inward.1 * behind) / length,
        );
        let area = Lot::around(self.at(at), (width / 2.0, depth / 2.0), (towards.1, -towards.0));
        Building { kind, area, height, towards, variant: 0 }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{clutter::clutter, map::Map};

    #[test]
    fn a_rider_goes_in_at_the_gate_and_out_at_the_missing_piece() {
        let map = Map::first(21);
        let (yards, buildings) = (yards(&map.places), map.buildings());
        assert_eq!(yards.len(), 2);
        let (objects, vehicles) = (map.objects(), map.vehicles());
        let clutter = clutter(&map);
        for way in yards.iter().map(Yard::way) {
            for ends in way.windows(2) {
                for step in 0..=60u8 {
                    let share = f32::from(step) / 60.0;
                    let x = ends[0].0 + (ends[1].0 - ends[0].0) * share;
                    let z = ends[0].1 + (ends[1].1 - ends[0].1) * share;
                    assert!(map.has_ground(x, z), "no ground at {x}, {z}");
                    let house = buildings.iter().find(|it| {
                        it.kind != BuildingKind::ScrapGate && it.area.distance(x, z) < 1.5
                    });
                    assert_eq!(house, None, "at {x}, {z}");
                    let near = |lot: Lot| lot.distance(x, z) < 1.0;
                    assert!(!objects.iter().filter_map(|it| it.solid()).any(near));
                    assert!(!clutter.iter().any(|it| near(it.area)), "goods at {x}, {z}");
                    assert!(!vehicles.iter().any(|it| near(it.area)));
                }
            }
            // Both ends are on a lane.
            for (x, z) in [way[0], way[3]] {
                let near = map.streets.iter().map(|street| {
                    let place = street.locate(x, z);
                    place.across.abs().max(place.beyond)
                });
                let nearest = near.fold(f32::MAX, f32::min);
                assert!(nearest < 6.0, "{x}, {z} is {nearest} m from a lane");
            }
        }
    }

    #[test]
    fn no_other_gap_lets_a_bike_through_the_fence() {
        let map = Map::first(21);
        let buildings = map.buildings();
        let (half, deep) = Yard::size();
        let hole = Yard::hole();
        for yard in yards(&map.places) {
            let walls = |spot: Spot| {
                let (x, z) = yard.at(spot);
                buildings.iter().any(|it| it.area.distance(x, z) < 0.3)
            };
            for step in 0..=100u8 {
                let share = f32::from(step) / 100.0;
                let (aside, behind) = (half * (2.0 * share - 1.0), deep * share);
                assert!(walls((aside, 0.0)) && walls((aside, deep)) && walls((half, behind)));
                let is_missing = behind > hole.0 && behind < hole.1;
                assert!(is_missing || walls((-half, behind)), "a gap {behind} m behind");
            }
        }
    }
}
