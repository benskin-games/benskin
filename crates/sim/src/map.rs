//! The map: places, and the streets inside and between them.
//!
//! Everything that needs to know where a street goes reads this list: the ground, the houses, and
//! later the mini-map, the fares and the choice of a destination. `x` goes to the right of a rider
//! who leaves the first place, and `z` goes back. Lengths are in metres.

use fastrand::Rng;

use crate::{hazard::Source, runaway::Bounds};

/// The quality of a street that nobody looked after since long ago: patches of asphalt and ruts.
pub const WORN: f32 = 0.4;
/// Half the width of a street that cars use, without its sides.
pub const HALF_WIDTH: f32 = 4.0;
/// Over how many metres the quality goes from that of one street to that of the next.
pub const QUALITY_CHANGES_OVER: f32 = 40.0;

/// Half the width of the lots on the two sides of the main street, from its middle.
const MAIN_SETBACK: f32 = 11.5;
/// The same for the smaller streets.
const SETBACK: f32 = 8.0;
/// Length of a lot along a street. A house takes most of it.
const LOT: f32 = 14.0;
/// From the middle of a street to the middle of the goods that traders put on it.
const GOODS: f32 = 3.6;
/// Free ground between two houses.
const PASSAGE: f32 = 2.5;

/// Where a driver deposits money. It is off the road on purpose: a deposit costs a detour.
pub const KIOSK: (f32, f32) = (16.0, -137.0);
/// Where a driver repairs the bike: after the worst potholes, and off the road like the kiosk.
pub const WORKSHOP: (f32, f32) = (-16.0, -240.0);
/// Free ground around each of the two, on each side of its middle: up to the road, and so that a
/// bike can turn.
pub(crate) const AROUND_A_STOP: (f32, f32) = (8.0, 5.0);
/// A runner stays this close to the middle of the main street, in metres.
const RUNS_BESIDE: f32 = 12.0;
/// How close to the end of a street a runner goes, in metres.
const RUNS_UP_TO: f32 = 10.0;

/// A rectangle on the ground.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Area {
    /// The corner with the lowest `x` and `z`.
    pub low: (f32, f32),
    /// The corner with the highest `x` and `z`.
    pub high: (f32, f32),
}

impl Area {
    /// The area around `middle`, this far on each side.
    #[must_use]
    pub fn around(middle: (f32, f32), half: (f32, f32)) -> Self {
        Self {
            low: (middle.0 - half.0, middle.1 - half.1),
            high: (middle.0 + half.0, middle.1 + half.1),
        }
    }

    /// Its middle.
    #[must_use]
    pub fn middle(&self) -> (f32, f32) {
        ((self.low.0 + self.high.0) / 2.0, (self.low.1 + self.high.1) / 2.0)
    }

    /// Its size along `x` and `z`.
    #[must_use]
    pub fn size(&self) -> (f32, f32) {
        (self.high.0 - self.low.0, self.high.1 - self.low.1)
    }

    /// Whether `x`, `z` is inside.
    #[must_use]
    pub fn contains(&self, x: f32, z: f32) -> bool {
        self.distance(x, z) == 0.0
    }

    /// Whether the two areas share more than an edge.
    #[must_use]
    pub fn overlaps(&self, other: &Self) -> bool {
        self.low.0 < other.high.0
            && other.low.0 < self.high.0
            && self.low.1 < other.high.1
            && other.low.1 < self.high.1
    }

    /// Distance from `x`, `z` to the area: 0 inside.
    #[must_use]
    pub fn distance(&self, x: f32, z: f32) -> f32 {
        let across = (self.low.0 - x).max(x - self.high.0).max(0.0);
        let along = (self.low.1 - z).max(z - self.high.1).max(0.0);
        (across * across + along * along).sqrt()
    }

    /// The same area with this much more on each side.
    #[must_use]
    pub fn grown(&self, by: f32) -> Self {
        Self { low: (self.low.0 - by, self.low.1 - by), high: (self.high.0 + by, self.high.1 + by) }
    }
}

/// What kind of place it is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum PlaceKind {
    /// The middle of the map: the repair shop and the counter.
    Crossroads,
    /// Where uniformed men may stop riders, on a road between two neighbourhoods.
    PoliceCheck,
    /// Where the next neighbourhood will start.
    NextNeighbourhood,
}

/// A place that has a name on the map.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Place {
    /// What it is.
    pub kind: PlaceKind,
    /// Its middle.
    pub at: (f32, f32),
}

/// Who lives and works along a street. Packed streets are next to almost empty ones.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Life {
    /// A heavy axis: tall buildings and banks, next to small shops.
    Axis,
    /// Houses, with a shop or a bar here and there.
    Homes,
    /// Shops and bars side by side. The goods of the traders make the road narrow.
    Trade,
    /// Almost nobody.
    Quiet,
    /// A road between two neighbourhoods.
    OpenRoad,
}

