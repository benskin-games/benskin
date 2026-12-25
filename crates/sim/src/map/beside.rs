//! What stands beside the streets of a map.

use fastrand::Rng;

use super::{
    AROUND_A_STOP, Area, Building, BuildingKind, HALF_WIDTH, Life, Lot, MAIN_SETBACK, Map, Object,
    ObjectKind, PASSAGE, Street, StreetLamp, Vehicle, building::GOODS_SIZE, holds, landmark,
    street::apart,
};
use crate::{
    arena::Arena, clutter::WASHING_LINE, layout, relief::Relief, shortcut::Shortcut, signs,
    spots::ROOM, warnings, yards,
};

/// Where nothing fits, the next lot along a street is tried this much further.
const NEXT_TRY: f32 = 2.0;
/// Between a bar or a shop and what stands in front of it. It is less than what a bike needs, so
/// the goods of a shop belong to it.
const DOORSTEP: f32 = 0.15;
/// How far past the end of a street the middle of its last building may be, in metres.
const PAST_THE_END: f32 = 6.5;
/// From the middle of a street to the middle of the goods that traders put on it.
pub(crate) const GOODS: f32 = 3.6;
/// Where else along the street a pole may stand when its own place is taken, in metres.
const POLE_TRIES: [f32; 5] = [0.0, 5.0, -5.0, 10.0, -10.0];
/// The way that stays free between the goods of a trader and a pole or a tree, in metres. A bike
/// that slips behind the goods must be able to come out again.
pub(crate) const BEHIND_GOODS: f32 = 3.0;
/// No pole of a street stands closer than this to a crossing.
const POLE_FREE: f32 = 14.0;
/// Nor does a painted sign stand closer than this to one.
const SIGN_FREE: f32 = 8.0;
/// The way that stays free between a vehicle and a house, and between it and a pole, in metres.
const BESIDE_A_VEHICLE: (f32, f32) = (1.2, 0.3);
/// Whatever stands beside a street is closer to it than this, in metres, with all that could be in
/// its way.
const NEAR_A_STREET: f32 = 60.0;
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

impl Map {
    /// The parts between `from` and `to` that no other area covers.
    pub(super) fn hidden(
        &self,
        from: f32,
        to: f32,
        covers: impl Fn(&Area) -> Option<(f32, f32)>,
    ) -> Vec<(f32, f32)> {
        let mut parts = vec![(from, to)];
        for (low, high) in self.ground.iter().filter_map(covers) {
            parts = parts
                .into_iter()
                .flat_map(|(from, to)| [(from, to.min(low)), (from.max(high), to)])
                .filter(|(from, to)| from < to)
                .collect();
        }
        parts
    }

    /// The part of the map around a street, faster to ask for a place beside it.
    pub(crate) fn around(&self, street: &Street) -> Self {
        let near = street.area(0.0).grown(NEAR_A_STREET);
        let streets = self.streets.iter().filter(|it| it.area(0.0).overlaps(near) || *it == street);
        let waters = self.waters.within(&near.bounds());
        Self { streets: streets.copied().collect(), waters, ..self.clone() }
    }

    /// Finds a place for each of [`Map::buildings`].
    pub(super) fn place_buildings(&self) -> Vec<Building> {
        let mut rng = Rng::with_seed(u64::from(self.seed) ^ 0x56);
        let mut buildings = self.landmarks();
        // What a newer street needs goes away, and all others stay where they are.
        let before = self.before_it_grew();
        before.build(&before.streets, &before.crossings(), &mut rng, &mut buildings);
        let crossings = self.crossings();
        let newer = &self.streets[self.first_streets..];
        buildings.retain(|it| {
            let goods = it.kind == BuildingKind::Goods;
            newer.iter().all(|street| !street.area(street.setback() - 0.1).overlaps(it.area))
                && (!goods || self.is_open(&it.area, &crossings))
        });
        let (older, own) = newer.split_at(self.older_streets - self.first_streets);
        self.build(older, &crossings, &mut rng, &mut buildings);
        for street in own {
            let mut rng = self.numbers_of(street.from, 0x56);
            self.build(std::slice::from_ref(street), &crossings, &mut rng, &mut buildings);
        }
        yards::raise_the_monuments(&self.places, &mut buildings);
        landmark::raise(self.region, &self.places, &mut buildings);
        landmark::raise_the_standing(self.region, &mut buildings);
        buildings.retain(|it| self.waters.leaves(&it.area));
        buildings.extend(self.shortcuts.iter().flat_map(Shortcut::buildings));
        buildings
    }

