//! Where the shortcuts of a map are: from one street to the next, between the houses and through
//! the ground behind them.
//!
//! An owner closes the ground beside the houses with a wall, and leaves an opening on each street.
//! No house moves for a shortcut. It goes where there is room, and only where the streets take
//! much longer. Places are in metres, as `(x, z)` on the ground.

use super::{Belonging, PATIENCE};
use crate::{
    map::{Building, BuildingKind, HALF_WIDTH, Life, Lot, Map, Object, ObjectKind, Street},
    spots::careful_speed,
};

mod roads;

use roads::Roads;

type Place = (f32, f32);

/// Half the width of the way that nothing closes, in metres.
pub const HALF_WAY: f32 = 1.6;
/// Half the length and half the width of the yard in its middle, where the owner is, in metres.
const YARD: (f32, f32) = (7.0, 2.6);
/// The least and the most metres from the middle of one street to that of the other.
const LENGTH: (f32, f32) = (36.0, 135.0);
/// How far the way leans to one side, for each metre ahead. With half as many, a small change to a
/// house can leave a town without yards.
const LEANS: [f32; 17] = [
    0.0, 0.05, -0.05, 0.1, -0.1, 0.15, -0.15, 0.2, -0.2, 0.25, -0.25, 0.3, -0.3, 0.35, -0.35, 0.4,
    -0.4,
];
/// From one place that is tried along a street to the next, in metres.
const STEP: f32 = 1.0;
/// No shortcut starts closer than this to a crossing, in metres.
const FROM_A_CROSSING: f32 = 14.0;
/// The shortcut saves at least this many seconds.
const SAVES: f32 = 5.0;
/// The middles of two shortcuts are at least this far apart, in metres.
const APART: f32 = 60.0;
/// From the edge of the lots to the wall with the opening, in metres.
const WALL_BEHIND: f32 = 1.4;
/// An owner builds no longer wall than this on one side of an opening, in metres.
const LONGEST_WALL: f32 = 18.0;
/// Two pieces of a wall that lie in each other are this far apart, in metres: no face flickers.
const PIECES_APART: f32 = 0.06;
/// A wall ends this far before a house, whose roof hangs over, in metres. It keeps one whole piece.
const EAVES: f32 = 0.2;
/// From the middle of the veranda house to the middle of the way along its wall, in metres.
const VERANDA_WAY: f32 = 2.45;
/// Free ground around the veranda house, in metres.
const AROUND_THE_HOUSE: f32 = 0.6;
/// What the map looks for, in this order.
const WANTED: [Kind; 5] = [Kind::Veranda, Kind::Passage, Kind::Yard, Kind::Yard, Kind::Passage];

/// What the way goes through.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Kind {
    /// A yard where someone cooks and dries the washing.
    Yard,
    /// A narrow passage between two houses.
    Passage,
    /// The veranda of a stranger, between the wall and the posts.
    Veranda,
}

/// The opening in the wall beside one of the two streets.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Opening {
    /// How far it is from the start of the shortcut, in metres.
    pub along: f32,
    /// How far it is open to the left and to the right of the middle of the way, in metres.
    pub open: (f32, f32),
    /// How long the walls beside it are, on the same sides, in metres.
    walls: (f32, f32),
}

/// A way from one street to another that is not a street.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Shortcut {
    /// What it goes through.
    pub kind: Kind,
    /// Where it leaves the middle of the first street.
    pub from: Place,
    /// Where it comes to the middle of the other one.
    pub to: Place,
    /// The openings, from the first street on. An owner who has had enough closes both.
    pub openings: [Opening; 2],
    /// The side of the owner: 1 is right for someone who comes from the first street, -1 is left.
    pub side: f32,
    /// How many seconds a careful driver saves.
    pub saves: f32,
    /// How many times the driver may pass before the owner warns.
    pub patience: u8,
    way: Street,
}

impl Shortcut {
    /// The way as a straight street, to ask how far along and across a place is.
    #[must_use]
    pub fn way(&self) -> &Street {
        &self.way
    }

    /// How far along the way its middle is, in metres.
    #[must_use]
    pub fn middle(&self) -> f32 {
        self.way.length() / 2.0
    }

    /// The ground between the two streets that stays free for a bike.
    #[must_use]
    pub fn free(&self) -> Lot {
        free(&self.way)
    }

