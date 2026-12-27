//! The vehicles that stand beside the roads of a map.

use super::{BEHIND_GOODS, NEAR_A_STREET, POLE_FREE};
use crate::{
    map::{
        AROUND_A_STOP, Area, Building, BuildingKind, HALF_WIDTH, Lot, Map, Object, PASSAGE,
        StreetLamp, Vehicle, street::apart,
    },
    relief::Relief,
    scrapyards, warnings,
};

/// The way that stays free between a vehicle and a house, and between it and a pole, in metres.
pub(super) const BESIDE_A_VEHICLE: (f32, f32) = (1.2, 0.3);
/// Free ground between two vehicles, at least and at most, in metres.
const VEHICLES_APART: (f32, f32) = (25.0, 60.0);
/// Between the middles of two vehicles, in metres. Two that face each other across a street would leave
/// no room for the traffic, and a simple computer would draw both in detail.
const NOT_FACE_TO_FACE: f32 = 15.0;
/// Where the ground bends under a vehicle, its driver goes on this much further, in metres.
const VEHICLE_TRIES: [f32; 3] = [0.0, 3.0, -3.0];
/// The most that a tyre of a parked vehicle is above or in the ground, in metres. A real tyre gives
/// way by as much.
const MOST_TWIST: f32 = 0.02;
/// The share of the drivers who park against the traffic.
const WRONG_WAY: f32 = 0.2;
/// Between two drivers who look for a place in one row, in metres.
const NEXT_DRIVER: (f32, f32) = (6.0, 8.0);
/// Between two rows, in metres. A police check, a rider or a herd that crosses finds room there.
const NEXT_ROW: (f32, f32) = (20.0, 32.0);
/// From this share on, a street is busy, and drivers park on both sides. In a quiet one they park
/// on one side only, so a police check always finds room on the other side.
const BUSY: f32 = 0.7;
/// The same on the main street, where many people and animals cross.
const NEXT_ROW_ON_MAIN: (f32, f32) = (45.0, 80.0);
/// Between the bumpers of two vehicles in a row, in metres: someone on foot can pass.
const IN_A_ROW: f32 = 1.4;
/// No more than this many stand in one row, so a bike always finds a way through.
const LONGEST_ROW: usize = 3;
/// So many drivers look for a place in one row. Some find none, or stay at home.
const LOOK_FOR_A_ROW: usize = 5;
/// The way through between two rows, in metres.
const BETWEEN_ROWS: f32 = 4.0;

/// Tells the numbers of the vehicles from those of the houses.
const PARKED: u64 = 0x7a11;
/// The same for the vehicles that fill the sides of the roads.
const AT_THE_KERB: u64 = 0xCA25;

/// What a place must leave free: houses, lamps and poles, and things.
type Around<'a> = (&'a [Building], &'a [StreetLamp], &'a [Object]);