    /// Random numbers that belong to one place, for what this salt says.
    pub(super) fn numbers_of(&self, place: (f32, f32), salt: u64) -> Rng {
        let own = u64::from(place.0.to_bits()) << 32 | u64::from(place.1.to_bits());
        Rng::with_seed(own ^ u64::from(self.seed) ^ salt)
    }

    /// The buildings along these streets, side by side.
    fn build(
        &self,
        streets: &[Street],
        crossings: &[(f32, f32)],
        rng: &mut Rng,
        buildings: &mut Vec<Building>,
    ) {
        for street in streets {
            let ground = street.area(0.0).grown(NEAR_A_STREET);
            let mut near: Vec<_> =
                buildings.iter().filter(|it| it.area.overlaps(ground)).copied().collect();
            let known = near.len();
            for side in [-1.0, 1.0] {
                self.around(street).build_a_side(street, side, crossings, rng, &mut near);
            }
            buildings.extend(near.drain(known..));
        }
    }

    /// The buildings on one side of a street, and the goods on the road in front of them.
    fn build_a_side(
        &self,
        street: &Street,
        side: f32,
        crossings: &[(f32, f32)],
        rng: &mut Rng,
        buildings: &mut Vec<Building>,
    ) {
        let mut done = 0.0;
        // Neighbours differ: the variants of one side follow each other.
        let (mut variant, mut last) = (rng.u8(..), None);
        while done < street.length() {
            let here = street.place(side, done, 0.0);
            let life = if self.is_in_a_zone(here.0, here.1) { street.life } else { Life::OpenRoad };
            let (least, most) = life.gap();
            let gap = least + (most - least) * rng.f32();
            let is_built = rng.f32() < life.density();
            let has_goods = street.life == Life::Trade && rng.f32() < 0.6;
            let has_front = rng.f32() < 0.6;
            let mut kind = life.build(rng);
            if last == Some(kind) && kind != BuildingKind::House {
                kind = life.build(rng);
            }
            let (width, depth, _) = kind.size();
            let middle = done + width / 2.0;
            let front = kind.front().filter(|_| has_front);
            let room = front.map_or(0.0, |front| front.size().1 + DOORSTEP);
            let new = street.building(kind, side, middle, street.setback() + room, variant);
            // The ground in front of it is its own.
            let deep = street.lot(side, middle, street.setback(), (width, depth + room));
            let is_free =
                middle <= street.length() + PAST_THE_END && self.is_free(&deep, buildings);
            if is_free && is_built {
                variant = variant.wrapping_add(1);
                last = Some(kind);
                buildings.push(new);
                buildings.extend(
                    front.map(|front| {
                        street.building(front, side, middle, street.setback(), variant)
                    }),
                );
            }
            if has_goods {
                let from = GOODS - GOODS_SIZE.1 / 2.0;
                let goods = street.building(BuildingKind::Goods, side, middle, from, variant);
                if self.is_open(&goods.area, crossings)
                    && buildings.iter().all(|it| !it.area.overlaps(goods.area.grown(1.5)))
                {
                    buildings.push(goods);
                }
            }
            done += if is_free { width + gap } else { NEXT_TRY };
        }
    }