/// What stands on one lot.
struct Lot {
    kind: BuildingKind,
    front: f32,
    depth: f32,
    height: f32,
}

impl Life {
    /// Share of the lots that have a building.
    fn density(self) -> f32 {
        match self {
            Self::Axis | Self::Trade => 0.95,
            Self::Homes => 0.75,
            Self::Quiet => 0.2,
            Self::OpenRoad => 0.12,
        }
    }

    fn build(self, rng: &mut Rng) -> Lot {
        // For each kind, how many of 10 lots have it: houses, shops, bars, banks, tall buildings.
        let shares = match self {
            Self::Axis => [1, 3, 1, 2, 3],
            Self::Homes => [7, 1, 1, 0, 1],
            Self::Trade => [0, 7, 3, 0, 0],
            Self::Quiet | Self::OpenRoad => [8, 1, 1, 0, 0],
        };
        let kinds = [
            (BuildingKind::House, (7.0, 11.0), (3.0, 5.0)),
            (BuildingKind::Shop, (4.0, 7.0), (2.4, 3.0)),
            (BuildingKind::Bar, (6.0, 9.0), (2.8, 3.4)),
            (BuildingKind::Bank, (9.0, 11.0), (6.0, 8.0)),
            (BuildingKind::TallBuilding, (9.0, 11.0), (12.0, 21.0)),
        ];
        let mut roll = rng.u8(0..10);
        let mut kind = 0;
        while kind + 1 < kinds.len() && roll >= shares[kind] {
            roll -= shares[kind];
            kind += 1;
        }
        let (kind, sides, heights) = kinds[kind];
        let mut between = |(low, high): (f32, f32)| low + (high - low) * rng.f32();
        Lot {
            kind,
            front: between(sides),
            depth: between(sides).min(9.0),
            height: between(heights),
        }
    }
}

/// A straight street, along `x` or along `z`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Street {
    /// Where it starts.
    pub from: (f32, f32),
    /// Where it ends.
    pub to: (f32, f32),
    /// The state of its road: 0 is bare earth with deep ruts, 1 is smooth asphalt.
    pub quality: f32,
    /// Whether the other streets give way to it: its road goes on through each crossroads.
    pub main: bool,
    /// Who lives and works there.
    pub life: Life,
}

/// Where something is, as a rider on a street sees it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct OnStreet {
    /// Distance from the middle of the street. One side is positive.
    pub across: f32,
    /// Place along the street, on the axis of the map that the street follows.
    pub along: f32,
    /// How far before the start or after the end of the street: 0 between them.
    pub beyond: f32,
}

impl Street {
    /// Whether it goes along `x`.
    #[must_use]
    pub fn is_across(&self) -> bool {
        self.from.1 == self.to.1
    }

    /// Where `x`, `z` is on this street.
    #[must_use]
    pub fn locate(&self, x: f32, z: f32) -> OnStreet {
        let (across, along, from, to) = if self.is_across() {
            (z - self.from.1, x, self.from.0, self.to.0)
        } else {
            (x - self.from.0, z, self.from.1, self.to.1)
        };
        let beyond = (from.min(to) - along).max(along - from.max(to)).max(0.0);
        OnStreet { across, along, beyond }
    }

    /// Whether street lamps stand along it. The others are dark at night.
    #[must_use]
    pub fn has_lamps(&self) -> bool {
        self.life == Life::Axis || (self.main && self.life == Life::Homes)
    }

    /// Its length.
    #[must_use]
    pub fn length(&self) -> f32 {
        (self.to.0 - self.from.0).abs() + (self.to.1 - self.from.1).abs()
    }

    /// The ground up to `half_width` from its middle.
    #[must_use]
    pub fn area(&self, half_width: f32) -> Area {
        let (one, other) = (self.from, self.to);
        let low = (one.0.min(other.0), one.1.min(other.1));
        let high = (one.0.max(other.0), one.1.max(other.1));
        let (x, z) = if self.is_across() { (0.0, half_width) } else { (half_width, 0.0) };
        Area { low: (low.0 - x, low.1 - z), high: (high.0 + x, high.1 + z) }
    }

    /// Where it meets another street, if it does.
    #[must_use]
    pub fn crossing(&self, other: &Self) -> Option<(f32, f32)> {
        if self.is_across() == other.is_across() {
            return None;
        }
        let at = if self.is_across() {
            (other.from.0, self.from.1)
        } else {
            (self.from.0, other.from.1)
        };
        let meets = |street: &Self| street.locate(at.0, at.1).beyond == 0.0;
        (meets(self) && meets(other)).then_some(at)
    }
}

