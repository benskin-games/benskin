//! Where the poles stand, and which cables hang between them. All of it follows the streets of the
//! map, so a new street brings its own poles and cables.

use super::{Cable, CableKind, End, IN_THE_WAY, Network, POINTS, Pole, apart, hang, length};
use crate::{
    cars::{LINE, lanes},
    clutter::{Clutter, clutter},
    map::{
        Building, BuildingKind, HALF_WIDTH, Life, Lot, Map, Object, ObjectKind, POLE_ASIDE, Street,
        StreetLamp, Vehicle,
    },
};

type Point = (f32, f32);

/// How high the lines, the wires to the houses and the low wires leave a pole.
const LINE_UP: f32 = 7.2;
const SERVICE_UP: f32 = 6.6;
const LOW_UP: f32 = 6.1;
/// The longest way from one pole to the next.
const LONGEST_LINE: f32 = 62.0;
/// The longest wire to a house.
const LONGEST_SERVICE: f32 = 24.0;
/// How far the middle of a line and of a wire hangs down, as a share of its span.
const LINE_SAG: f32 = 0.022;
const SERVICE_SAG: f32 = 0.03;
/// The most wires to houses at one pole.
const MOST_SERVICES: usize = 4;
/// A wire comes from the front of a house: this is the cosine of the widest angle.
const FROM_THE_FRONT: f32 = 0.35;
/// A wire that is not a low one leaves this much height over a road.
const OVER_A_ROAD: f32 = 3.2;
/// Free air on each side of a cable.
const AIR: f32 = 0.35;
/// The lowest point of a low wire.
const LOWEST: f32 = 1.35;
/// A low wire goes almost straight over the street: this is the cosine of the widest angle.
const STRAIGHT_OVER: f32 = 0.85;
/// No low wire hangs closer than this to a crossing, or to another one.
const LOW_FREE: (f32, f32) = (18.0, 130.0);
/// Nor to the goods of a trader, which already make the road narrow.
const LOW_FROM_GOODS: f32 = 9.0;
/// How far from the middle of the road a low wire is in the way, and where it is not: a bike needs two
/// metres beside it.
const CLOSED_AND_FREE: [f32; 2] = [-1.5, HALF_WIDTH - 1.0];
/// The kinds of streets where people pull a wire over the road, where no car drives.
const PULL_THEIR_OWN: [Life; 8] = [
    Life::OldHomes,
    Life::NewHomes,
    Life::Homes,
    Life::Lowland,
    Life::Fishers,
    Life::Trade,
    Life::Station,
    Life::Crafts,
];

/// What stands on the map, where a cable may touch it.
pub(super) struct Around<'a> {
    pub(super) map: &'a Map,
    pub(super) buildings: Vec<Building>,
    lamps: Vec<StreetLamp>,
    pub(super) objects: Vec<Object>,
    pub(super) vehicles: Vec<Vehicle>,
    /// The ground that the traders take, with their goods or a whole stand.
    goods: Vec<Lot>,
}

impl<'a> Around<'a> {
    pub(super) fn new(map: &'a Map) -> Self {
        let buildings = map.buildings();
        let goods = buildings.iter().filter(|it| it.kind == BuildingKind::Goods);
        let pitches = clutter(map).into_iter().filter(|it| matches!(it.kind, Clutter::Market(_)));
        let goods = goods.map(|it| it.area).chain(pitches.map(|it| it.area)).collect();
        Self {
            map,
            buildings,
            goods,
            lamps: map.lamps(),
            objects: map.objects(),
            vehicles: map.vehicles(),
        }
    }

    pub(super) fn network(&self) -> Network {
        let is_pole = |it: &&Object| it.kind == ObjectKind::PowerPole;
        let height = ObjectKind::PowerPole.trunk().map_or(0.0, |(.., height)| height);
        let poles = self.objects.iter().filter(is_pole);
        let poles = poles.map(|it| Pole { at: it.at, height, towards: it.towards });
        let mut network =
            Network { poles: poles.collect(), cables: Vec::new(), high: self.high_voltage() };
        self.lines(&mut network);
        self.low_wires(&mut network);
        self.services(&mut network);
        network
    }

