//! Where people stand in the streets: beside a road, or at the counter of a shop.

use crate::{
    map::{
        Building, BuildingKind, CHAIR, Crop, Life, Lot, Map, Object, ObjectKind, PlaceKind, Street,
    },
    way_home::{BODY, Ways},
};

use super::{
    Place, length, minus, mixed,
    people::{is_school_way, share_outside},
    share_of,
};

/// One place for each of these metres of a side of a street.
const APART: f32 = 3.5;
/// From the edge of the road to someone who stands beside it, at least and at most, in metres.
const BESIDE: (f32, f32) = (1.2, 2.8);
/// The same beside a boardwalk: on the planks between it and the porch of a house.
const BEFORE_A_PORCH: (f32, f32) = (0.65, 1.05);
/// From one place beside a boardwalk to the next, in metres: only some have planks under them.
const APART_ON_PLANKS: f32 = 1.75;
/// The room around someone who stands, or around a few who talk, in metres. The body is in it.
const ROOM: f32 = 0.55;
/// From the front of a shop to whoever buys there: the first of these with room, in metres.
const BEFORE_THE_FRONT: [f32; 9] = [0.8, 1.1, 1.4, 1.7, 2.0, 2.3, 2.6, 2.9, 3.2];
/// How many of the tables of a bar have guests, at least, from 0 to 1.
const AT_A_BAR: f32 = 0.8;
/// Whoever stands this near to a school is there because of it, in metres.
const BY_A_SCHOOL: f32 = 32.0;
/// A street in front of a school fills before all others while pupils are on their way.
const SCHOOL_IS_OUT: f32 = 2.0;
/// Nobody lingers this near to a police check, in metres.
const FREE_CHECK: f32 = 25.0;

/// Whoever gets up from a table stands this far in front of it, in metres.
const GETS_UP: f32 = 1.7;
/// Nobody else lingers this near to that place, in metres.
const FREE_FRONT: f32 = 2.1;

/// How far from the middle of a bush of coffee its picker stands, in metres.
const BESIDE_COFFEE: f32 = 1.35;
/// One plant of tea or coffee out of this many has someone beside it.
const PLANTS_FOR_ONE: u64 = 40;
/// The hours of work in a field.
const WORKS: (f32, f32) = (6.5, 17.0);

/// What someone does at a place.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum HauntKind {
    /// They talk, or look at the street.
    Roadside,
    /// They buy something.
    Counter,
    /// They sit at a table in front of a bar.
    Table,
    /// They pick tea or coffee between two rows.
    Field,
}

impl HauntKind {
    /// Whether nobody walks there from the streets: its people are there already, or not at all.
    #[must_use]
    pub fn is_apart(self) -> bool {
        matches!(self, Self::Table | Self::Field)
    }
}

/// A place where people stand.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Haunt {
    /// What they do there.
    pub kind: HauntKind,
    /// Its middle.
    pub at: Place,
    /// Which way someone alone looks there. At a table, that is from the left chair to the right one.
    pub towards: Place,
    /// How many people its street has, from 0 to 1.
    pub crowd: f32,
    /// Whether it is in front of a school, where pupils meet.
    pub is_by_a_school: bool,
    /// Whether it still has people when the shops are closed.
    pub is_late: bool,
    /// Its place in the order in which the street fills, from 0 to 1.
    pub turn: f32,
}

/// Every place of a map where people may stand. Whether something is in the way there is only
/// asked when someone goes there: a town has thousands of them, and the player sees few.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Haunts(Vec<Haunt>);

impl Haunts {
    /// The places of this map. A map that shows what is behind its gates has the places there too.
    #[must_use]
    pub fn of(map: &Map) -> Self {
        let mut all = Self::on(map.alone());
        all.0.retain(|it| map.is_own(it.at));
        for (join, there) in map.joins() {
            let near = Self::on(there).0.into_iter().filter(|it| join.shows(it.at));
            all.0.extend(near.map(|it| Haunt {
                at: join.laid().out(it.at),
                towards: join.laid().turned(it.towards),
                ..it
            }));
        }
        all
    }