impl Map {
    /// Finds a place for each of [`Map::vehicles`].
    pub(in crate::map) fn place_vehicles(&self) -> Vec<Vehicle> {
        let (buildings, lamps, objects) = (self.buildings(), self.lamps(), self.objects());
        let (crossings, relief) = (self.crossings(), Relief::of(self));
        let mut vehicles: Vec<Vehicle> = Vec::new();
        vehicles.extend(self.streets.iter().filter_map(|it| warnings::broken_bus(self.region, it)));
        for street in &self.streets {
            let mut rng = self.numbers_of(street.from, PARKED);
            let ground = street.area(0.0).grown(NEAR_A_STREET);
            let map = self.around(street);
            let buildings: Vec<_> =
                buildings.iter().filter(|it| it.area.overlaps(ground)).copied().collect();
            let objects: Vec<_> =
                objects.iter().filter(|it| ground.contains(it.at.0, it.at.1)).copied().collect();
            for side in [-1.0, 1.0] {
                let (least, most) = VEHICLES_APART;
                let mut along = most * rng.f32();
                while along < street.length() {
                    let kind = street.life.parked(&mut rng);
                    let keeps_right = rng.f32() >= WRONG_WAY;
                    let gap = least + (most - least) * rng.f32();
                    let is_free = |it: &Vehicle| {
                        map.can_park(&it.area, (&buildings, &lamps, &objects), &crossings)
                            && vehicles.iter().all(|other| {
                                apart(other.area.middle(), it.area.middle()) >= NOT_FACE_TO_FACE
                                    && !other.area.overlaps(it.area.grown(3.0))
                            })
                    };
                    let place = |kind, more| street.vehicle(kind, side, along + more, keeps_right);
                    let parks = kind.filter(|&kind| is_free(&place(kind, 0.0))).and_then(|kind| {
                        let mut places = VEHICLE_TRIES.into_iter().map(|more| place(kind, more));
                        places.find(|it| is_free(it) && relief.twist(it) <= MOST_TWIST)
                    });
                    vehicles.extend(parks);
                    along += gap;
                }
            }
        }
        self.fill_the_kerbs(&mut vehicles, (&buildings, &lamps, &objects), &crossings, &relief);
        // The place chooses it, so that no other vehicle changes it.
        for vehicle in &mut vehicles {
            let mut rng = self.numbers_of(vehicle.area.middle(), PARKED);
            vehicle.variant = rng.u8(..);
            let other = vehicle.instead(rng.u8(..));
            if relief.twist(&other) <= MOST_TWIST {
                *vehicle = other;
            }
        }
        vehicles
    }

    fn can_park(
        &self,
        area: &Lot,
        (buildings, lamps, objects): (&[Building], &[StreetLamp], &[Object]),
        crossings: &[(f32, f32)],
    ) -> bool {
        let (from_a_house, from_a_pole) = BESIDE_A_VEHICLE;
        let leaves_a_way = |it: &Building| {
            // A bike that slips behind the goods must be able to come out again.
            let way = if it.kind == BuildingKind::Goods { BEHIND_GOODS } else { from_a_house };
            !it.area.overlaps(area.grown(way))
                && !it.area.grown(it.kind.free_around()).overlaps(area)
        };
        let clear = area.grown(from_a_pole);
        let near_a_crossing = area.grown(POLE_FREE);
        self.ground.iter().any(|ground| {
            let inner = ground.grown(-PASSAGE);
            area.corners().iter().all(|&(x, z)| inner.contains(x, z))
        }) && self.streets.iter().all(|street| !street.area(HALF_WIDTH).overlaps(area))
            && self.bumps.iter().all(|bump| !area.overlaps(bump.area(PASSAGE)))
            && crossings.iter().all(|it| !near_a_crossing.contains(it.0, it.1))
            && self.counters().all(|it| !area.overlaps(Area::around(it, AROUND_A_STOP)))
            && buildings.iter().all(leaves_a_way)
            && self.shortcuts.iter().all(|it| !it.free().overlaps(area))
            && scrapyards::yards(&self.places).iter().all(|it| it.is_clear_of(area))
            && lamps.iter().all(|it| !clear.contains(it.at.0, it.at.1))
            && objects.iter().filter_map(Object::solid).all(|it| !clear.overlaps(it))
            // The slowest question comes last.
            && self.waters.leaves(area)
    }