    /// From each pole to the next one of its lane, then between the lanes.
    fn lines(&self, network: &mut Network) {
        let poles = &network.poles;
        let mut parts: Vec<usize> = (0..poles.len()).collect();
        let mut arms = vec![0; poles.len()];
        let mut lines = Vec::new();
        let mut join = |one: usize, other: usize, arms: &mut Vec<u8>| {
            let (part, gone) = (parts[one], parts[other]);
            let line = self.line(poles, one, other).filter(|_| part != gone);
            if let Some(line) = line {
                lines.push(line);
                arms[one] += 1;
                arms[other] += 1;
                parts.iter_mut().filter(|it| **it == gone).for_each(|it| *it = part);
            }
        };
        let mut along: Vec<(u16, f32, usize)> = (0..)
            .zip(poles)
            .filter_map(|(number, pole)| {
                let (street, along) = self.street_of(pole)?;
                Some((street.lane, street.before + along, number))
            })
            .collect();
        along.sort_by(|one, other| one.0.cmp(&other.0).then(one.1.total_cmp(&other.1)));
        for two in along.windows(2).filter(|two| two[0].0 == two[1].0) {
            join(two[0].2, two[1].2, &mut arms);
        }
        // Where a line of poles ends, it takes its power from the nearest other one.
        let mut pairs: Vec<(f32, usize, usize)> = Vec::new();
        for (one, pole) in poles.iter().enumerate() {
            let others = poles.iter().enumerate().skip(one + 1);
            let near = others.map(|(other, it)| (between(pole.at, it.at), one, other));
            pairs.extend(near.filter(|(far, ..)| *far <= LONGEST_LINE));
        }
        pairs.sort_by(|one, other| one.0.total_cmp(&other.0));
        for (_, one, other) in pairs {
            if arms[one] < 2 || arms[other] < 2 {
                join(one, other, &mut arms);
            }
        }
        network.cables.extend(lines);
    }

    fn line(&self, poles: &[Pole], from: usize, to: usize) -> Option<Cable> {
        let ends = [from, to].map(|pole| up(poles[pole].at, LINE_UP));
        let span = apart(ends[0], ends[1]);
        let length = length(span, LINE_SAG * span);
        let is_free = span <= LONGEST_LINE && self.is_clear(&hang(ends[0], ends[1], length), None);
        let kind = CableKind::Line;
        is_free.then_some(Cable { kind, from, height: LINE_UP, to: End::Pole(to), length })
    }

    /// The street beside which a pole stands, and how far along it.
    fn street_of(&self, pole: &Pole) -> Option<(&Street, f32)> {
        self.map.streets.iter().find_map(|street| {
            let place = street.locate(pole.at.0, pole.at.1);
            let is_beside = (place.across - POLE_ASIDE).abs() < 0.05 && place.beyond == 0.0;
            is_beside.then_some((street, place.along))
        })
    }

    /// The wires to the houses, from the nearest pole that has a free way to it.
    fn services(&self, network: &mut Network) {
        let mut wires = vec![0; network.poles.len()];
        for building in &self.buildings {
            let Some(end) = service(building) else { continue };
            if network.cables.iter().any(|it| it.to == end) {
                continue;
            }
            let near = self.poles_near(&network.poles, building, end);
            let free = near.into_iter().filter(|(_, pole)| wires[*pole] < MOST_SERVICES);
            let wire = free.into_iter().find_map(|(span, pole)| {
                let sag = SERVICE_SAG * span;
                self.wire(&network.poles, (pole, SERVICE_UP), end, sag, building)
            });
            if let Some(wire) = wire {
                wires[wire.from] += 1;
                network.cables.push(wire);
            }
        }
    }

