//! The buildings along a street, in a row on each side.

use fastrand::Rng;

use super::{
    AROUND_A_STOP, Area, Building, BuildingKind, Life, Lot, Map, PASSAGE, Street,
    beside::{NEAR_A_STREET, goods_beside},
    building::GOODS_SIZE,
    landmark,
};

/// Where nothing fits, the next lot along a street is tried this much further.
const NEXT_TRY: f32 = 1.0;
/// Between a bar or a shop and what stands in front of it. It is less than what a bike needs, so
/// the goods of a shop belong to it.
const DOORSTEP: f32 = 0.15;
/// How far past the end of a street the middle of its last building may be, in metres.
const PAST_THE_END: f32 = 6.5;
/// Between two houses that stand against each other, at least and at most, in metres. Nobody gets
/// in there: any more would catch a bike, unless it is a whole [`PASSAGE`].
pub(super) const AGAINST: (f32, f32) = (0.3, 0.6);

impl BuildingKind {
    /// What stands in front of it, on its own ground.
    pub(super) fn front(self) -> Option<Self> {
        match self {
            Self::Bar => Some(Self::Terrace),
            Self::Shop => Some(Self::Display),
            Self::LectureHall => Some(Self::NoticeBoard),
            _ => None,
        }
    }

    /// How far along the front it stands from the middle, in metres. People walk between tables and
    /// goods, but a board would close the door.
    pub(super) fn beside_the_door(self) -> f32 {
        if self == Self::NoticeBoard { 9.0 } else { 0.0 }
    }
}

impl Map {
    /// The buildings along these streets, side by side.
    pub(super) fn build(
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
        // The lot that this one stands against, if any.
        let mut neighbour: Option<Lot> = None;
        while done < street.length() {
            let here = street.place(side, done, 0.0);
            let life = if self.is_in_a_zone(here.0, here.1) { street.life } else { Life::OpenRoad };
            let is_against = rng.f32() < life.closeness();
            let (least, most) = if is_against { AGAINST } else { life.gap() };
            let gap = least + (most - least) * rng.f32();
            let is_built = rng.f32() < life.density();
            let mut next_to = None;
            let has_goods = street.life == Life::Trade && rng.f32() < 0.6;
            let has_front = rng.f32() < 0.6;
            let mut kind = life.build(rng);
            if last == Some(kind) && kind != BuildingKind::House {
                kind = life.build(rng);
            }
            // The ground of a building and of what stands in front of it.
            let lot = |kind: BuildingKind| {
                let (width, depth, _) = kind.size();
                let front = kind.front().filter(|_| has_front);
                let room = front.map_or(0.0, |front| front.size().1 + DOORSTEP);
                let middle = done + width / 2.0;
                let deep = street.lot(side, middle, street.setback(), (width, depth + room));
                (middle <= street.length() + PAST_THE_END).then_some((kind, front, room, deep))
            };
            // Where there is no room for a large building, people put up a smaller one.
            let mut kinds = std::iter::once(kind)
                .chain(life.smaller().iter().copied())
                .map(|kind| self.kind_on_a_slope(kind, street, side, done));
            let free = kinds
                .find_map(|kind| lot(kind).filter(|it| self.is_free(&it.3, neighbour, buildings)));
            let width = free.map_or(kind, |it| it.0).size().0;
            let middle = done + width / 2.0;
            if let Some((kind, front, room, deep)) = free.filter(|_| is_built) {
                let new = street.building(kind, side, middle, street.setback() + room, variant);
                variant = variant.wrapping_add(1);
                last = Some(kind);
                next_to = is_against.then_some(deep);
                buildings.push(new);
                buildings.extend(front.map(|front| {
                    street.building(
                        front,
                        side,
                        middle + front.beside_the_door(),
                        street.setback(),
                        variant,
                    )
                }));
            }
            if has_goods {
                let from = goods_beside(street) - GOODS_SIZE.1 / 2.0;
                let goods = street.building(BuildingKind::Goods, side, middle, from, variant);
                if self.is_open(&goods.area, crossings)
                    && buildings.iter().all(|it| !it.area.overlaps(goods.area.grown(1.5)))
                {
                    buildings.push(goods);
                }
            }
            neighbour = next_to;
            done += if free.is_some() { width + gap } else { NEXT_TRY };
        }
    }

    /// Whether a building has room there, with a passage to all others but its neighbour in the row.
    fn is_free(&self, area: &Lot, neighbour: Option<Lot>, buildings: &[Building]) -> bool {
        let (close, passage) = (area.grown(AGAINST.0 / 2.0), area.grown(PASSAGE));
        let is_neighbour = |it: &Building| neighbour.is_some_and(|lot| lot.overlaps(it.area));
        self.has_a_lot(area)
            && buildings.iter().all(|it| {
                !it.area.overlaps(close) && (is_neighbour(it) || !it.area.overlaps(passage))
            })
    }

    /// Whether this is ground beside the streets, where a building may stand.
    pub(super) fn has_a_lot(&self, area: &Lot) -> bool {
        let on_the_ground = self.holds(area, PASSAGE);
        let off_the_streets =
            self.streets.iter().all(|street| !street.area(street.setback() - 0.1).overlaps(area));
        let leaves_the_stops =
            self.counters().all(|stop| !area.overlaps(Area::around(stop, AROUND_A_STOP)));
        let leaves_the_churches =
            || landmark::forecourts(self.region).all(|place| !place.overlaps(*area));
        on_the_ground && off_the_streets && leaves_the_stops && leaves_the_churches()
    }
}
