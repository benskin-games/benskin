//! The ground on the map: where a rider can go, without the steps of the squares that it is made of, and
//! the piece of road behind each gate.

use benskin_sim::{
    known::{Known, RIDDEN_EVERY},
    map::{Area, Map, Street},
    region::Gate,
};
use bevy::math::Vec2;

use super::paper::Sheet;

/// One cell of the coarse picture of the ground, in metres.
const CELL: f32 = 5.0;
/// Each cell becomes the mean of so many around it on each side, this often. So the steps along a slanted
/// road, up to 45 m long, become a straight edge.
const AROUND: usize = 4;
const TIMES: usize = 3;
/// Room for that at each side, in cells.
const ROOM: usize = AROUND * TIMES + 2;
/// How steeply the smooth picture rises at the edge of the ground, for each metre.
const RISES: f32 = 0.0167;
/// The edge of the ground is this soft, in metres.
const SOFT: f32 = 2.0;
/// A road that ends this near to a gate leads to it, in metres.
const AT_THE_GATE: f32 = 5.0;
/// No ground goes on further than this behind a gate, along its road, in metres.
const BEHIND_A_GATE: u16 = 100;

/// How much of the ground is around each place, from 0 to 1.
struct Smooth {
    low: Vec2,
    columns: usize,
    cells: Vec<f32>,
}

impl Smooth {
    fn of(ground: &[Area]) -> Option<Self> {
        let whole = ground.iter().copied().reduce(Area::with)?.grown(ROOM as f32 * CELL);
        let count = |metres: f32| (metres / CELL).ceil() as usize;
        let (columns, rows) = (count(whole.size().0), count(whole.size().1));
        let mut cells = vec![0.0; columns * rows];
        let low = Vec2::from(whole.low);
        for area in ground {
            let cell = |at: f32, low: f32| ((at - low) / CELL).round() as usize;
            for row in cell(area.low.1, low.y)..cell(area.high.1, low.y) {
                let start = row * columns;
                cells[start + cell(area.low.0, low.x)..start + cell(area.high.0, low.x)].fill(1.0);
            }
        }
        for _ in 0..TIMES {
            // Along the rows, then along the columns.
            cells = blurred(&cells, columns);
            cells = blurred(&cells, rows);
        }
        Some(Self { low, columns, cells })
    }

    fn at(&self, x: f32, z: f32) -> f32 {
        let at = ((Vec2::new(x, z) - self.low) / CELL - 0.5).max(Vec2::ZERO);
        let (column, row) = (at.x as usize, at.y as usize);
        let part = at.fract();
        let cell = |right: usize, down: usize| {
            let at = (row + down) * self.columns + (column + right).min(self.columns - 1);
            self.cells.get(at).copied().unwrap_or(0.0)
        };
        let near = cell(0, 0) + (cell(1, 0) - cell(0, 0)) * part.x;
        let far = cell(0, 1) + (cell(1, 1) - cell(0, 1)) * part.x;
        near + (far - near) * part.y
    }
}

/// The mean around each cell of a row, for rows of this length. The result lies on its side: its columns
/// are the rows of before.
fn blurred(cells: &[f32], length: usize) -> Vec<f32> {
    let rows = cells.len() / length;
    let mut turned = vec![0.0; cells.len()];
    for (number, row) in cells.chunks_exact(length).enumerate() {
        let mut sum: f32 = row[..AROUND.min(length)].iter().sum();
        for column in 0..length {
            sum += row.get(column + AROUND).copied().unwrap_or(0.0);
            turned[column * rows + number] = sum / (2 * AROUND + 1) as f32;
            sum -= column.checked_sub(AROUND).map_or(0.0, |gone| row[gone]);
        }
    }
    turned
}

/// Paints the ground of a map.
pub(super) fn draw<const N: usize>(sheet: &mut Sheet<N>, map: &Map, paint: [u8; N]) {
    if let [whole] = map.ground.as_slice() {
        // One piece has no steps.
        sheet.fill(whole, paint);
        return;
    }
    let Some(smooth) = Smooth::of(&map.ground) else { return };
    let share = |x: f32, z: f32| (smooth.at(x, z) - 0.5) / RISES / SOFT + 0.5;
    let whole = map.ground.iter().copied().reduce(Area::with);
    whole.iter().for_each(|whole| sheet.fill_where(whole, share, paint));
}

/// The road of each gate, and the piece of it from there to where the ground of this map ends behind it. There that ground
/// lies over the start of the next map, and would hide the road of that one.
pub(super) fn roads_behind_gates(map: &Map) -> Vec<(Street, Street)> {
    let road = |gate: &Gate| {
        let ends_here = |at: (f32, f32)| Vec2::from(at).distance(gate.at.into()) < AT_THE_GATE;
        let street = map.streets.iter().find(|it| ends_here(it.from) || ends_here(it.to))?;
        let end = Vec2::from(gate.at) - Vec2::from(gate.inwards) * goes_on(map, gate);
        Some((*street, Street::new(gate.at, end.into(), street.quality, street.life)))
    };
    map.gates.iter().filter_map(road).collect()
}