    /// The poles in front of a building, the nearest one first, with their distance.
    fn poles_near(&self, poles: &[Pole], building: &Building, end: End) -> Vec<(f32, usize)> {
        let End::House { at, .. } = end else { return Vec::new() };
        let mut near: Vec<(f32, usize)> = (0..)
            .zip(poles)
            .map(|(number, pole)| (between(at, pole.at), number, pole))
            .filter(|(far, _, pole)| {
                let ahead = (pole.at.0 - at.0) * building.towards.0
                    + (pole.at.1 - at.1) * building.towards.1;
                *far <= LONGEST_SERVICE && ahead >= FROM_THE_FRONT * far
            })
            .map(|(far, number, _)| (far, number))
            .collect();
        near.sort_by(|one, other| one.0.total_cmp(&other.0));
        near
    }

    fn wire(
        &self,
        poles: &[Pole],
        (from, height): (usize, f32),
        to: End,
        sag: f32,
        building: &Building,
    ) -> Option<Cable> {
        let End::House { at, height: end } = to else { return None };
        let ends = [up(poles[from].at, height), up(at, end)];
        let length = length(apart(ends[0], ends[1]), sag);
        let points = hang(ends[0], ends[1], length);
        let is_free = self.is_clear(&points, Some(building)) && self.is_over_the_roads(&points);
        is_free.then_some(Cable { kind: CableKind::Service, from, height, to, length })
    }

    /// The wires that people pulled over the street, low enough to be in the way.
    fn low_wires(&self, network: &mut Network) {
        let crossings = self.map.crossings();
        let lanes = lanes(self.map);
        let has_cars = |at: Point| lanes.iter().any(|it| it.locate(at).1 < LINE + 1.0);
        let mut middles: Vec<Point> = Vec::new();
        for (from, pole) in network.poles.iter().enumerate() {
            let Some((street, _)) = self.street_of(pole) else { continue };
            let middle = street.nearest(pole.at.0, pole.at.1);
            let is_free = PULL_THEIR_OWN.contains(&street.life)
                && !street.main
                && crossings.iter().all(|it| between(*it, middle) >= LOW_FREE.0)
                && middles.iter().all(|it| between(*it, middle) >= LOW_FREE.1)
                && !has_cars(middle);
            if !is_free {
                continue;
            }
            let low = self.buildings.iter().find_map(|building| {
                let end = service(building)?;
                let End::House { at, height } = end else { return None };
                let far = between(at, pole.at);
                let over =
                    (at.0 - pole.at.0) * pole.towards.0 + (at.1 - pole.at.1) * pole.towards.1;
                let is_opposite = far <= LONGEST_SERVICE
                    && over >= STRAIGHT_OVER * far
                    && street.locate(at.0, at.1).across < -HALF_WIDTH;
                let ends = [up(pole.at, LOW_UP), up(at, height)];
                let length = is_opposite.then(|| down_to(LOWEST, ends))?;
                let points = hang(ends[0], ends[1], length);
                let is_clear =
                    closes_one_side(street, &points) && self.is_clear(&points, Some(building));
                let no_goods =
                    (self.goods.iter()).all(|it| it.distance(middle.0, middle.1) >= LOW_FROM_GOODS);
                let kind = CableKind::Low;
                let low = Cable { kind, from, height: LOW_UP, to: end, length };
                (is_clear && no_goods).then_some(low)
            });
            if let Some(low) = low {
                middles.push(middle);
                network.cables.push(low);
            }
        }
    }

    fn is_over_the_roads(&self, points: &[[f32; 3]; POINTS]) -> bool {
        points.iter().filter(|it| it[1] < OVER_A_ROAD).all(|&[x, _, z]| {
            self.map.streets.iter().all(|street| {
                let place = street.locate(x, z);
                place.across.abs().max(place.beyond) > HALF_WIDTH
            })
        })
    }