    fn on(map: &Map) -> Self {
        let checks = map.places.iter().filter(|it| it.kind == PlaceKind::PoliceCheck);
        let checks: Vec<Place> = checks.map(|it| it.at).collect();
        let is_free = |at: Place| checks.iter().all(|it| length(minus(at, *it)) > FREE_CHECK);
        let buildings = map.buildings();
        let schools: Vec<Place> =
            buildings.iter().filter(|it| is_a_school(it.kind)).map(|it| it.area.middle()).collect();
        let by_a_school = |mut it: Haunt| {
            let near = |school: &Place| length(minus(it.at, *school)) < BY_A_SCHOOL;
            it.is_by_a_school = schools.iter().any(near);
            it
        };
        let counters = buildings.iter().filter_map(|it| counter(it, &map.streets));
        let tables: Vec<_> = buildings.iter().flat_map(|it| tables(it, &map.streets)).collect();
        let fronts: Vec<Place> =
            tables.iter().map(|it| before_the_table(it.at, it.towards).0).collect();
        // Or they would stand in the guests who get up.
        let is_apart =
            |it: &Haunt| fronts.iter().all(|front| length(minus(it.at, *front)) > FREE_FRONT);
        // A place over open water, or in a house on narrow planks, would take the turn of one where
        // people can stand.
        let lanes = map.streets.iter().map(|it| it.area(it.half_width));
        let taken: Vec<Lot> = buildings.iter().map(|it| it.area.grown(BODY)).chain(lanes).collect();
        let has_a_stand = |it: &Haunt| {
            let (x, z) = it.at;
            let is_free = || taken.iter().all(|lot| lot.distance(x, z) > ROOM);
            map.waters.has_a_stand(x, z, ROOM) && (!map.waters.has_a_deck_at(x, z) || is_free())
        };
        let beside = map.streets.iter().flat_map(beside).filter(is_apart).filter(has_a_stand);
        let objects = map.objects();
        let fields = objects.iter().filter_map(between_the_rows);
        let all = beside.chain(counters).map(by_a_school).chain(tables).chain(fields);
        Self(all.filter(|it| is_free(it.at)).collect())
    }

    /// All of them. The number of a place is its number in this list.
    #[must_use]
    pub fn all(&self) -> &[Haunt] {
        &self.0
    }

    /// The numbers of those between `least` and `most` metres from a place.
    pub fn around(&self, at: Place, least: f32, most: f32) -> impl Iterator<Item = usize> {
        let away = move |haunt: &Haunt| length(minus(haunt.at, at));
        let all = self.0.iter().enumerate();
        all.filter(move |it| (least..most).contains(&away(it.1))).map(|it| it.0)
    }
}

impl Haunt {
    fn new(kind: HauntKind, at: Place, towards: Place, life: Life) -> Self {
        let seed = mixed(u64::from(at.0.to_bits()) << 32 | u64::from(at.1.to_bits()));
        let is_late = matches!(life, Life::Trade | Life::Crafts | Life::Axis | Life::Station);
        Self {
            kind,
            at,
            towards,
            crowd: crowd(life),
            is_late,
            is_by_a_school: false,
            turn: share_of(seed),
        }
    }

    /// The share of its people who are there at this hour, from 0 to 1. It is more than 1 in front of a
    /// school at noon, whose pupils do not care how quiet the street is.
    #[must_use]
    pub fn share(&self, hour: f32, rains: bool) -> f32 {
        let (begins, ends) = WORKS;
        if self.kind == HauntKind::Field && !(begins..ends).contains(&hour) {
            return 0.0;
        }
        let share = share_outside(hour, rains, self.is_late);
        let is_full = self.is_by_a_school && is_school_way(hour);
        if is_full { share * SCHOOL_IS_OUT / self.crowd } else { share }
    }
}