    /// The ground around the owner, where nothing else stands.
    #[must_use]
    pub fn yard(&self) -> Lot {
        Lot::around(self.way.point(self.middle(), 0.0), YARD, self.way.ahead())
    }

    /// Where the owner stands, and where they step aside to when a bike comes.
    #[must_use]
    pub fn owner(&self) -> (Place, Place) {
        // Nobody stands in front of the posts of their own veranda.
        let along = self.middle() + if self.kind == Kind::Veranda { 0.0 } else { 3.5 };
        (self.way.place(self.side, along, 1.2), self.way.place(self.side, along, 2.2))
    }

    /// What a careless driver knocks over: each thing leaves enough of the way free.
    #[must_use]
    pub fn belongings(&self) -> Vec<(Belonging, Place)> {
        let at = |along: f32, side: f32, across: f32| {
            self.way.place(side * self.side, self.middle() + along, across)
        };
        match self.kind {
            Kind::Yard => {
                vec![(Belonging::Pot, at(-1.5, 1.0, 1.0)), (Belonging::Bench, at(5.5, -1.0, 1.3))]
            }
            Kind::Passage => vec![(Belonging::Bench, at(-4.0, -1.0, 1.2))],
            // Before the ramp, in line with the posts.
            Kind::Veranda => vec![(Belonging::Pot, at(-7.6, 1.0, 1.3))],
        }
    }

    /// The walls beside its two openings, and the house with the veranda.
    pub(crate) fn buildings(&self) -> impl Iterator<Item = Building> {
        let walls = self.openings.into_iter().flat_map(|it| walls(&self.way, &it));
        walls.chain((self.kind == Kind::Veranda).then(|| house(&self.way, self.side)))
    }

    /// The washing that hangs over the way: a bike goes through it.
    pub(crate) fn washing(&self) -> Option<Object> {
        let at = self.way.point(self.middle() - 5.5, 0.0);
        let towards = self.way.ahead();
        (self.kind == Kind::Yard).then_some(Object { kind: ObjectKind::WashingLine, at, towards })
    }
}

/// The ground from one road to the other.
fn free(way: &Street) -> Lot {
    let half = (way.length() / 2.0 - HALF_WIDTH, HALF_WAY);
    Lot::around(way.point(way.length() / 2.0, 0.0), half, way.ahead())
}

/// The house whose veranda is the way. It stands on the other side of its owner.
fn house(way: &Street, side: f32) -> Building {
    let kind = BuildingKind::Veranda;
    let (width, depth, height) = kind.size();
    let middle = way.place(-side, way.length() / 2.0, VERANDA_WAY);
    let area = Lot::around(middle, (width / 2.0, depth / 2.0), way.ahead());
    Building { kind, area, height, towards: way.towards(-side), variant: 0 }
}

/// The wall on both sides of an opening, piece by piece. The last piece ends at the next house, and
/// lies partly in the piece before it.
fn walls(way: &Street, opening: &Opening) -> Vec<Building> {
    let kind = BuildingKind::YardWall;
    let (width, depth, height) = kind.size();
    let (x, z) = way.ahead();
    // It looks at its street.
    let towards = if opening.along < way.length() / 2.0 { (-x, -z) } else { (x, z) };
    let mut pieces = Vec::new();
    for (side, long) in [(-1.0, opening.walls.0), (1.0, opening.walls.1)] {
        let count = (long / width).ceil() as u8;
        for number in 0..count {
            let across = HALF_WAY + (f32::from(number) * width).min(long - width) + width / 2.0;
            let along = opening.along + f32::from(number % 2) * PIECES_APART;
            let middle = way.place(side, along, across);
            let area = Lot::around(middle, (width / 2.0, depth / 2.0), (-z, x));
            pieces.push(Building { kind, area, height, towards, variant: number });
        }
    }
    pieces
}