    /// Finds a place for each of [`Map::objects`].
    pub(super) fn place_objects(&self) -> Vec<Object> {
        let mut shared = Rng::with_seed(u64::from(self.seed) ^ 0x7ee5);
        let buildings = self.buildings();
        let (lamps, crossings) = (self.lamps(), self.crossings());
        let mut objects: Vec<Object> = Vec::new();
        for (at, street) in self.streets.iter().enumerate() {
            let mut own = self.numbers_of(street.from, 0x7ee5);
            let rng = if at < self.older_streets { &mut shared } else { &mut own };
            let ground = street.area(0.0).grown(NEAR_A_STREET);
            let is_near = |(x, z): (f32, f32)| ground.contains(x, z);
            let map = self.around(street);
            let buildings: Vec<_> =
                buildings.iter().filter(|it| it.area.overlaps(ground)).copied().collect();
            let lamps: Vec<_> = lamps.iter().filter(|it| is_near(it.at)).copied().collect();
            let mut near: Vec<_> = objects.iter().filter(|it| is_near(it.at)).copied().collect();
            let known = near.len();
            for object in street.poles_and_signs().into_iter().chain(street.plants(rng)) {
                let tries: &[f32] = if object.kind.is_close() { &POLE_TRIES } else { &[0.0] };
                let places = tries.iter().map(|&along| street.moved(&object, along));
                let has_room = |it: &Object| {
                    crossings.iter().all(|at| apart(*at, it.at) >= POLE_FREE)
                        && map.has_room(it, &buildings, &lamps, &near)
                };
                if let Some(object) = places.into_iter().find(has_room) {
                    near.push(object);
                }
            }
            objects.extend(near.drain(known..));
        }
        let washing: Vec<Object> = self.shortcuts.iter().filter_map(Shortcut::washing).collect();
        for object in yards::chores(&buildings) {
            let far = |other: (f32, f32), least: f32| {
                (other.0 - object.at.0).hypot(other.1 - object.at.1) >= least
            };
            let leaves_a_way = |it: &Building| {
                it.kind != BuildingKind::Goods
                    || it.area.distance(object.at.0, object.at.1) >= BEHIND_GOODS
            };
            // No line hangs through the wall of the neighbour's yard.
            let line = Lot::around(object.at, WASHING_LINE, object.towards);
            let hangs_free = object.kind != ObjectKind::WashingLine
                || buildings.iter().all(|it| !it.area.overlaps(line));
            if hangs_free
                && buildings.iter().all(leaves_a_way)
                && lamps.iter().all(|it| far(it.at, object.kind.room() + 0.5))
                && objects.iter().all(|it| far(it.at, object.kind.room() + it.kind.room()))
                && self.leaves_the_shortcuts(object.at, object.kind.room())
                && !self.waters.is_near(object.at.0, object.at.1, object.kind.room())
            {
                objects.push(object);
            }
        }
        objects.extend(washing);
        for places in signs::wanted(&self.streets, &buildings) {
            let has_room = |it: &Object| {
                crossings.iter().all(|at| apart(*at, it.at) >= SIGN_FREE)
                    && self
                        .streets
                        .iter()
                        .all(|street| !street.area(ROOM).contains(it.at.0, it.at.1))
                    && self.has_room(it, &buildings, &lamps, &objects)
            };
            objects.extend(places.into_iter().find(has_room));
        }
        for plant in layout::plants(self.region) {
            if self.has_room(&plant, &buildings, &lamps, &objects) {
                objects.push(plant);
            }
        }
        objects
    }