/// What a building is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum BuildingKind {
    /// Where people live.
    House,
    /// A small shop beside the road.
    Shop,
    /// A bar: quiet by day.
    Bar,
    /// A bank.
    Bank,
    /// Several floors.
    TallBuilding,
    /// What traders put on the road to sell.
    Goods,
    /// The hut of a police check.
    PoliceHut,
}

/// A building: a box, for now.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Building {
    /// What it is.
    pub kind: BuildingKind,
    /// The ground it takes.
    pub area: Area,
    /// Its height.
    pub height: f32,
}

/// A hole in a street that the map digs.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Pit {
    /// Its middle.
    pub at: (f32, f32),
    /// What fills it, if it is a wide dip and not a pothole.
    pub water: Option<Source>,
}

/// A street lamp.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct StreetLamp {
    /// Its foot.
    pub at: (f32, f32),
    /// Which way its arm points: over the road.
    pub towards: (f32, f32),
}

/// From one lamp to the next along a street that has them, in metres. They stand on each side in
/// turn.
pub const LAMP_SPACING: f32 = 45.0;
/// From the middle of a street to a lamp, in metres. Goats turn back at 5 metres.
const LAMP_ASIDE: f32 = 6.2;
/// How far a lamp stands from the middle of a crossing, along `x` and `z`, in metres.
const LAMP_CORNER: f32 = 7.0;
/// No lamp of a street stands closer than this to a crossing: it would be in the way.
const LAMP_FREE: f32 = 14.0;

/// The whole map.
#[derive(Debug, Clone, PartialEq)]
pub struct Map {
    /// The same seed always gives the same map.
    pub seed: u32,
    /// The ground that a rider can reach. Two of these areas may overlap.
    pub ground: Vec<Area>,
    /// The places with a name.
    pub places: Vec<Place>,
    /// Every street. The main ones come first.
    pub streets: Vec<Street>,
    /// The crossroads with street lamps on two corners.
    pub lit: Vec<(f32, f32)>,
}

/// Half the width of the ground on the two sides of the main street and of the road out.
pub const STRIP: f32 = 30.0;

impl Map {
    /// The crossroads neighbourhood, one road out of it, and a stub where the next one starts.
    #[must_use]
    pub fn first(seed: u32) -> Self {
        let street = |from, to, quality, main, life| Street { from, to, quality, main, life };
        Self {
            seed,
            ground: vec![
                Area { low: (-190.0, -200.0), high: (190.0, 200.0) },
                Area { low: (-STRIP, -860.0), high: (STRIP, 300.0) },
            ],
            places: vec![
                Place { kind: PlaceKind::Crossroads, at: (0.0, -150.0) },
                Place { kind: PlaceKind::PoliceCheck, at: (0.0, -470.0) },
                Place { kind: PlaceKind::NextNeighbourhood, at: (0.0, -840.0) },
            ],
            streets: vec![
                street((0.0, 300.0), (0.0, -320.0), WORN, true, Life::Homes),
                // The good road is the trap: the police wait there.
                street((0.0, -320.0), (0.0, -620.0), 0.95, true, Life::OpenRoad),
                street((0.0, -620.0), (0.0, -860.0), 0.1, true, Life::OpenRoad),
                // The heavy axis, well paved.
                street((-190.0, -150.0), (190.0, -150.0), 0.95, false, Life::Axis),
                street((-190.0, 90.0), (190.0, 90.0), 0.05, false, Life::Trade),
                street((-120.0, 90.0), (-120.0, -150.0), 0.3, false, Life::Quiet),
                street((120.0, 90.0), (120.0, -150.0), 0.85, false, Life::Homes),
                street((-120.0, -30.0), (0.0, -30.0), 0.1, false, Life::Homes),
                street((120.0, -70.0), (0.0, -70.0), 0.25, false, Life::Trade),
            ],
            lit: vec![(0.0, -150.0), (0.0, 90.0), (120.0, -150.0)],
        }
    }

    /// Every street lamp: along the streets that have them, and at the lit crossroads.
    #[must_use]
    pub fn lamps(&self) -> Vec<StreetLamp> {
        let crossings = self.crossings();
        let mut lamps = Vec::new();
        for street in self.streets.iter().filter(|street| street.has_lamps()) {
            let start = street.locate(street.from.0, street.from.1).along;
            let end = street.locate(street.to.0, street.to.1).along;
            let count = (street.length() / LAMP_SPACING) as u16;
            for number in 0..count {
                let along =
                    start + (end - start).signum() * (f32::from(number) + 0.5) * LAMP_SPACING;
                let side = if number % 2 == 0 { 1.0 } else { -1.0 };
                let (at, towards) = if street.is_across() {
                    ((along, street.from.1 + side * LAMP_ASIDE), (0.0, -side))
                } else {
                    ((street.from.0 + side * LAMP_ASIDE, along), (-side, 0.0))
                };
                let near = |other: &(f32, f32)| (other.0 - at.0).hypot(other.1 - at.1) < LAMP_FREE;
                if !crossings.iter().any(near) {
                    lamps.push(StreetLamp { at, towards });
                }
            }
        }
        for &(x, z) in &self.lit {
            lamps.extend([-1.0, 1.0].map(|side| StreetLamp {
                at: (x + side * LAMP_CORNER, z + side * LAMP_CORNER),
                towards: (
                    -side * std::f32::consts::FRAC_1_SQRT_2,
                    -side * std::f32::consts::FRAC_1_SQRT_2,
                ),
            }));
        }
        lamps
    }