    /// More vehicles where people live and trade. The others are there already, and stay where they
    /// are.
    fn fill_the_kerbs(
        &self,
        vehicles: &mut Vec<Vehicle>,
        (buildings, lamps, objects): Around,
        crossings: &[(f32, f32)],
        relief: &Relief,
    ) {
        // Where the next driver looks on each side, and how many looked. A row goes on around a bend.
        let (mut lane, mut next) = (None, [(0.0, 0); 2]);
        for street in &self.streets {
            let mut rng = self.numbers_of(street.from, AT_THE_KERB);
            let share = street.life.fills_its_kerbs();
            let next_row = if street.main { NEXT_ROW_ON_MAIN } else { NEXT_ROW };
            if lane != Some(street.lane) {
                lane = Some(street.lane);
                next = [(); 2].map(|()| (next_row.1 * rng.f32(), 0));
            }
            let one_side = if street.lane % 2 == 0 { 1.0 } else { -1.0 };
            let sides: &[f32] = if share >= BUSY { &[-1.0, 1.0] } else { &[one_side] };
            let ground = street.area(0.0).grown(NEAR_A_STREET);
            let map = self.around(street);
            let buildings: Vec<_> =
                buildings.iter().filter(|it| it.area.overlaps(ground)).copied().collect();
            let objects: Vec<_> =
                objects.iter().filter(|it| ground.contains(it.at.0, it.at.1)).copied().collect();
            for (&side, next) in sides.iter().zip(&mut next) {
                let (mut along, mut looked) = *next;
                while along < street.length() {
                    let kind = street.life.parked(&mut rng).filter(|_| rng.f32() < share);
                    let keeps_right = rng.f32() >= WRONG_WAY;
                    let place = kind.map(|kind| street.vehicle(kind, side, along, keeps_right));
                    let parks = place.filter(|it| {
                        leaves_a_way_through(it, vehicles)
                            && map.can_park(&it.area, (&buildings, lamps, &objects), crossings)
                            && relief.twist(it) <= MOST_TWIST
                    });
                    vehicles.extend(parks);
                    looked += 1;
                    let ends = looked % LOOK_FOR_A_ROW == 0;
                    let (least, most) = if ends { next_row } else { NEXT_DRIVER };
                    along += least + (most - least) * rng.f32();
                }
                *next = (along - street.length(), looked);
            }
        }
    }
}

impl Vehicle {
    /// Another kind in the middle of the same place: see [`VehicleKind::instead`].
    fn instead(self, number: u8) -> Self {
        let kind = self.kind.instead(number);
        let (length, width, _) = kind.size();
        let half = (length / 2.0, width / 2.0);
        Self { kind, area: Lot::around(self.area.middle(), half, self.towards), ..self }
    }
}

/// Whether a vehicle stands alone, or in a short row with room between the bumpers.
fn leaves_a_way_through(new: &Vehicle, others: &[Vehicle]) -> bool {
    let near = |one: &Vehicle, metres| {
        let area = one.area.grown(metres);
        others.iter().filter(move |it| it.area.overlaps(area))
    };
    // The new one joins every row that it touches.
    let mut row: Vec<&Vehicle> = Vec::new();
    let mut next: Vec<&Vehicle> = near(new, BETWEEN_ROWS).collect();
    while let Some(one) = next.pop() {
        if row.len() >= LONGEST_ROW {
            return false;
        }
        if !row.contains(&one) {
            row.push(one);
            next.extend(near(one, BETWEEN_ROWS).filter(|it| *it != one));
        }
    }
    row.len() < LONGEST_ROW && near(new, IN_A_ROW).next().is_none()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::map::Life;

    #[test]
    fn busy_streets_have_many_vehicles_in_short_rows() {
        let map = Map::first(21);
        let vehicles = map.vehicles();
        let beside = |life: Life| {
            let streets = map.streets.iter().filter(|it| it.life == life);
            let near = |it: &&Vehicle, street: &crate::map::Street| {
                let (x, z) = it.area.middle();
                street.area(12.0).contains(x, z)
            };
            let metres: f32 = streets.clone().map(|it| it.length()).sum();
            let count = vehicles.iter().filter(|it| streets.clone().any(|one| near(it, one)));
            100.0 * count.count() as f32 / metres
        };
        let (axis, trade, quiet) = (beside(Life::Axis), beside(Life::Trade), beside(Life::Quiet));
        println!("{} vehicles, on 100 m: {axis}, {trade}, {quiet}", vehicles.len());
        // The goods of the traders take most of the room beside a street of shops.
        assert!(axis >= 1.5 && trade >= 0.5 && quiet < trade, "{axis} {trade} {quiet}");
        for (number, one) in vehicles.iter().enumerate() {
            let rest = &vehicles[number + 1..];
            assert!(rest.iter().all(|it| !it.area.overlaps(one.area.grown(1.0))), "{one:?}");
        }
    }
}