    /// Finds a place for each of [`Map::vehicles`].
    pub(super) fn place_vehicles(&self) -> Vec<Vehicle> {
        let mut shared = Rng::with_seed(u64::from(self.seed) ^ 0x7a11);
        let (buildings, lamps, objects) = (self.buildings(), self.lamps(), self.objects());
        let (crossings, relief) = (self.crossings(), Relief::of(self));
        let mut vehicles: Vec<Vehicle> = Vec::new();
        vehicles.extend(self.streets.iter().filter_map(warnings::broken_bus));
        for (at, street) in self.streets.iter().enumerate() {
            let mut own = self.numbers_of(street.from, 0x7a11);
            let rng = if at < self.older_streets { &mut shared } else { &mut own };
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
                    let kind = street.life.parked(rng);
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
        // The place chooses it, so that no other vehicle changes it.
        for vehicle in &mut vehicles {
            vehicle.variant = self.numbers_of(vehicle.area.middle(), 0x7a11).u8(..);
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
        };
        let clear = area.grown(from_a_pole);
        let near_a_crossing = area.grown(POLE_FREE);
        self.ground.iter().any(|ground| {
            let inner = ground.grown(-PASSAGE);
            area.corners().iter().all(|&(x, z)| inner.contains(x, z))
        }) && self.streets.iter().all(|street| !street.area(HALF_WIDTH).overlaps(area))
            && self.waters.leaves(area)
            && self.bumps.iter().all(|bump| !area.overlaps(bump.area(PASSAGE)))
            && crossings.iter().all(|it| !near_a_crossing.contains(it.0, it.1))
            && self.counters().all(|it| !area.overlaps(Area::around(it, AROUND_A_STOP)))
            && buildings.iter().all(leaves_a_way)
            && self.shortcuts.iter().all(|it| !it.free().overlaps(area))
            && lamps.iter().all(|it| !clear.contains(it.at.0, it.at.1))
            && objects.iter().filter_map(Object::solid).all(|it| !clear.overlaps(it))
    }

    fn has_room(
        &self,
        object: &Object,
        buildings: &[Building],
        lamps: &[StreetLamp],
        objects: &[Object],
    ) -> bool {
        let Object { kind, at: (x, z), .. } = *object;
        let room = kind.room();
        let is_close = kind.is_close();
        let leaves_a_way = |it: &Building| {
            it.kind != BuildingKind::Goods
                || kind.trunk().is_none()
                || it.area.distance(x, z) >= BEHIND_GOODS
        };
        let far = |other: (f32, f32), least: f32| (other.0 - x).hypot(other.1 - z) >= least;
        let off_the_streets = self.streets.iter().all(|street| {
            let sides = if is_close { HALF_WIDTH + 2.0 } else { street.setback() + room };
            !street.area(sides).contains(x, z)
        });
        let leaves_the_stops =
            self.counters().all(|it| Area::around(it, AROUND_A_STOP).distance(x, z) > 1.0);
        self.ground.iter().any(|ground| ground.grown(-room).contains(x, z))
            && off_the_streets
            && leaves_the_stops
            && !self.waters.is_near(x, z, room + 1.0)
            && self.leaves_the_shortcuts((x, z), room)
            && Arena::of(&self.places).is_none_or(|it| it.leaves_a_way((x, z), room))
            && buildings.iter().all(|it| it.area.distance(x, z) >= room && leaves_a_way(it))
            && lamps.iter().all(|it| far(it.at, room + 0.5))
            && objects.iter().all(|it| far(it.at, room + it.kind.room()))
    }

    /// Whether something that needs this much room leaves the shortcuts free.
    fn leaves_the_shortcuts(&self, (x, z): (f32, f32), room: f32) -> bool {
        let far = |lot: Lot| lot.distance(x, z) >= room;
        self.shortcuts.iter().all(|it| far(it.free()) && far(it.yard()))
    }

    /// Whether goods on the road leave the crossings and the main road free.
    pub(crate) fn is_open(&self, goods: &Lot, crossings: &[(f32, f32)]) -> bool {
        let near = goods.grown(8.0);
        crossings.iter().all(|at| !near.contains(at.0, at.1))
            && self.streets.iter().all(|street| {
                // Where a lane bends, the goods beside one part leave the other part free.
                let free =
                    if street.main { MAIN_SETBACK } else { GOODS - GOODS_SIZE.1 / 2.0 - 0.1 };
                !street.area(free).overlaps(goods)
            })
            && self.ground.iter().any(|ground| holds(ground, goods))
    }

    fn is_free(&self, area: &Lot, buildings: &[Building]) -> bool {
        let on_the_ground = self.ground.iter().any(|it| holds(&it.grown(-PASSAGE), area));
        let off_the_streets =
            self.streets.iter().all(|street| !street.area(street.setback() - 0.1).overlaps(area));
        let passage = area.grown(PASSAGE);
        let leaves_the_stops =
            self.counters().all(|stop| !area.overlaps(Area::around(stop, AROUND_A_STOP)));
        on_the_ground
            && off_the_streets
            && leaves_the_stops
            && buildings.iter().all(|it| !it.area.overlaps(passage))
    }
}