    /// Whether `x`, `z` is on ground that a rider can reach.
    #[must_use]
    pub fn has_ground(&self, x: f32, z: f32) -> bool {
        self.ground.iter().any(|area| area.contains(x, z))
    }

    /// The state of the road at `x`, `z`. It changes over some metres from one street to the
    /// next, without a step. Away from every street, the ground is as worn as an old street.
    #[must_use]
    pub fn quality(&self, x: f32, z: f32) -> f32 {
        quality(&self.streets, x, z)
    }

    /// Every place where two streets meet, once.
    #[must_use]
    pub fn crossings(&self) -> Vec<(f32, f32)> {
        let mut crossings = Vec::new();
        for (at, street) in self.streets.iter().enumerate() {
            for other in &self.streets[at + 1..] {
                crossings.extend(street.crossing(other).filter(|it| !crossings.contains(it)));
            }
        }
        crossings
    }

    /// The places where a rider can choose where to go: the crossings and the ends of streets.
    #[must_use]
    pub fn stops(&self) -> Vec<(f32, f32)> {
        let mut stops = self.crossings();
        for end in self.streets.iter().flat_map(|street| [street.from, street.to]) {
            if !stops.contains(&end) {
                stops.push(end);
            }
        }
        stops
    }

    /// The stops that a rider at the stop `at` can go to without passing another one.
    #[must_use]
    pub fn next_stops(&self, at: (f32, f32)) -> Vec<(f32, f32)> {
        let stops = self.stops();
        let mut next: Vec<(f32, f32)> = Vec::new();
        for street in &self.streets {
            let along = |stop: &(f32, f32)| {
                let place = street.locate(stop.0, stop.1);
                (place.across == 0.0 && place.beyond == 0.0).then_some(place.along)
            };
            let Some(here) = along(&at) else { continue };
            let others = stops.iter().filter_map(|stop| Some((*stop, along(stop)? - here)));
            let others: Vec<_> = others.collect();
            for side in [-1.0, 1.0] {
                let nearest = others
                    .iter()
                    .filter(|(_, away)| away * side > 0.0)
                    .min_by(|one, other| one.1.abs().total_cmp(&other.1.abs()));
                next.extend(nearest.map(|(stop, _)| *stop).filter(|it| !next.contains(it)));
            }
        }
        next
    }

    /// The border of the ground, as straight lines from one corner to the next.
    #[must_use]
    pub fn outline(&self) -> Vec<((f32, f32), (f32, f32))> {
        let mut lines = Vec::new();
        for area in &self.ground {
            let ((left, back), (right, front)) = (area.low, area.high);
            // Each side, with a point just outside it.
            for (x, outside) in [(left, left - 0.01), (right, right + 0.01)] {
                let hidden = self.hidden(back, front, |other| {
                    (other.low.0 < outside && outside < other.high.0)
                        .then_some((other.low.1, other.high.1))
                });
                lines.extend(hidden.into_iter().map(|(from, to)| ((x, from), (x, to))));
            }
            for (z, outside) in [(back, back - 0.01), (front, front + 0.01)] {
                let hidden = self.hidden(left, right, |other| {
                    (other.low.1 < outside && outside < other.high.1)
                        .then_some((other.low.0, other.high.0))
                });
                lines.extend(hidden.into_iter().map(|(from, to)| ((from, z), (to, z))));
            }
        }
        lines
    }

