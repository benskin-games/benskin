//! What stands beside the streets of a map.

use super::{
    AROUND_A_STOP, Area, Building, BuildingKind, HALF_WIDTH, Life, Lot, MAIN_SETBACK, Map, Object,
    ObjectKind, Street, StreetLamp, building::GOODS_SIZE, landmark, street::apart,
};
use crate::{
    clutter::WASHING_LINE, dam::Dam, layout, shortcut::Shortcut, signs, spots::ROOM, warnings,
    yards,
};

/// From the middle of a street to the middle of the goods that traders put on it.
pub(crate) const GOODS: f32 = 3.6;
/// Where else along the street a pole may stand when its own place is taken, in metres.
const POLE_TRIES: [f32; 5] = [0.0, 5.0, -5.0, 10.0, -10.0];
/// The way that stays free between the goods of a trader and a pole or a tree, in metres. A bike
/// that slips behind the goods must be able to come out again.
pub(crate) const BEHIND_GOODS: f32 = 3.0;
/// The same as [`GOODS`] beside a main street. People wait and police stop riders nearer to its road.
const GOODS_BESIDE_THE_MAIN_STREET: f32 = 9.1;
/// The same beside a road between two towns: the cars pass on it.
const GOODS_BESIDE_A_HIGHWAY: f32 = 4.8;

/// From the middle of a street to the middle of the goods that traders lay out beside it, in metres.
pub(crate) fn goods_beside(street: &Street) -> f32 {
    match street {
        Street { main: true, .. } => GOODS_BESIDE_THE_MAIN_STREET,
        Street { highway: true, .. } => GOODS_BESIDE_A_HIGHWAY,
        _ => GOODS,
    }
}
/// No pole of a street stands closer than this to a crossing.
const POLE_FREE: f32 = 14.0;
/// Nor does a painted sign stand closer than this to one.
const SIGN_FREE: f32 = 8.0;
/// Whatever stands beside a street is closer to it than this, in metres, with all that could be in
/// its way.
pub(super) const NEAR_A_STREET: f32 = 60.0;

mod parking;

use parking::BESIDE_A_VEHICLE;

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

    /// Finds a place for each of [`Map::buildings`]. Stands, booths and walls fill much of the ground
    /// between the houses.
    pub(super) fn place_buildings(&self) -> Vec<Building> {
        let mut buildings = self.houses();
        buildings.extend(self.fillings(&buildings));
        // The broken bus came first.
        let buses = self.streets.iter().filter_map(|it| warnings::broken_bus(self.region, it));
        let ground: Vec<_> = buses.map(|it| it.area.grown(BESIDE_A_VEHICLE.0)).collect();
        buildings.retain(|it| ground.iter().all(|bus| !it.area.overlaps(*bus)));
        let mut buildings = self.aged(buildings);
        // Beside a bend, and where a landmark brings a building of its own along.
        buildings.retain(|it| self.leaves_the_roads(it));
        buildings
    }

    /// The buildings without what fills the ground between them.
    pub(crate) fn houses(&self) -> Vec<Building> {
        let mut buildings = self.landmarks();
        let crossings = self.crossings();
        for street in &self.streets {
            // Its own random numbers, so that a change in one street moves few houses of another.
            let mut rng = self.numbers_of(street.from, 0x56);
            self.build(std::slice::from_ref(street), &crossings, &mut rng, &mut buildings);
        }
        yards::raise_the_monuments(&self.places, &mut buildings);
        landmark::raise(&self.places, &mut buildings);
        landmark::raise_the_standing(self.region, &mut buildings);
        buildings.retain(|it| self.waters.carries(&it.area));
        landmark::open_the_huts(self.region, &mut buildings);
        buildings.extend(self.shortcuts.iter().flat_map(Shortcut::buildings));
        buildings
    }

    /// Finds a place for each of [`Map::objects`].
    pub(super) fn place_objects(&self) -> Vec<Object> {
        let buildings = self.buildings();
        let (lamps, crossings) = (self.lamps(), self.crossings());
        let mut objects: Vec<Object> = Vec::new();
        for street in &self.streets {
            let mut rng = self.numbers_of(street.from, 0x7ee5);
            let ground = street.area(0.0).grown(NEAR_A_STREET);
            let is_near = |(x, z): (f32, f32)| ground.contains(x, z);
            let map = self.around(street);
            let buildings: Vec<_> =
                buildings.iter().filter(|it| it.area.overlaps(ground)).copied().collect();
            let lamps: Vec<_> = lamps.iter().filter(|it| is_near(it.at)).copied().collect();
            let mut near: Vec<_> = objects.iter().filter(|it| is_near(it.at)).copied().collect();
            let known = near.len();
            let signs = warnings::beside(self.region, street);
            let wanted = street.poles().into_iter().chain(signs).chain(street.plants(&mut rng));
            for object in wanted {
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
                && self.is_beside_the_roads(object.at)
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
        // The workers of the dam cleared their site before they left.
        if let Some(dam) = Dam::of(self) {
            let is_plant = |kind| matches!(kind, ObjectKind::Bush | ObjectKind::BananaPlant);
            let site = dam.site();
            objects.retain(|it| !is_plant(it.kind) || site.distance(it.at.0, it.at.1) > 1.0);
        }
        objects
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
            && self.is_beside_the_roads((x, z))
            && leaves_the_stops
            && !self.waters.is_near(x, z, room + 1.0)
            && self.leaves_the_shortcuts((x, z), room)
            && landmark::leaves_a_way(&self.places, (x, z), room)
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
                let has_traders = !street.main || street.life == Life::Trade;
                let before_the_goods = goods_beside(street) - GOODS_SIZE.1 / 2.0 - 0.1;
                let free = if has_traders { before_the_goods } else { MAIN_SETBACK };
                !street.area(free).overlaps(goods)
            })
            && self.holds(goods, 0.0)
    }
}