/// The buildings that pupils come out of: the way in counts, not the houses in the yard.
fn is_a_school(kind: BuildingKind) -> bool {
    matches!(kind, BuildingKind::LyceeGate | BuildingKind::Lycee)
}

/// How many people a street like this has, from 0 to 1.
fn crowd(life: Life) -> f32 {
    match life {
        Life::Trade | Life::Station => 1.0,
        Life::Axis | Life::Crafts | Life::Stilts => 0.9,
        Life::Avenue | Life::OldHomes | Life::Ministries | Life::Fishers | Life::Students => 0.7,
        Life::Homes | Life::Campus => 0.6,
        // The gates are closed, and people come for the stalls beside them.
        Life::Lowland | Life::Works => 0.4,
        Life::NewHomes | Life::Estate | Life::Hamlet | Life::Port => 0.35,
        Life::Quiet | Life::Quarry => 0.15,
        Life::OpenRoad => 0.04,
        Life::Forest => 0.0,
    }
}

fn beside(street: &Street) -> impl Iterator<Item = Haunt> {
    let is_over_water = street.life == Life::Stilts;
    let apart = if is_over_water { APART_ON_PLANKS } else { APART };
    let steps = 1..(street.length() / apart) as u16;
    steps.flat_map(move |step| {
        [-1.0, 1.0].map(|side| {
            let seed = mixed(u64::from(step) << 1 | u64::from(side > 0.0));
            let (least, most) = if is_over_water { BEFORE_A_PORCH } else { BESIDE };
            let out = street.half_width + least + (most - least) * share_of(seed);
            let along = f32::from(step) * apart + 1.6 * share_of(mixed(seed)) - 0.8;
            let (at, middle) = (street.point(along, side * out), street.point(along, 0.0));
            let way = minus(middle, at);
            let towards = (way.0 / out, way.1 / out);
            Haunt::new(HauntKind::Roadside, at, towards, street.life)
        })
    })
}

/// The people at the stands and the goods of the markets are not from here.
fn counter(building: &Building, streets: &[Street]) -> Option<Haunt> {
    use BuildingKind::{Butcher, Callbox, Kitchen, Shop, SoyaGrill};
    if !matches!(building.kind, Shop | Kitchen | Callbox | SoyaGrill | Butcher) {
        return None;
    }
    let (at, (x, z)) = (building.area.middle(), building.towards);
    let life = life_at(at, streets)?;
    // The place is found where someone goes there: here it is right before the front.
    let depth = building.kind.size().1 / 2.0;
    let place = (at.0 + x * depth, at.1 + z * depth);
    Some(Haunt::new(HauntKind::Counter, place, (-x, -z), life))
}

/// The life of the nearest street.
fn life_at(at: Place, streets: &[Street]) -> Option<Life> {
    let away = |street: &&Street| length(minus(street.nearest(at.0, at.1), at));
    let nearest = streets.iter().min_by(|one, other| away(one).total_cmp(&away(other)));
    nearest.map(|it| it.life)
}

/// The tables in front of a bar. They have people until late, whatever the street is.
fn tables(building: &Building, streets: &[Street]) -> impl Iterator<Item = Haunt> {
    let (at, (x, z)) = (building.area.middle(), building.towards);
    let along = building.kind.tables(building.variant).iter();
    let life = if along.len() == 0 { None } else { life_at(at, streets) };
    along.zip(life.into_iter().cycle()).map(move |(metres, life)| {
        let place = (at.0 + z * metres, at.1 - x * metres);
        let haunt = Haunt::new(HauntKind::Table, place, (z, -x), life);
        Haunt { crowd: haunt.crowd.max(AT_A_BAR), is_late: true, ..haunt }
    })
}