    /// Whether a cable touches nothing but the building where it ends.
    fn is_clear(&self, points: &[[f32; 3]; POINTS], end: Option<&Building>) -> bool {
        let (first, last) = (points[0], points[POINTS - 1]);
        let middle = (f32::midpoint(first[0], last[0]), f32::midpoint(first[2], last[2]));
        let (x, z) = (last[0] - first[0], last[2] - first[2]);
        let span = x.hypot(z);
        let under = Lot::around(middle, (span / 2.0, AIR), (x / span, z / span));
        // How high the lowest part of the cable over a piece of ground is.
        let lowest = |lot: &Lot| {
            let near = lot.grown(AIR + span / POINTS as f32 / 2.0);
            let over = points.iter().filter(|it| near.contains(it[0], it[2])).map(|it| it[1]);
            over.fold(f32::MAX, f32::min)
        };
        let is_free = |lot: &Lot, height: f32| !lot.overlaps(under) || lowest(lot) >= height + AIR;
        let post = |at: Point, half: f32| Lot::around(at, (half, half), (1.0, 0.0));
        let buildings = self.buildings.iter().filter(|it| Some(*it) != end);
        buildings.into_iter().all(|it| is_free(&it.area, it.height))
            && self.vehicles.iter().all(|it| is_free(&it.area, it.kind.size().2))
            && self.lamps.iter().all(|it| is_free(&post(it.at, 0.3), 5.5))
            && self.objects.iter().filter(|it| it.kind != ObjectKind::PowerPole).all(|it| {
                let (half, height) = takes(it.kind);
                is_free(&post(it.at, half), height)
            })
    }
}

/// How long a cable between these ends must be to come down to this height.
fn down_to(lowest: f32, ends: [[f32; 3]; 2]) -> f32 {
    let span = apart(ends[0], ends[1]);
    let longer = (0..80u8).map(|step| length(span, 0.1 * f32::from(step)));
    let hangs_low = |length: &f32| hang(ends[0], ends[1], *length).iter().any(|it| it[1] <= lowest);
    longer.into_iter().find(hangs_low).unwrap_or(span)
}

/// Half the width and the height of the air that something takes, with its leaves.
fn takes(kind: ObjectKind) -> (f32, f32) {
    match kind {
        ObjectKind::Crop(crop) => takes(crop.plain()),
        ObjectKind::LargeTree => (2.6, 9.0),
        ObjectKind::Palm => (2.0, 9.0),
        ObjectKind::SmallTree => (1.3, 4.5),
        ObjectKind::BananaPlant => (1.5, 3.5),
        kind => kind.trunk().map_or((0.0, 0.0), |(half, deep, height)| (half.max(deep), height)),
    }
}