/// Places in the middle of those pieces behind gates, where the driver rode up to the gate. The game counts what they
/// ride there for the next map.
pub(super) fn ridden_behind_gates(map: &Map, known: &Known) -> Vec<(f32, f32)> {
    let was_there = |piece: &Street| {
        let gate = Vec2::from(piece.from);
        known.ridden().any(|at| gate.distance(at.into()) < RIDDEN_EVERY)
    };
    let along = |piece: Street| {
        let count = (piece.length() / RIDDEN_EVERY).ceil() as u16;
        (0..=count)
            .map(move |it| piece.point((f32::from(it) * RIDDEN_EVERY).min(piece.length()), 0.0))
    };
    let pieces = roads_behind_gates(map).into_iter().map(|(_, piece)| piece);
    pieces.filter(was_there).flat_map(along).collect()
}

/// How far the ground goes on behind this gate, in metres.
fn goes_on(map: &Map, gate: &Gate) -> f32 {
    let is_ground = |away: &u16| {
        let at = Vec2::from(gate.at) - Vec2::from(gate.inwards) * f32::from(*away);
        map.has_ground(at.x, at.y)
    };
    (1..BEHIND_A_GATE).take_while(is_ground).last().map_or(0.0, f32::from)
}

#[cfg(test)]
mod tests {
    use benskin_sim::region::Region;

    use super::*;
    use crate::street;

    fn square(x: f32, z: f32) -> Area {
        Area { low: (x, z), high: (x + 20.0, z + 20.0) }
    }

    #[test]
    fn a_slanted_strip_of_squares_has_a_straight_edge() {
        // Two squares further to the side after every two rows: a strip that goes down to the right.
        let strip = |row: u8| {
            let (x, z) = (f32::from(row / 2 * 2) * 20.0, f32::from(row) * 20.0);
            Area { low: (x, z), high: (x + 120.0, z + 20.0) }
        };
        let ground: Vec<Area> = (0..30).map(strip).collect();
        let smooth = Smooth::of(&ground).unwrap();
        // Where the left edge lies, in each row of the middle.
        let edges = (100_u16..500).step_by(5).map(|z| {
            let z = f32::from(z);
            let inside = (0..1200_u16).map(f32::from).find(|x| smooth.at(*x, z) > 0.5);
            inside.unwrap() - z
        });
        let edges: Vec<f32> = edges.collect();
        let (low, high) = (
            edges.iter().copied().fold(f32::MAX, f32::min),
            edges.iter().copied().fold(f32::MIN, f32::max),
        );
        assert!(high - low < 8.0, "from {low} to {high}, and 40 m without this");
    }

    #[test]
    fn a_straight_edge_stays_where_it_is() {
        let ground: Vec<Area> = (0..200)
            .map(|it| square(f32::from(it % 10_u8) * 20.0, f32::from(it / 10) * 20.0))
            .collect();
        let smooth = Smooth::of(&ground).unwrap();
        assert!((smooth.at(0.0, 200.0) - 0.5).abs() < 0.03);
        assert!(smooth.at(100.0, 200.0) > 0.99 && smooth.at(-60.0, 200.0) < 0.01);
        let steep = (smooth.at(1.0, 200.0) - smooth.at(-1.0, 200.0)) / 2.0;
        assert!((steep - RISES).abs() < 0.002, "{steep}");
    }

    #[test]
    fn the_road_reaches_the_end_of_the_ground_behind_every_gate() {
        for map in Region::ALL.map(|region| Map::of(region, street::SEED)) {
            for gate in &map.gates {
                let long = goes_on(&map, gate);
                println!("{:?} to {:?}: {long} m", map.region, gate.to);
                assert!(long < f32::from(BEHIND_A_GATE - 1), "{:?} to {:?}", map.region, gate.to);
            }
        }
    }

    #[test]
    fn a_road_has_its_colour_through_the_gate_once_the_driver_rode_there() {
        let map = Map::of(Region::LargeTown, street::SEED);
        let mut known = Known::default();
        assert!(ridden_behind_gates(&map, &known).is_empty());
        let gate = map.gates[0];
        known.ride(&map, gate.at.0 + gate.inwards.0, gate.at.1 + gate.inwards.1);
        let places = ridden_behind_gates(&map, &known);
        let outside = |at: &(f32, f32)| {
            let away = Vec2::from(gate.at) - Vec2::from(*at);
            away.dot(gate.inwards.into()) > 3.0
        };
        assert!(places.iter().any(outside), "{places:?}");
    }
}