/// Someone who picks tea or coffee here. A plant of tea is two rows, and they stand between them. They
/// stand in front of a bush of coffee.
fn between_the_rows(plant: &Object) -> Option<Haunt> {
    let away = match plant.kind {
        ObjectKind::Crop(Crop::Tea) => 0.0,
        ObjectKind::Crop(Crop::Coffee) => BESIDE_COFFEE,
        _ => return None,
    };
    let (x, z) = plant.at;
    let seed = mixed(u64::from(z.to_bits()) << 32 | u64::from(x.to_bits()));
    let side = if seed & 1 == 0 { 1.0 } else { -1.0 };
    let haunt = Haunt::new(HauntKind::Field, (x, z - side * away), (0.0, side), Life::Trade);
    (seed >> 8).is_multiple_of(PLANTS_FOR_ONE).then_some(Haunt { is_late: false, ..haunt })
}

/// The place and the look of a guest at a table: the first one sits on the left chair.
pub(super) fn chair(table: Place, (x, z): Place, guest: usize) -> (Place, Place) {
    let side = if guest == 0 { -1.0 } else { 1.0 };
    let (right, back) = (side * CHAIR.0, -side * CHAIR.1);
    // The front of the bar looks towards (-z, x).
    let place = (table.0 + x * right - z * back, table.1 + z * right + x * back);
    (place, (-x * side, -z * side))
}

/// The place in front of a table for those who get up from it. They look at the street.
pub(super) fn before_the_table(table: Place, (x, z): Place) -> (Place, Place) {
    let front = (-z, x);
    ((table.0 + front.0 * GETS_UP, table.1 + front.1 * GETS_UP), front)
}

/// Where someone really stands at this place, away from those who are `taken` already.
pub(super) fn stand_at(haunt: &Haunt, ways: &Ways, taken: &[Place]) -> Option<Place> {
    let is_alone = |at: Place| taken.iter().all(|it| length(minus(*it, at)) > 1.6);
    match haunt.kind {
        HauntKind::Roadside => Some(haunt.at).filter(|&at| is_alone(at) && ways.has_room(at, ROOM)),
        HauntKind::Table | HauntKind::Field => Some(haunt.at).filter(|&at| is_alone(at)),
        HauntKind::Counter => BEFORE_THE_FRONT
            .iter()
            .map(|out| (haunt.at.0 - haunt.towards.0 * out, haunt.at.1 - haunt.towards.1 * out))
            .find(|&at| ways.has_room(at, 0.05))
            .filter(|&at| is_alone(at)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        region::Region,
        townsfolk::{Company, Does, Seen, Walker},
    };

    fn field() -> (Map, Vec<Haunt>) {
        let map = Map::of(Region::SlopeTown, 21);
        let all = Haunts::of(&map).0;
        (map, all.into_iter().filter(|it| it.kind == HauntKind::Field).collect())
    }

    #[test]
    fn some_people_pick_tea_by_day_and_nobody_at_night() {
        let (_, pickers) = field();
        assert!((8..40).contains(&pickers.len()), "{}", pickers.len());
        assert!(pickers.iter().all(|it| it.share(10.0, false) > 0.5));
        assert!(pickers.iter().all(|it| it.share(20.0, false) == 0.0));
    }

    #[test]
    fn who_picks_tea_moves_along_the_row_and_never_through_the_plants() {
        let (map, pickers) = field();
        let ways = Ways::of(&map, Vec::new(), &[]);
        let haunts = Haunts::default();
        let mut company = Company::at((1, 7), &pickers[0], 10.0, &ways, &[]).expect("free ground");
        assert!(company.members().iter().map(|it| it.who).eq([Walker::Picker]));
        let mut moved = 0.0_f32;
        for _ in 0..180 * 16 {
            if company.wants_to_go() {
                company.think(&haunts, &ways, &[]);
            }
            company.step(1.0 / 16.0, 1.0, Seen::default());
            let (along, across) = minus(company.members()[0].at, pickers[0].at);
            assert!(along.abs() < 2.0 && across.abs() < 0.01, "{along} {across}");
            moved = moved.max(along.abs());
        }
        assert!(moved > 0.8 && matches!(company.does(), Does::Stands(HauntKind::Field, _)));
    }
}