/// Where the wire of a building ends: at the edge of its roof, or on its front wall. `None` for one
/// without light, or with its cable under the ground.
fn service(building: &Building) -> Option<End> {
    let (width, depth, _) = building.kind.size();
    // The models of one kind follow each other in the order of `variant`, as in `town_look.rs`.
    let (height, behind) = match (building.kind, building.variant) {
        (BuildingKind::House, it) => {
            [(2.8, 0.3), (2.8, 0.7), (2.8, 0.7), (2.4, 1.2), (2.6, 0.9)][usize::from(it % 5)]
        }
        (BuildingKind::Villa, it) => {
            [(5.6, 3.8), (3.2, 3.0), (3.2, 3.0), (5.6, 3.8)][usize::from(it % 4)]
        }
        (BuildingKind::Shop, it) => {
            [(3.0, 1.3), (3.0, 0.3), (3.0, 1.0), (3.0, 1.1)][usize::from(it % 4)]
        }
        (BuildingKind::TwoStorey, it) => [(5.8, 1.1), (5.8, 0.3), (5.8, 0.1)][usize::from(it % 3)],
        (BuildingKind::Unfinished, it) => match it % 3 {
            // Nobody lives there.
            0 => return None,
            1 => (3.6, 1.2),
            _ => (3.6, 1.3),
        },
        (BuildingKind::Rooms, it) => [(2.8, 1.3), (2.8, 1.2)][usize::from(it % 2)],
        (BuildingKind::TradingHouse, it) => [(6.0, 1.0), (4.8, 1.1)][usize::from(it % 2)],
        (BuildingKind::StiltHouse, _) => (3.6, 0.9),
        // Under the edge of the roof, above the base of stones.
        (BuildingKind::HillHouse, it) => [(3.4, 0.9), (2.5, 0.7), (3.1, 1.2)][usize::from(it % 3)],
        // Under the front edge of the roof.
        (BuildingKind::BoardHouse | BuildingKind::BlockHouse, _) => (2.2, 1.0),
        (BuildingKind::Bar, _) => (2.6, 0.6),
        (BuildingKind::Bank, _) => (5.0, 1.8),
        (BuildingKind::TallBuilding, _) => (6.0, 1.1),
        (BuildingKind::Kitchen, _) => (2.4, 0.2),
        (BuildingKind::Callbox, _) => (2.4, 0.7),
        (BuildingKind::Warehouse, _) => (6.0, 2.4),
        (BuildingKind::Depot, _) => (5.7, 1.1),
        (BuildingKind::Factory, _) => (5.2, 1.3),
        (BuildingKind::SoyaGrill, _) => (2.8, 0.1),
        (BuildingKind::Butcher, _) => (3.0, 0.3),
        (BuildingKind::Tailor, _) => (2.9, 0.1),
        (BuildingKind::Embroiderer, _) => (2.6, 0.1),
        (BuildingKind::LaneHouse, _) => (2.4, 0.8),
        (BuildingKind::PassageHouse, _) => (2.7, 0.6),
        (BuildingKind::BalconyHouse, _) => (5.3, 1.3),
        (BuildingKind::CopyShop, _) => (3.2, 0.6),
        (BuildingKind::StudentRooms, _) => (5.6, 2.4),
        (BuildingKind::Pharmacy, _) => (3.6, 1.6),
        (BuildingKind::PartsShop, _) => (2.4, 0.1),
        (BuildingKind::MechanicShed, _) => (3.2, 0.7),
        (BuildingKind::DockerBar, _) => (2.6, 0.1),
        _ => return None,
    };
    let ((x, z), (ahead_x, ahead_z)) = (building.area.middle(), building.towards);
    // On the right half of the front, as the building sees it, and clear of the door.
    let (aside, ahead) = (SERVICE_ASIDE * width, depth / 2.0 - behind);
    let at = (x + ahead * ahead_x + aside * ahead_z, z + ahead * ahead_z - aside * ahead_x);
    Some(End::House { at, height })
}

/// From the middle of the front of a building to the end of its wire, as a share of its width.
const SERVICE_ASIDE: f32 = 0.27;

fn up((x, z): Point, height: f32) -> [f32; 3] {
    [x, height, z]
}

fn between(one: Point, other: Point) -> f32 {
    (one.0 - other.0).hypot(one.1 - other.1)
}

/// Whether a wire stops a driver on the far side of the road, and nobody on the side of its pole.
/// The wire to a house far behind the road hangs lowest where nobody rides.
fn closes_one_side(street: &Street, points: &[[f32; 3]; POINTS]) -> bool {
    let height = |across: f32| {
        points.windows(2).find_map(|two| {
            let [one, other] = [two[0], two[1]].map(|it| street.locate(it[0], it[2]).across);
            let share = (one - across) / (one - other);
            let is_here = (0.0..=1.0).contains(&share);
            is_here.then(|| two[0][1] + (two[1][1] - two[0][1]) * share)
        })
    };
    let [closed, free] = CLOSED_AND_FREE.map(height);
    closed.is_some_and(|it| it < IN_THE_WAY) && free.is_some_and(|it| it > IN_THE_WAY + 0.2)
}