/// Every shortcut of a map that has none yet. The same map always gives the same ones.
pub(crate) fn find(map: &Map) -> Vec<Shortcut> {
    let mut buildings: Vec<Lot> = map.buildings().into_iter().map(|it| it.area).collect();
    // No lamp stands in the way either.
    buildings.extend(map.lamps().into_iter().map(|it| Lot::around(it.at, (0.5, 0.5), (0.0, 1.0))));
    let roads = Roads::of(map);
    let mut tries: Vec<Shortcut> = map
        .streets
        .iter()
        .enumerate()
        .flat_map(|(number, street)| tries_from(map, number, street, &buildings, &roads))
        .collect();
    tries.sort_by(|one, other| other.saves.total_cmp(&one.saves));
    let mut found: Vec<Shortcut> = Vec::new();
    for kind in WANTED {
        let is_apart = |it: &Shortcut| {
            let middle = |it: &Shortcut| it.way.point(it.middle(), 0.0);
            let (x, z) = middle(it);
            found.iter().map(middle).all(|at| (at.0 - x).hypot(at.1 - z) > APART)
        };
        let fits = tries.iter().filter(|it| is_apart(it));
        let next = match kind {
            // Its walls are those of the houses.
            Kind::Passage => fits.copied().min_by(|one, other| {
                let open = |it: &Shortcut| {
                    let sides =
                        it.openings.map(|it| it.walls.0 + it.walls.1 + it.open.0 + it.open.1);
                    // Houses stand on both sides at both ends.
                    sides[0].max(sides[1])
                };
                open(one).total_cmp(&open(other))
            }),
            Kind::Yard => fits.copied().next(),
            Kind::Veranda => fits.copied().find_map(|it| {
                let free = |side: &f32| has_room_for_a_house(&it.way, *side, map, &buildings);
                [1.0, -1.0].into_iter().find(free).map(|side| Shortcut { side, ..it })
            }),
        };
        let spread = PATIENCE.1 - PATIENCE.0 + 1;
        let patience = PATIENCE.0 + found.len() as u8 % spread;
        found.extend(next.map(|it| Shortcut { kind, patience, ..it }));
    }
    found
}

fn has_room_for_a_house(way: &Street, side: f32, map: &Map, buildings: &[Lot]) -> bool {
    let area = house(way, side).area.grown(AROUND_THE_HOUSE);
    let holds =
        |ground: &crate::map::Area| area.corners().iter().all(|at| ground.contains(at.0, at.1));
    buildings.iter().all(|it| !it.overlaps(area))
        && map.streets.iter().all(|street| !street.area(street.setback()).overlaps(area))
        && map.ground.iter().any(holds)
}

/// Every way that starts on this street and has room, as a yard.
fn tries_from<'a>(
    map: &'a Map,
    number: usize,
    street: &'a Street,
    buildings: &'a [Lot],
    roads: &'a Roads,
) -> impl Iterator<Item = Shortcut> + 'a {
    let steps = (street.length() / STEP) as u16;
    // Most of a town is far from this street, so that each way asks only what is near.
    let around = |reach: f32| {
        let ground = street.area(0.0).grown(reach);
        move |it: &&Lot| it.overlaps(ground)
    };
    let start = around(LENGTH.0 / 2.0 + HALF_WAY);
    let start: Vec<Lot> = buildings.iter().filter(start).copied().collect();
    let reach = LENGTH.1 * 1.2 + 2.0 * LONGEST_WALL;
    let buildings: Vec<Lot> = buildings.iter().filter(around(reach)).copied().collect();
    let streets = map.streets.iter().enumerate();
    let streets: Vec<(usize, &Street)> =
        streets.filter(|(_, it)| around(reach)(&&it.area(HALF_WIDTH))).collect();
    let is_lived_in = street.life != Life::OpenRoad;
    let steps = (0..steps).filter(move |_| is_lived_in).filter_map(move |step| {
        let from = street.point((f32::from(step) + 0.5) * STEP, 0.0);
        let is_near = |it: &&Lot| it.distance(from.0, from.1) < LENGTH.0 / 2.0 + HALF_WAY;
        let beside = || start.iter().filter(is_near).copied().collect::<Vec<_>>();
        roads.is_far_from_crossings(from).then(|| (from, beside()))
    });
    steps
        .flat_map(|(from, beside)| {
            let ways = [-1.0, 1.0].into_iter().flat_map(|side| LEANS.map(|lean| (side, lean)));
            // The houses beside the street close most ways: that is quick to see.
            let ways = ways.filter_map(|(side, lean)| {
                let ahead = (lean * LENGTH.1, side * LENGTH.1);
                let far = street.point(street.locate(from.0, from.1).along + ahead.0, ahead.1);
                let line = Street::new(from, far, 0.0, Life::Quiet);
                let quarter = LENGTH.0 / 4.0;
                let first =
                    Lot::around(line.point(quarter, 0.0), (quarter, HALF_WAY), line.ahead());
                beside.iter().all(|it| !it.overlaps(first)).then_some((from, far))
            });
            ways.collect::<Vec<_>>()
        })
        .filter_map(move |(from, far)| {
            let (other, to) = next_street(&streets, street, from, far)?;
            // Each way is looked for from one of its ends only.
            if other < number {
                return None;
            }
            let way = Street::new(from, to, 0.0, Life::Quiet);
            if way.length() < LENGTH.0 || !roads.is_far_from_crossings(to) {
                return None;
            }
            let slow = careful_speed(way.quality);
            let saves = roads.seconds((number, from), (other, to))? - way.length() / slow;
            if saves < SAVES {
                return None;
            }
            let around = way.area(LONGEST_WALL + HALF_WAY);
            let reach = way.length() / 2.0 + 2.0 * LONGEST_WALL;
            let middle = way.point(way.length() / 2.0, 0.0);
            let near = buildings.iter().filter(|it| {
                let (x, z) = it.middle();
                (x - middle.0).hypot(z - middle.1) < reach && around.overlaps(*it)
            });
            let near: Vec<&Lot> = near.collect();
            let free = free(&way);
            let yard = Lot::around(middle, YARD, way.ahead());
            if near.iter().any(|it| free.overlaps(*it) || yard.overlaps(*it)) {
                return None;
            }
            let roads = streets.iter().map(|(_, it)| it.area(HALF_WIDTH + 3.0));
            let roads: Vec<Lot> = roads.filter(|it| it.overlaps(around)).collect();
            let first = opening(&way, street.setback() + WALL_BEHIND, &roads, &near)?;
            let last = way.length() - map.streets[other].setback() - WALL_BEHIND;
            let last = opening(&way, last, &roads, &near)?;
            // The yard lies between the two walls. The slow question about the water comes last.
            let has_a_yard = last.along - first.along >= 2.0 * YARD.0;
            if !has_a_yard || ![free, yard].iter().all(|lot| map.waters.leaves(lot)) {
                return None;
            }
            Some(Shortcut {
                kind: Kind::Yard,
                from,
                to,
                openings: [first, last],
                side: 1.0,
                saves,
                patience: PATIENCE.0,
                way,
            })
        })
}