    /// The parts between `from` and `to` that no other area covers.
    fn hidden(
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

    /// The buildings: along each street with passages to the yards behind, few on the road out.
    #[must_use]
    pub fn buildings(&self) -> Vec<Building> {
        let mut rng = Rng::with_seed(u64::from(self.seed) ^ 0x56);
        let mut buildings = self.landmarks();
        let inside = self.ground.first().map_or(Area::around((0.0, 0.0), (0.0, 0.0)), |it| *it);
        for street in &self.streets {
            let setback = if street.main { MAIN_SETBACK } else { SETBACK };
            let start = street.locate(street.from.0, street.from.1).along;
            let end = street.locate(street.to.0, street.to.1).along;
            let lots = (street.length() / LOT) as u16;
            for lot in 0..lots {
                let along = start + (end - start).signum() * (f32::from(lot) + 0.5) * LOT;
                for side in [-1.0, 1.0] {
                    let chance = rng.f32();
                    let built = street.life.build(&mut rng);
                    let middle = |across: f32| {
                        if street.is_across() {
                            (along, street.from.1 + side * across)
                        } else {
                            (street.from.0 + side * across, along)
                        }
                    };
                    let half = |front: f32, depth: f32| {
                        let (front, depth) = (front / 2.0, depth / 2.0);
                        if street.is_across() { (front, depth) } else { (depth, front) }
                    };
                    let at = middle(setback + built.depth / 2.0);
                    let area = Area::around(at, half(built.front, built.depth));
                    let life =
                        if inside.contains(at.0, at.1) { street.life } else { Life::OpenRoad };
                    if chance < life.density() && self.is_free(&area, &buildings) {
                        let Lot { kind, height, .. } = built;
                        buildings.push(Building { kind, area, height });
                    }
                    let goods = Area::around(middle(GOODS), half(6.0, 1.6));
                    if street.life == Life::Trade && rng.f32() < 0.6 && self.is_open(&goods) {
                        buildings.push(Building {
                            kind: BuildingKind::Goods,
                            area: goods,
                            height: 0.9,
                        });
                    }
                }
            }
        }
        buildings
    }

    /// The buildings that are always there.
    fn landmarks(&self) -> Vec<Building> {
        let mut landmarks = Vec::new();
        for place in &self.places {
            let mut build = |kind, x: f32, z: f32, half, height| {
                let area = Area::around((place.at.0 + x, place.at.1 + z), half);
                landmarks.push(Building { kind, area, height });
            };
            match place.kind {
                PlaceKind::PoliceCheck => {
                    build(BuildingKind::PoliceHut, 9.0, 0.0, (1.5, 1.5), 2.6);
                }
                PlaceKind::Crossroads | PlaceKind::NextNeighbourhood => {}
            }
        }
        landmarks
    }

    /// Whether goods on the road leave the crossings and the main road free.
    fn is_open(&self, goods: &Area) -> bool {
        let near = goods.grown(8.0);
        self.crossings().iter().all(|at| !near.contains(at.0, at.1))
            && self
                .streets
                .iter()
                .all(|street| !street.main || !street.area(MAIN_SETBACK).overlaps(goods))
            && self.ground.iter().any(|ground| ground.contains(goods.high.0, goods.high.1))
    }

    fn is_free(&self, area: &Area, buildings: &[Building]) -> bool {
        let on_the_ground = self.ground.iter().any(|ground| {
            let inner = ground.grown(-PASSAGE);
            inner.contains(area.low.0, area.low.1) && inner.contains(area.high.0, area.high.1)
        });
        let off_the_streets = self.streets.iter().all(|street| {
            let sides = if street.main { MAIN_SETBACK } else { SETBACK };
            !street.area(sides - 0.1).overlaps(area)
        });
        let passage = area.grown(PASSAGE);
        let leaves_the_stops =
            [KIOSK, WORKSHOP].iter().all(|stop| !Area::around(*stop, AROUND_A_STOP).overlaps(area));
        on_the_ground
            && off_the_streets
            && leaves_the_stops
            && buildings.iter().all(|it| !it.area.overlaps(&passage))
    }

    /// Where someone who runs away at `x`, `z` can go: along the nearest street, between the
    /// houses.
    #[must_use]
    pub fn open_street(&self, x: f32, z: f32) -> Bounds {
        let far = |street: &Street| {
            let place = street.locate(x, z);
            place.across.abs().max(place.beyond)
        };
        let nearest = self.streets.iter().min_by(|one, other| far(one).total_cmp(&far(other)));
        let Some(nearest) = nearest else {
            return Bounds { middle: (x, z), half: (f32::MAX, f32::MAX) };
        };
        // The main streets follow each other.
        let same = self
            .streets
            .iter()
            .filter(|street| if nearest.main { street.main } else { *street == nearest });
        let half_width = if nearest.main { RUNS_BESIDE } else { SETBACK };
        let (low, high) = same.map(|street| street.area(half_width)).fold(
            ((f32::MAX, f32::MAX), (f32::MIN, f32::MIN)),
            |(low, high), area| {
                (
                    (area.low.0.min(low.0), area.low.1.min(low.1)),
                    (area.high.0.max(high.0), area.high.1.max(high.1)),
                )
            },
        );
        let (width, length) = ((high.0 - low.0) / 2.0, (high.1 - low.1) / 2.0);
        let half = if nearest.is_across() {
            (width - RUNS_UP_TO, length)
        } else {
            (width, length - RUNS_UP_TO)
        };
        Bounds { middle: ((low.0 + high.0) / 2.0, (low.1 + high.1) / 2.0), half }
    }

    /// The holes of every street but those of `skipped` areas: more of them on a worse road.
    #[must_use]
    pub fn pits(&self, skipped: &[Area]) -> Vec<Pit> {
        let mut rng = Rng::with_seed(u64::from(self.seed) ^ 0x9175);
        let crossings = self.crossings();
        let mut pits = Vec::new();
        for street in &self.streets {
            let start = street.locate(street.from.0, street.from.1).along;
            let end = street.locate(street.to.0, street.to.1).along;
            let steps = (street.length() / 12.0) as u16;
            // A rare hole even on the best road.
            let chance = 0.03 + 0.5 * (1.0 - street.quality).powi(2);
            for step in 1..steps {
                let along = start + (end - start) * f32::from(step) / f32::from(steps);
                let dug = rng.f32() < chance;
                // Rain fills many holes that are dry on other days.
                let water = match rng.f32() / (1.0 - street.quality) {
                    ..0.15 => Some(Source::Lasting),
                    0.15..0.75 => Some(Source::Rain),
                    _ => None,
                };
                let across = 1.8 * (2.0 * rng.f32() - 1.0);
                let at = if street.is_across() {
                    (along, street.from.1 + across)
                } else {
                    (street.from.0 + across, along)
                };
                let near = |other: &(f32, f32)| (other.0 - at.0).hypot(other.1 - at.1) < 12.0;
                let free = !crossings.iter().any(near)
                    && skipped.iter().all(|area| !area.contains(at.0, at.1));
                if dug && free {
                    pits.push(Pit { at, water });
                }
            }
        }
        pits
    }
}

/// The quality of the road at `x`, `z` with these streets, the main ones first.
pub(crate) fn quality(streets: &[Street], x: f32, z: f32) -> f32 {
    let mut quality = WORN;
    let mut main_road: f32 = 0.0;
    for street in streets.iter().filter(|street| street.main) {
        let place = street.locate(x, z);
        let near = 1.0 - smooth(HALF_WIDTH + 1.0, HALF_WIDTH + 8.0, place.across.abs());
        // Two main streets that follow each other share the metres where one becomes the other.
        let half = QUALITY_CHANGES_OVER / 2.0;
        let inside = distance_inside(street, place.along);
        let here = smooth(-half, half, inside - place.beyond);
        quality += (street.quality - WORN) * near * here;
        main_road = main_road.max(if place.beyond == 0.0 { near } else { 0.0 });
    }
    for street in streets.iter().filter(|street| !street.main) {
        let place = street.locate(x, z);
        let near = 1.0 - smooth(HALF_WIDTH, HALF_WIDTH + 4.0, place.across.abs().max(place.beyond));
        quality += (street.quality - quality) * near * (1.0 - main_road);
    }
    quality
}

/// How far a place between the two ends of a street is from the nearest one.
fn distance_inside(street: &Street, along: f32) -> f32 {
    let (from, to) = (
        street.locate(street.from.0, street.from.1).along,
        street.locate(street.to.0, street.to.1).along,
    );
    (along - from.min(to)).min(from.max(to) - along).max(0.0)
}

/// 0 up to `from`, 1 after `to`, and a smooth slope in between.
pub(crate) fn smooth(from: f32, to: f32, value: f32) -> f32 {
    let share = ((value - from) / (to - from)).clamp(0.0, 1.0);
    share * share * share * (share * (share * 6.0 - 15.0) + 10.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn map() -> Map {
        Map::first(21)
    }

    #[test]
    fn the_same_seed_gives_the_same_map_and_another_seed_another_one() {
        assert_eq!(map().buildings(), map().buildings());
        assert_eq!(map().pits(&[]), map().pits(&[]));
        assert_ne!(Map::first(22).buildings(), map().buildings());
        assert_ne!(Map::first(22).pits(&[]), map().pits(&[]));
    }

    #[test]
    fn the_neighbourhood_is_about_400_m_wide_and_the_road_out_500_m_or_longer() {
        let map = map();
        let (width, depth) = map.ground[0].size();
        assert!((350.0..=450.0).contains(&width) && (350.0..=450.0).contains(&depth));
        let next = map.places.iter().find(|it| it.kind == PlaceKind::NextNeighbourhood).unwrap();
        assert!(map.ground[0].distance(next.at.0, next.at.1) >= 500.0);
    }

    #[test]
    fn the_police_check_is_on_the_good_road_out_of_the_neighbourhood() {
        let map = map();
        let police = map.places.iter().find(|it| it.kind == PlaceKind::PoliceCheck).unwrap();
        assert!(!map.ground[0].contains(police.at.0, police.at.1));
        assert!(map.quality(police.at.0, police.at.1) > 0.9);
    }

    #[test]
    fn the_neighbourhood_has_a_good_street_and_a_bad_one() {
        let map = map();
        assert!(map.quality(60.0, -150.0) > 0.9);
        assert!(map.quality(60.0, 90.0) < 0.1);
        assert_eq!(map.quality(0.0, 0.0), WORN);
    }

    #[test]
    fn the_quality_never_changes_with_a_step() {
        let map = map();
        for street in &map.streets {
            let steps = (street.length() / 0.1) as u16;
            for across in [-6.0, -2.0, 0.0, 3.0, 5.5] {
                let mut last = None;
                for step in 0..=steps {
                    let share = f32::from(step) / f32::from(steps);
                    let along = |from: f32, to: f32| from + (to - from) * share;
                    let (x, z) =
                        (along(street.from.0, street.to.0), along(street.from.1, street.to.1));
                    let (x, z) = if street.is_across() { (x, z + across) } else { (x + across, z) };
                    let quality = map.quality(x, z);
                    assert!((0.0..=1.0).contains(&quality), "{quality} at {x}, {z}");
                    let change = (quality - last.unwrap_or(quality)).abs();
                    assert!(change < 0.06, "{change} over 10 cm at {x}, {z}");
                    last = Some(quality);
                }
            }
        }
    }

    #[test]
    fn every_stop_is_reached_from_every_other_and_two_ways_lead_to_the_crossroads() {
        let map = map();
        let reached = |closed: Option<((f32, f32), (f32, f32))>| {
            let mut seen = vec![(0.0, 90.0)];
            let mut at = 0;
            while let Some(&stop) = seen.get(at) {
                for next in map.next_stops(stop) {
                    let blocked = closed == Some((stop, next)) || closed == Some((next, stop));
                    if !blocked && !seen.contains(&next) {
                        seen.push(next);
                    }
                }
                at += 1;
            }
            seen
        };
        assert_eq!(reached(None).len(), map.stops().len());
        // Without any one part of the main street, the crossroads are still in reach.
        for (from, to) in [(90.0, -30.0), (-30.0, -70.0), (-70.0, -150.0)] {
            let closed = ((0.0, from), (0.0, to));
            assert!(map.next_stops(closed.0).contains(&closed.1), "{closed:?} is not a street");
            assert!(reached(Some(closed)).contains(&(0.0, -150.0)), "without {closed:?}");
        }
    }

    #[test]
    fn the_outline_goes_all_around_the_ground() {
        let map = map();
        let outline = map.outline();
        for &((x0, z0), (x1, z1)) in &outline {
            let (x, z) = ((x0 + x1) / 2.0, (z0 + z1) / 2.0);
            let around = [(0.5, 0.0), (-0.5, 0.0), (0.0, 0.5), (0.0, -0.5)];
            let ground = around.iter().filter(|(dx, dz)| map.has_ground(x + dx, z + dz)).count();
            assert_eq!(ground, 3, "{x}, {z} is not on the border");
        }
        let length: f32 =
            outline.iter().map(|(from, to)| (to.0 - from.0).abs() + (to.1 - from.1).abs()).sum();
        // The two rectangles, without what one hides of the other.
        assert_eq!(length, 2.0 * (380.0 + 400.0) + 2.0 * (100.0 + 660.0));
    }

    #[test]
    fn buildings_leave_the_streets_and_each_other_free() {
        let map = map();
        let buildings = map.buildings();
        for (at, building) in buildings.iter().enumerate() {
            // Goods stand on the road, and a bike still passes between them.
            let goods = building.kind == BuildingKind::Goods;
            for street in map.streets.iter() {
                let free = if goods { 2.5 } else { HALF_WIDTH + 3.0 };
                assert!(!street.area(free).overlaps(&building.area), "{building:?}");
            }
            for other in &buildings[at + 1..] {
                assert!(!building.area.overlaps(&other.area), "{building:?} in {other:?}");
            }
        }
        let landmarks = |kind| buildings.iter().filter(|it| it.kind == kind).count();
        assert_eq!(landmarks(BuildingKind::PoliceHut), 1);
    }

    #[test]
    fn a_bike_reaches_the_kiosk_and_the_workshop_from_the_main_street() {
        let map = map();
        for (x, z) in [KIOSK, WORKSHOP] {
            assert!(map.has_ground(x, z));
            for street in &map.streets {
                assert!(!street.area(HALF_WIDTH + 3.0).contains(x, z), "on the road at {x}, {z}");
            }
            let way = Area::around((x / 2.0, z), (x.abs() / 2.0, 3.0));
            let in_the_way = map.buildings().into_iter().find(|it| it.area.overlaps(&way));
            assert_eq!(in_the_way, None);
        }
    }

    #[test]
    fn a_runner_stays_in_the_street_where_they_jumped_off() {
        let map = map();
        let main = Bounds { middle: (0.0, -280.0), half: (12.0, 570.0) };
        assert_eq!(map.open_street(3.0, 20.0), main);
        assert_eq!(map.open_street(-3.0, -700.0), main);
        let trade = Bounds { middle: (0.0, 90.0), half: (180.0, SETBACK) };
        assert_eq!(map.open_street(60.0, 93.0), trade);
        let quiet = Bounds { middle: (-120.0, -30.0), half: (SETBACK, 110.0) };
        assert_eq!(map.open_street(-118.0, 20.0), quiet);
    }

    #[test]
    fn houses_stand_close_in_the_neighbourhood_and_are_rare_on_the_road_out() {
        let map = map();
        let (inside, outside): (Vec<_>, Vec<_>) = map
            .buildings()
            .into_iter()
            .partition(|it| map.ground[0].contains(it.area.middle().0, it.area.middle().1));
        assert!(inside.len() > 80, "{} houses", inside.len());
        assert!((3..=20).contains(&outside.len()), "{} houses outside", outside.len());
    }

    #[test]
    fn a_bad_street_has_many_more_holes_than_a_good_one() {
        let map = map();
        let pits = map.pits(&[]);
        let on = |z: f32| pits.iter().filter(|pit| (pit.at.1 - z).abs() < 3.0).count();
        assert!(on(90.0) >= 4 * on(-150.0).max(1), "{} and {}", on(90.0), on(-150.0));
    }

    #[test]
    fn lamps_stand_beside_the_roads_and_leave_dark_streets() {
        let map = map();
        let lamps = map.lamps();
        for lamp in &lamps {
            let (x, z) = lamp.at;
            for street in &map.streets {
                let place = street.locate(x, z);
                let on_the_road = place.beyond == 0.0 && place.across.abs() < HALF_WIDTH + 1.0;
                assert!(!on_the_road, "a lamp stands on the road at {x}, {z}");
            }
            let inside = |it: &Building| it.area.contains(x, z);
            assert!(!map.buildings().iter().any(inside), "a lamp stands in a house at {x}, {z}");
        }
        let near = |x: f32, z: f32, reach: f32| {
            lamps.iter().filter(|it| (it.at.0 - x).hypot(it.at.1 - z) < reach).count()
        };
        assert!(near(0.0, -150.0, 15.0) >= 2 && near(60.0, -150.0, 40.0) >= 1);
        assert_eq!((near(-120.0, -30.0, 60.0), near(60.0, 90.0, 40.0)), (0, 0));
    }

    #[test]
    fn rain_fills_more_holes_than_never_dry_out() {
        let pits = map().pits(&[]);
        let with = |water| pits.iter().filter(|pit| pit.water == water).count();
        let (lasting, rain) = (with(Some(Source::Lasting)), with(Some(Source::Rain)));
        assert!(lasting > 0 && rain >= 2 * lasting, "{lasting} never dry out, rain fills {rain}");
        assert!(with(None) > 0, "no pothole");
    }

    #[test]
    fn packed_streets_are_next_to_almost_empty_ones() {
        let map = map();
        let buildings = map.buildings();
        let along = |x: f32, from: f32, to: f32| {
            let area = Area { low: (x - 20.0, from), high: (x + 20.0, to) };
            let near = buildings.iter().filter(|it| it.area.overlaps(&area));
            near.filter(|it| it.kind != BuildingKind::Goods).count()
        };
        let (quiet, homes) = (along(-120.0, -130.0, 70.0), along(120.0, -130.0, 70.0));
        assert!(homes >= 2 * quiet, "{homes} and {quiet} buildings");
        let kinds = |kind| buildings.iter().filter(|it| it.kind == kind).count();
        assert!(kinds(BuildingKind::TallBuilding) >= 3 && kinds(BuildingKind::Bank) >= 3);
        assert!(kinds(BuildingKind::Shop) >= 10 && kinds(BuildingKind::Bar) >= 5);
    }

    #[test]
    fn traders_make_only_their_own_streets_narrow() {
        let map = map();
        let goods: Vec<_> = map.buildings();
        let goods: Vec<_> = goods.iter().filter(|it| it.kind == BuildingKind::Goods).collect();
        assert!(goods.len() > 10, "{}", goods.len());
        for street in &map.streets {
            let narrow = goods.iter().any(|it| street.area(HALF_WIDTH).overlaps(&it.area));
            assert_eq!(narrow, street.life == Life::Trade, "{street:?}");
        }
    }
}