/// The first street that a line from this one meets, by its number, and where.
fn next_street(
    streets: &[(usize, &Street)],
    street: &Street,
    from: Place,
    far: Place,
) -> Option<(usize, Place)> {
    let line = Street::new(from, far, 0.0, Life::Quiet);
    let met = streets.iter().filter(|(_, it)| {
        let (x, z) = it.point(it.length() / 2.0, 0.0);
        let is_near = (x - from.0).hypot(z - from.1) < line.length() + it.length() / 2.0;
        it.lane != street.lane && is_near
    });
    let met = met.filter_map(|&(number, other)| {
        let at = line.meets(other)?;
        Some(((number, other), at, line.locate(at.0, at.1).along))
    });
    let ((number, other), at, _) = met.min_by(|one, other| one.2.total_cmp(&other.2))?;
    (other.life != Life::OpenRoad).then_some((number, at))
}

/// The opening that an owner can leave in a wall here. `None` without a house to end the wall at.
fn opening(way: &Street, along: f32, roads: &[Lot], near: &[&Lot]) -> Option<Opening> {
    let (width, depth, _) = BuildingKind::YardWall.size();
    let (x, z) = way.ahead();
    let side = |side: f32| {
        // Up to the first house.
        let ends = (1_u8..100)
            .map(|step| f32::from(step) * 0.2_f32)
            .take_while(|end| *end <= LONGEST_WALL);
        let mut free = 0.0;
        for end in ends {
            let middle = way.place(side, along, HALF_WAY + end / 2.0);
            let wall = Lot::around(middle, (end / 2.0, depth / 2.0 + PIECES_APART), (-z, x));
            if near.iter().any(|it| it.overlaps(wall)) {
                // A bike gets through a small gap, so the opening goes on up to the house.
                let wall = (free - EAVES).max(width);
                return Some(if free < width { (free, 0.0) } else { (0.0, wall) });
            }
            if roads.iter().any(|it| it.overlaps(wall)) {
                return None;
            }
            free = end;
        }
        None
    };
    let ((left, left_wall), (right, right_wall)) = (side(-1.0)?, side(1.0)?);
    Some(Opening {
        along,
        open: (HALF_WAY + left, HALF_WAY + right),
        walls: (left_wall, right_wall),
    })
}

#[cfg(test)]
mod tests;
