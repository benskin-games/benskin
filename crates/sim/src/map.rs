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
/// Where nothing fits, the next lot along a street is tried this much further.
const NEXT_TRY: f32 = 2.0;
/// Free ground between a bar and the road, for its tables. The goods of a shop take less.
const TERRACE: f32 = 2.2;
/// From the middle of a street to the middle of the goods that traders put on it.
const GOODS: f32 = 3.6;
/// Size along the street and across it of what traders put on the road.
const GOODS_SIZE: (f32, f32) = (6.0, 1.6);
/// Free ground between two houses.
const PASSAGE: f32 = 2.5;

/// From the middle of a street to a power pole.
const POLE_ASIDE: f32 = 6.6;
/// From one power pole to the next.
const POLE_SPACING: f32 = 38.0;
/// Where else along the street a pole may stand when its own place is taken, in metres.
const POLE_TRIES: [f32; 5] = [0.0, 5.0, -5.0, 10.0, -10.0];
/// The way that stays free between the goods of a trader and a pole or a tree, in metres. A bike
/// that slips behind the goods must be able to come out again.
const BEHIND_GOODS: f32 = 3.0;
/// From the middle of the crossroads to the monument: on the corner across from the kiosk.
const MONUMENT: (f32, f32) = (-16.5, 15.0);
/// One house in so many has washing on a line, this far from its side wall, in metres.
const WASHING: (usize, f32) = (3, 0.7);
/// One kitchen in so many cooks outside, this far in front of it, in metres.
const POTS: (usize, f32) = (2, 0.75);
/// No pole of a street stands closer than this to a crossing.
const POLE_FREE: f32 = 14.0;
/// From the middle of the main street, and of the smaller ones, to a vehicle that stands beside it.
/// Lamps, poles and houses keep their place, and the asphalt stays free.
const PARKED: (f32, f32) = (9.0, 5.25);
/// The way that stays free between a vehicle and a house, and between it and a pole, in metres.
const BESIDE_A_VEHICLE: (f32, f32) = (1.2, 0.3);
/// Free ground between two vehicles, at least and at most, in metres.
const VEHICLES_APART: (f32, f32) = (25.0, 60.0);
/// The share of the drivers who park against the traffic.
const WRONG_WAY: f32 = 0.2;
/// From the start of the good road out to the middle of the bus that broke down there, in metres.
const BROKEN_BUS: f32 = 75.0;
/// From the middle of that bus to the branch that warns of it, in metres.
const WARNS_BEFORE: f32 = 13.0;
/// How far the sign of the road works is from the end of the street, in metres.
const SIGN_BEFORE_WORKS: f32 = 48.0;
/// The road works beside the heavy axis: how far each thing is from the end of the street and from
/// the middle of the road, in metres.
const WORKS: [(ObjectKind, f32, f32); 4] = [
    (ObjectKind::TrafficCone, 40.0, 6.2),
    (ObjectKind::RoadDivider, 37.0, 6.4),
    (ObjectKind::RoadDivider, 34.0, 6.4),
    (ObjectKind::TrafficCone, 31.0, 6.2),
];
/// How far from a street plants grow.
const PLANTS_UP_TO: f32 = 26.0;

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

impl Life {
    /// Share of the lots that have a building.
    fn density(self) -> f32 {
        match self {
            Self::Axis | Self::Trade => 0.95,
            Self::Homes => 0.8,
            Self::Quiet => 0.2,
            Self::OpenRoad => 0.12,
        }
    }

    /// Free ground between two lots, at least and at most.
    fn gap(self) -> (f32, f32) {
        match self {
            Self::Axis | Self::Trade => (PASSAGE, 4.5),
            Self::Homes => (3.0, 8.0),
            Self::Quiet | Self::OpenRoad => (4.0, 10.0),
        }
    }

    /// Share of the tries that plant something.
    fn greenery(self) -> f32 {
        match self {
            Self::Axis | Self::Trade => 0.25,
            Self::Homes | Self::OpenRoad => 0.55,
            Self::Quiet => 0.9,
        }
    }

    fn build(self, rng: &mut Rng) -> BuildingKind {
        use BuildingKind::{
            Bank, Bar, House, Kitchen, Shop, TallBuilding, TwoStorey, Unfinished, Villa,
        };
        // Out of 20 lots, how many have each kind.
        let shares: &[(BuildingKind, u8)] = match self {
            Self::Axis => &[
                (Shop, 6),
                (Bar, 2),
                (Bank, 4),
                (TallBuilding, 4),
                (TwoStorey, 2),
                (Unfinished, 1),
                (House, 1),
            ],
            Self::Homes => &[
                (House, 9),
                (TwoStorey, 3),
                (Villa, 2),
                (Kitchen, 1),
                (Shop, 2),
                (Bar, 2),
                (Unfinished, 1),
            ],
            Self::Trade => &[(Shop, 12), (Bar, 6), (Kitchen, 1), (TwoStorey, 1)],
            Self::Quiet | Self::OpenRoad => {
                &[(House, 11), (Kitchen, 3), (Shop, 2), (Bar, 1), (Unfinished, 1), (Villa, 2)]
            }
        };
        let mut roll = rng.u8(0..shares.iter().map(|it| it.1).sum());
        for &(kind, share) in shares {
            if roll < share {
                return kind;
            }
            roll -= share;
        }
        House
    }

    /// What stands beside the road, if anything.
    fn parked(self, rng: &mut Rng) -> Option<VehicleKind> {
        use VehicleKind::{
            Car, DumpTruck, Hatchback, Minibus, Pickup, StationWagon, Suv, Tanker, Taxi, Tricycle,
            Truck,
        };
        let (share, kinds): (f32, &[VehicleKind]) = match self {
            Self::Axis => (0.85, &[Taxi, Hatchback, Taxi, StationWagon, Car, Taxi, Suv, Minibus]),
            Self::Homes => (0.55, &[Taxi, Car, Hatchback, Suv, Pickup, Tricycle, Minibus]),
            Self::Trade => (0.8, &[Minibus, Tricycle, Truck, Taxi, Pickup]),
            Self::Quiet => (0.3, &[Car, Truck, Pickup, DumpTruck]),
            Self::OpenRoad => (0.3, &[StationWagon, Truck, Minibus, Tanker, Taxi, DumpTruck]),
        };
        let kind = rng.choice(kinds).copied();
        kind.filter(|_| rng.f32() < share)
    }

    fn plant(self, rng: &mut Rng) -> ObjectKind {
        use ObjectKind::{BananaPlant, Bush, LargeTree, Palm, SmallTree};
        let kinds: &[ObjectKind] = match self {
            Self::Axis | Self::Trade => &[SmallTree, Bush, Palm],
            Self::Homes => &[BananaPlant, SmallTree, LargeTree, Bush, Palm],
            Self::Quiet | Self::OpenRoad => {
                &[LargeTree, Bush, Palm, BananaPlant, SmallTree, Bush, LargeTree]
            }
        };
        rng.choice(kinds).copied().unwrap_or(Bush)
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

    /// From its middle to the lots beside it.
    fn setback(&self) -> f32 {
        if self.main { MAIN_SETBACK } else { SETBACK }
    }

    /// The point `along` metres from its start and `across` metres from its middle, on this side.
    pub(crate) fn place(&self, side: f32, along: f32, across: f32) -> (f32, f32) {
        let share = along / self.length();
        let at = |from: f32, to: f32| from + (to - from) * share;
        let (x, z) = (at(self.from.0, self.to.0), at(self.from.1, self.to.1));
        if self.is_across() { (x, z + side * across) } else { (x + side * across, z) }
    }

    /// The same object, this far along the street.
    fn moved(&self, object: &Object, along: f32) -> Object {
        let (x, z) = object.at;
        let at = if self.is_across() { (x + along, z) } else { (x, z + along) };
        Object { at, ..*object }
    }

    /// From this side towards its middle.
    pub(crate) fn towards(&self, side: f32) -> (f32, f32) {
        if self.is_across() { (0.0, -side) } else { (-side, 0.0) }
    }

    /// The ground of this width and depth that starts `from` metres from its middle.
    fn lot(&self, side: f32, along: f32, from: f32, (width, depth): (f32, f32)) -> Area {
        let (width, half) = (width / 2.0, depth / 2.0);
        let half_size = if self.is_across() { (width, half) } else { (half, width) };
        Area::around(self.place(side, along, from + half), half_size)
    }

    fn building(
        &self,
        kind: BuildingKind,
        side: f32,
        along: f32,
        from: f32,
        variant: u8,
    ) -> Building {
        let (width, depth, height) = kind.size();
        let area = self.lot(side, along, from, (width, depth));
        Building { kind, area, height, towards: self.towards(side), variant }
    }

    /// A vehicle beside the road. The traffic keeps to the right.
    fn vehicle(&self, kind: VehicleKind, side: f32, along: f32, keeps_right: bool) -> Vehicle {
        let (length, width, _) = kind.size();
        let middle = if self.main { PARKED.0 } else { PARKED.1 };
        let area = self.lot(side, along, middle - width / 2.0, (length, width));
        let (x, z) = self.towards(side);
        let towards = if keeps_right { (-z, x) } else { (z, -x) };
        Vehicle { kind, area, towards, variant: 0 }
    }

    /// Power poles on one side of a street without lamps. In a street of traders, some lamps are
    /// left on the other side, broken. A large sign stands where a good road begins. A heavy axis has
    /// road works, and a bus broke down on the good road out.
    fn poles_and_signs(&self) -> Vec<Object> {
        let (mut objects, mut signs) = (Vec::new(), Vec::new());
        let mut add = |kind, side: f32, along: f32, across: f32| {
            let at = self.place(side, along, across);
            objects.push(Object { kind, at, towards: self.towards(side) });
        };
        if !self.has_lamps() {
            let count = (self.length() / POLE_SPACING) as u16;
            for number in 0..count {
                let along = (f32::from(number) + 0.5) * POLE_SPACING;
                add(ObjectKind::PowerPole, 1.0, along, POLE_ASIDE);
                if self.life == Life::Trade && number % 2 == 1 {
                    add(ObjectKind::BrokenLamp, -1.0, along, POLE_ASIDE);
                }
            }
        }
        if self.life == Life::Axis {
            for (kind, before, across) in WORKS {
                add(kind, 1.0, self.length() - before, across);
            }
            signs.push((ObjectKind::RoadSign, self.length() - SIGN_BEFORE_WORKS, 6.6));
        }
        if self.has_a_broken_bus() {
            add(ObjectKind::Branch, 1.0, BROKEN_BUS - WARNS_BEFORE, PARKED.0);
        }
        if self.main && self.life == Life::OpenRoad {
            signs.push((ObjectKind::Billboard, 30.0, 14.0));
            if self.quality < 0.5 {
                signs.push((ObjectKind::RoadSign, 4.0, 6.6));
            }
        }
        // They look at those who come from the start.
        let (x, z) = (self.from.0 - self.to.0, self.from.1 - self.to.1);
        let towards = (x / self.length(), z / self.length());
        objects.extend(signs.into_iter().map(|(kind, along, across)| Object {
            kind,
            at: self.place(1.0, along, across),
            towards,
        }));
        objects
    }

    /// Whether a bus stands beside it with a broken engine.
    fn has_a_broken_bus(&self) -> bool {
        self.main && self.life == Life::OpenRoad && self.quality > 0.5
    }

    /// What grows on both sides of it. Some of it has no room and never gets there.
    fn plants(&self, rng: &mut Rng) -> Vec<Object> {
        let mut plants = Vec::new();
        for side in [-1.0, 1.0] {
            let mut along = 0.0;
            while along < self.length() {
                let near = self.setback() + 1.0;
                let across = near + (PLANTS_UP_TO - near) * rng.f32();
                let turn = std::f32::consts::TAU * rng.f32();
                let kind = self.life.plant(rng);
                let at = self.place(side, along, across);
                if rng.f32() < self.life.greenery() {
                    plants.push(Object { kind, at, towards: (turn.cos(), turn.sin()) });
                }
                along += 5.0 + 8.0 * rng.f32();
            }
        }
        plants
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
    /// A small house with a roof of metal sheets.
    House,
    /// A large house behind a wall with a gate.
    Villa,
    /// A small kitchen of planks.
    Kitchen,
    /// A small shop beside the road.
    Shop,
    /// A bar: quiet by day.
    Bar,
    /// A bank.
    Bank,
    /// A house with one floor above the other.
    TwoStorey,
    /// Several floors of flats.
    TallBuilding,
    /// Several floors that nobody finished.
    Unfinished,
    /// What traders put on the road to sell.
    Goods,
    /// The tables and chairs in front of a bar.
    Terrace,
    /// The goods in front of a shop.
    Display,
    /// The hut of a police check.
    PoliceHut,
    /// The monument beside the crossroads. Everybody finds their way by it.
    Monument,
}

impl BuildingKind {
    /// Every kind.
    pub const ALL: [Self; 14] = [
        Self::House,
        Self::Villa,
        Self::Kitchen,
        Self::Shop,
        Self::Bar,
        Self::Bank,
        Self::TwoStorey,
        Self::TallBuilding,
        Self::Unfinished,
        Self::Goods,
        Self::Terrace,
        Self::Display,
        Self::PoliceHut,
        Self::Monument,
    ];

    /// Its size along the street, across it, and its height, in metres: that of its model.
    #[must_use]
    pub fn size(self) -> (f32, f32, f32) {
        match self {
            Self::House => (7.8, 7.6, 4.2),
            Self::Villa => (12.7, 12.4, 8.3),
            Self::Kitchen => (4.1, 3.7, 2.8),
            Self::Shop | Self::Bar => (6.6, 6.9, 3.7),
            Self::Bank | Self::TwoStorey => (9.2, 8.7, 7.7),
            Self::TallBuilding => (12.3, 10.2, 17.7),
            Self::Unfinished => (11.0, 8.9, 12.3),
            Self::Goods => (GOODS_SIZE.0, GOODS_SIZE.1, 1.0),
            Self::Terrace => (5.6, 1.7, 0.9),
            Self::Display => (4.0, 0.9, 0.9),
            Self::PoliceHut => (2.9, 3.2, 2.5),
            Self::Monument => (9.52, 9.52, 14.6),
        }
    }

    /// What stands in front of it, on its own ground.
    fn front(self) -> Option<Self> {
        match self {
            Self::Bar => Some(Self::Terrace),
            Self::Shop => Some(Self::Display),
            _ => None,
        }
    }
}

/// A building, or goods as large as a box.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Building {
    /// What it is.
    pub kind: BuildingKind,
    /// The ground it takes.
    pub area: Area,
    /// Its height.
    pub height: f32,
    /// Which way its front looks: towards its street.
    pub towards: (f32, f32),
    /// Tells it apart from the others of its kind, so that they need not all look the same.
    pub variant: u8,
}

/// Something along the streets that is not a building.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ObjectKind {
    /// A tree that gives shade.
    LargeTree,
    /// A young tree.
    SmallTree,
    /// A palm tree.
    Palm,
    /// Banana plants.
    BananaPlant,
    /// A bush.
    Bush,
    /// A pole of the power lines.
    PowerPole,
    /// A street lamp that has not worked for long.
    BrokenLamp,
    /// A large sign on two posts.
    Billboard,
    /// Clothes that dry on a line beside a house.
    WashingLine,
    /// A pot on a wood fire in front of a kitchen.
    CookingPot,
    /// A sign that warns of the road ahead.
    RoadSign,
    /// A cone in red and white.
    TrafficCone,
    /// A low concrete wall that closes a part of a road.
    RoadDivider,
    /// A branch that a driver lays behind a broken vehicle, to warn the others.
    Branch,
}

impl ObjectKind {
    /// Every kind.
    pub const ALL: [Self; 14] = [
        Self::LargeTree,
        Self::SmallTree,
        Self::Palm,
        Self::BananaPlant,
        Self::Bush,
        Self::PowerPole,
        Self::BrokenLamp,
        Self::Billboard,
        Self::WashingLine,
        Self::CookingPot,
        Self::RoadSign,
        Self::TrafficCone,
        Self::RoadDivider,
        Self::Branch,
    ];

    /// Half the width and half the depth of what stops a bike, and its height. A bike goes through
    /// leaves and clothes. Nothing makes a cone fall yet, so a bike goes through it.
    #[must_use]
    pub fn trunk(self) -> Option<(f32, f32, f32)> {
        match self {
            Self::LargeTree => Some((0.25, 0.25, 3.4)),
            Self::SmallTree | Self::Palm => Some((0.15, 0.15, 2.0)),
            Self::BananaPlant
            | Self::Bush
            | Self::WashingLine
            | Self::TrafficCone
            | Self::Branch => None,
            Self::CookingPot => Some((0.25, 0.25, 0.5)),
            Self::PowerPole => Some((0.13, 0.13, 7.6)),
            Self::BrokenLamp => Some((0.1, 0.1, 4.8)),
            Self::Billboard => Some((1.6, 1.6, 5.1)),
            Self::RoadSign => Some((0.05, 0.05, 2.9)),
            Self::RoadDivider => Some((1.25, 0.3, 0.8)),
        }
    }

    /// Whether it stands close to the road. All others keep behind the fronts of the houses.
    fn is_close(self) -> bool {
        matches!(
            self,
            Self::PowerPole
                | Self::BrokenLamp
                | Self::RoadSign
                | Self::TrafficCone
                | Self::RoadDivider
                | Self::Branch
        )
    }

    /// How much free ground it needs around its middle.
    fn room(self) -> f32 {
        match self {
            Self::LargeTree => 2.8,
            Self::Palm | Self::Billboard => 2.3,
            Self::BananaPlant => 1.7,
            Self::WashingLine => 2.2,
            Self::CookingPot => 0.5,
            Self::SmallTree => 1.5,
            Self::Bush => 0.9,
            Self::PowerPole | Self::BrokenLamp | Self::RoadSign | Self::TrafficCone => 0.3,
            Self::RoadDivider => 1.3,
            Self::Branch => 1.4,
        }
    }
}

/// Something along the streets that is not a building.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Object {
    /// What it is.
    pub kind: ObjectKind,
    /// Its foot.
    pub at: (f32, f32),
    /// Which way it looks.
    pub towards: (f32, f32),
}

impl Object {
    /// The ground that a bike or a person cannot take, if any.
    #[must_use]
    pub fn solid(&self) -> Option<Area> {
        let (along, deep, _) = self.kind.trunk()?;
        let looks_along_x = self.towards.0.abs() > self.towards.1.abs();
        let half = if looks_along_x { (deep, along) } else { (along, deep) };
        Some(Area::around(self.at, half))
    }
}

/// A vehicle that stands beside a road.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum VehicleKind {
    /// A yellow taxi.
    Taxi,
    /// An old car.
    Car,
    /// A large car of someone who earns well.
    Suv,
    /// A minibus with luggage on its roof.
    Minibus,
    /// A truck with a cover over its load.
    Truck,
    /// A large bus that goes from town to town.
    Bus,
    /// A small car with a large door at its rear.
    Hatchback,
    /// A pickup.
    Pickup,
    /// A long car with a rack on its roof, which takes people from town to town.
    StationWagon,
    /// Half a motorbike with a box on two wheels behind it.
    Tricycle,
    /// A truck that brings sand.
    DumpTruck,
    /// A truck that brings fuel.
    Tanker,
}

impl VehicleKind {
    /// Every kind.
    pub const ALL: [Self; 12] = [
        Self::Taxi,
        Self::Car,
        Self::Suv,
        Self::Minibus,
        Self::Truck,
        Self::Bus,
        Self::Hatchback,
        Self::Pickup,
        Self::StationWagon,
        Self::Tricycle,
        Self::DumpTruck,
        Self::Tanker,
    ];

    /// Its length, its width and its height, in metres: those of its model.
    #[must_use]
    pub fn size(self) -> (f32, f32, f32) {
        match self {
            Self::Taxi => (4.4, 1.74, 1.4),
            Self::Car => (4.4, 1.85, 1.4),
            Self::Suv => (4.8, 2.08, 1.84),
            Self::Minibus => (4.7, 2.25, 2.26),
            Self::Truck => (7.0, 2.44, 3.01),
            Self::Bus => (10.8, 3.35, 3.76),
            Self::Hatchback => (3.7, 1.84, 1.5),
            Self::Pickup => (5.0, 2.14, 1.99),
            Self::StationWagon => (4.84, 1.94, 1.77),
            Self::Tricycle => (3.3, 1.24, 1.29),
            Self::DumpTruck => (7.0, 3.12, 3.58),
            Self::Tanker => (8.2, 3.04, 3.16),
        }
    }
}

/// A vehicle that stands beside a road.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Vehicle {
    /// What it is.
    pub kind: VehicleKind,
    /// The ground it takes.
    pub area: Area,
    /// Which way its front looks: along its street.
    pub towards: (f32, f32),
    /// Any number: it picks the colour of its paint.
    pub variant: u8,
}

/// A hole in a street that the map digs.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Pit {
    /// Its middle.
    pub at: (f32, f32),
    /// What fills it, if it is a wide dip and not a pothole.
    pub water: Option<Source>,
}

/// How a speed bump was made.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum BumpKind {
    /// Asphalt, built with the road or by the people who live beside it.
    Built,
    /// Blocks of rubber, bolted on the road next to each other.
    Laid,
}

impl BumpKind {
    /// From the road to the top, in metres.
    #[must_use]
    pub fn height(self) -> f32 {
        match self {
            Self::Built => 0.1,
            Self::Laid => 0.05,
        }
    }

    /// Length along the street, in metres.
    #[must_use]
    pub fn length(self) -> f32 {
        match self {
            Self::Built => 2.0,
            Self::Laid => 0.6,
        }
    }
}

/// A speed bump, from one side of a street to the other.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SpeedBump {
    /// How it was made.
    pub kind: BumpKind,
    /// Its middle, in the middle of the street.
    pub at: (f32, f32),
    /// Whether its street goes along `x`.
    pub is_across: bool,
}

impl SpeedBump {
    /// Length across the street, in metres. The asphalt of the best road goes a little further.
    pub const WIDTH: f32 = 8.5;

    /// One that was built on a street along `z`, such as the main street.
    #[must_use]
    pub fn built(z: f32) -> Self {
        Self { kind: BumpKind::Built, at: (0.0, z), is_across: false }
    }

    /// Distance from its middle to `x`, `z`: across the street, then along it.
    #[must_use]
    pub fn locate(&self, x: f32, z: f32) -> (f32, f32) {
        let (dx, dz) = ((x - self.at.0).abs(), (z - self.at.1).abs());
        if self.is_across { (dz, dx) } else { (dx, dz) }
    }

    /// The ground up to `around` metres before and behind it.
    #[must_use]
    pub fn area(&self, around: f32) -> Area {
        let (across, along) = (Self::WIDTH / 2.0, self.kind.length() / 2.0 + around);
        Area::around(self.at, if self.is_across { (along, across) } else { (across, along) })
    }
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

/// The washing beside some houses, and the pots in front of some kitchens. They follow the
/// buildings, wherever those stand.
fn chores(buildings: &[Building]) -> impl Iterator<Item = Object> {
    let every =
        |kind, number: usize| buildings.iter().filter(move |it| it.kind == kind).step_by(number);
    let beside = |it: &Building, along: f32, ahead: f32| {
        let ((x, z), (ahead_x, ahead_z)) = (it.area.middle(), it.towards);
        (x + ahead_x * ahead + ahead_z * along, z + ahead_z * ahead - ahead_x * along)
    };
    let lines = every(BuildingKind::House, WASHING.0).map(move |it| {
        let (width, depth, _) = it.kind.size();
        // It hangs along the side wall, so that a rider sees the clothes from the street.
        let at = beside(it, width / 2.0 + WASHING.1, depth / 2.0 - ObjectKind::WashingLine.room());
        let towards = (it.towards.1, -it.towards.0);
        Object { kind: ObjectKind::WashingLine, at, towards }
    });
    let pots = every(BuildingKind::Kitchen, POTS.0).map(move |it| {
        let at = beside(it, 1.0, it.kind.size().1 / 2.0 + POTS.1);
        Object { kind: ObjectKind::CookingPot, at, towards: it.towards }
    });
    lines.chain(pots)
}

/// A building beside the main street at a place with a name, this far from it.
fn beside(place: &Place, kind: BuildingKind, (x, z): (f32, f32)) -> Building {
    let (width, depth, height) = kind.size();
    let area = Area::around((place.at.0 + x, place.at.1 + z), (depth / 2.0, width / 2.0));
    Building { kind, area, height, towards: (-x.signum(), 0.0), variant: 0 }
}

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
    /// The speed bumps: before crossings, beside homes, and where a fast road meets a place.
    pub bumps: Vec<SpeedBump>,
}

/// Half the width of the ground on the two sides of the main street and of the road out.
pub const STRIP: f32 = 30.0;

impl Map {
    /// The crossroads neighbourhood, one road out of it, and a stub where the next one starts.
    #[must_use]
    pub fn first(seed: u32) -> Self {
        let street = |from, to, quality, main, life| Street { from, to, quality, main, life };
        let laid = |x, z, is_across| SpeedBump { kind: BumpKind::Laid, at: (x, z), is_across };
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
            bumps: vec![
                // The people of the main street built two, before the traders' lane and the axis.
                SpeedBump::built(-60.0),
                SpeedBump::built(-130.0),
                // The two ends of the good road out.
                SpeedBump::built(-345.0),
                SpeedBump::built(-595.0),
                // The heavy axis, before each crossing.
                laid(-100.0, -150.0, true),
                laid(-22.0, -150.0, true),
                laid(22.0, -150.0, true),
                laid(100.0, -150.0, true),
                // The street of houses.
                laid(120.0, 30.0, false),
                laid(120.0, -45.0, false),
            ],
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
        for street in &self.streets {
            for side in [-1.0, 1.0] {
                self.build_a_side(street, side, &mut rng, &mut buildings);
            }
        }
        self.raise_the_monument(&mut buildings);
        buildings
    }

    /// The buildings on one side of a street, and the goods on the road in front of them.
    fn build_a_side(
        &self,
        street: &Street,
        side: f32,
        rng: &mut Rng,
        buildings: &mut Vec<Building>,
    ) {
        let inside = self.ground.first().map_or(Area::around((0.0, 0.0), (0.0, 0.0)), |it| *it);
        let mut done = 0.0;
        while done < street.length() {
            let here = street.place(side, done, 0.0);
            let life = if inside.contains(here.0, here.1) { street.life } else { Life::OpenRoad };
            let (least, most) = life.gap();
            let gap = least + (most - least) * rng.f32();
            let is_built = rng.f32() < life.density();
            let has_goods = street.life == Life::Trade && rng.f32() < 0.6;
            let has_front = rng.f32() < 0.6;
            let variant = rng.u8(..);
            let kind = life.build(rng);
            let (width, depth, _) = kind.size();
            let middle = done + width / 2.0;
            let front = kind.front().filter(|_| has_front);
            let room = if front.is_some() { TERRACE } else { 0.0 };
            let new = street.building(kind, side, middle, street.setback() + room, variant);
            // The ground in front of it is its own.
            let deep = street.lot(side, middle, street.setback(), (width, depth + room));
            let is_free = self.is_free(&deep, buildings);
            if is_free && is_built {
                buildings.push(new);
                buildings.extend(front.map(|front| {
                    street.building(front, side, middle, street.setback() + 0.2, variant)
                }));
            }
            if has_goods {
                let from = GOODS - GOODS_SIZE.1 / 2.0;
                let goods = street.building(BuildingKind::Goods, side, middle, from, variant);
                if self.is_open(&goods.area)
                    && buildings.iter().all(|it| !it.area.overlaps(&goods.area.grown(1.5)))
                {
                    buildings.push(goods);
                }
            }
            done += if is_free { width + gap } else { NEXT_TRY };
        }
    }

    /// What stands along the streets beside the buildings and the lamps: poles, plants and signs.
    #[must_use]
    pub fn objects(&self) -> Vec<Object> {
        let mut rng = Rng::with_seed(u64::from(self.seed) ^ 0x7ee5);
        let buildings = self.buildings();
        let lamps = self.lamps();
        let mut objects: Vec<Object> = Vec::new();
        for street in &self.streets {
            for object in street.poles_and_signs().into_iter().chain(street.plants(&mut rng)) {
                let tries: &[f32] = if object.kind.is_close() { &POLE_TRIES } else { &[0.0] };
                let places = tries.iter().map(|&along| street.moved(&object, along));
                let has_room = |it: &Object| self.has_room(it, &buildings, &lamps, &objects);
                if let Some(object) = places.into_iter().find(has_room) {
                    objects.push(object);
                }
            }
        }
        for object in chores(&buildings) {
            let far = |other: (f32, f32), least: f32| {
                (other.0 - object.at.0).hypot(other.1 - object.at.1) >= least
            };
            let leaves_a_way = |it: &Building| {
                it.kind != BuildingKind::Goods
                    || it.area.distance(object.at.0, object.at.1) >= BEHIND_GOODS
            };
            if buildings.iter().all(leaves_a_way)
                && lamps.iter().all(|it| far(it.at, object.kind.room() + 0.5))
                && objects.iter().all(|it| far(it.at, object.kind.room() + it.kind.room()))
            {
                objects.push(object);
            }
        }
        objects
    }

    /// The vehicles that stand beside the roads.
    #[must_use]
    pub fn vehicles(&self) -> Vec<Vehicle> {
        let mut rng = Rng::with_seed(u64::from(self.seed) ^ 0x7a11);
        let (buildings, lamps, objects) = (self.buildings(), self.lamps(), self.objects());
        let mut vehicles: Vec<Vehicle> = Vec::new();
        for street in self.streets.iter().filter(|it| it.has_a_broken_bus()) {
            vehicles.push(street.vehicle(VehicleKind::Bus, 1.0, BROKEN_BUS, true));
        }
        for street in &self.streets {
            for side in [-1.0, 1.0] {
                let (least, most) = VEHICLES_APART;
                let mut along = most * rng.f32();
                while along < street.length() {
                    let kind = street.life.parked(&mut rng);
                    let keeps_right = rng.f32() >= WRONG_WAY;
                    let gap = least + (most - least) * rng.f32();
                    let vehicle = kind.map(|kind| street.vehicle(kind, side, along, keeps_right));
                    vehicles.extend(vehicle.filter(|it| {
                        self.can_park(&it.area, &buildings, &lamps, &objects)
                            && vehicles
                                .iter()
                                .all(|other| !other.area.overlaps(&it.area.grown(3.0)))
                    }));
                    along += gap;
                }
            }
        }
        // Chosen last, so that no choice moves a vehicle.
        for vehicle in &mut vehicles {
            vehicle.variant = rng.u8(..);
        }
        vehicles
    }

    fn can_park(
        &self,
        area: &Area,
        buildings: &[Building],
        lamps: &[StreetLamp],
        objects: &[Object],
    ) -> bool {
        let (from_a_house, from_a_pole) = BESIDE_A_VEHICLE;
        let leaves_a_way = |it: &Building| {
            // A bike that slips behind the goods must be able to come out again.
            let way = if it.kind == BuildingKind::Goods { BEHIND_GOODS } else { from_a_house };
            !it.area.overlaps(&area.grown(way))
        };
        let clear = area.grown(from_a_pole);
        let near_a_crossing = area.grown(POLE_FREE);
        self.ground.iter().any(|ground| {
            let inner = ground.grown(-PASSAGE);
            inner.contains(area.low.0, area.low.1) && inner.contains(area.high.0, area.high.1)
        }) && self.streets.iter().all(|street| !street.area(HALF_WIDTH).overlaps(area))
            && self.bumps.iter().all(|bump| !bump.area(PASSAGE).overlaps(area))
            && self.crossings().iter().all(|it| !near_a_crossing.contains(it.0, it.1))
            && [KIOSK, WORKSHOP].iter().all(|it| !Area::around(*it, AROUND_A_STOP).overlaps(area))
            && buildings.iter().all(leaves_a_way)
            && lamps.iter().all(|it| !clear.contains(it.at.0, it.at.1))
            && objects.iter().filter_map(Object::solid).all(|it| !it.overlaps(&clear))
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
        let leaves_the_stops = [KIOSK, WORKSHOP]
            .iter()
            .all(|it| Area::around(*it, AROUND_A_STOP).distance(x, z) > 1.0);
        self.ground.iter().any(|ground| ground.grown(-room).contains(x, z))
            && off_the_streets
            && leaves_the_stops
            && self.crossings().iter().all(|it| far(*it, POLE_FREE))
            && buildings.iter().all(|it| it.area.distance(x, z) >= room && leaves_a_way(it))
            && lamps.iter().all(|it| far(it.at, room + 0.5))
            && objects.iter().all(|it| far(it.at, room + it.kind.room()))
    }

    /// The buildings that are always there.
    fn landmarks(&self) -> Vec<Building> {
        let mut landmarks = Vec::new();
        for place in &self.places {
            if place.kind == PlaceKind::PoliceCheck {
                landmarks.push(beside(place, BuildingKind::PoliceHut, (9.0, 0.0)));
            }
        }
        landmarks
    }

    /// The monument takes the place of the houses on its corner, so that all others stay where they
    /// are.
    fn raise_the_monument(&self, buildings: &mut Vec<Building>) {
        for place in self.places.iter().filter(|it| it.kind == PlaceKind::Crossroads) {
            let monument = beside(place, BuildingKind::Monument, MONUMENT);
            let around = monument.area.grown(PASSAGE);
            buildings.retain(|it| !it.area.overlaps(&around));
            buildings.push(monument);
        }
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
        let off_the_streets =
            self.streets.iter().all(|street| !street.area(street.setback() - 0.1).overlaps(area));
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
        assert_eq!(landmarks(BuildingKind::Monument), 1);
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
        for kind in BuildingKind::ALL {
            assert!(kinds(kind) > 0, "no {kind:?}");
        }
    }

    #[test]
    fn speed_bumps_lie_across_a_street_and_away_from_its_crossings() {
        let map = Map::first(1);
        for bump in &map.bumps {
            let (x, z) = bump.at;
            let street = map.streets.iter().find(|street| {
                let place = street.locate(x, z);
                street.is_across() == bump.is_across && place.across == 0.0 && place.beyond == 0.0
            });
            let street = street.unwrap();
            for (crossing_x, crossing_z) in map.crossings() {
                let away = (x - crossing_x).hypot(z - crossing_z);
                assert!(away > HALF_WIDTH + 5.0, "a bump {away} m from a crossing, at {x}, {z}");
            }
            // Rubber blocks need a road that holds the bolts.
            assert!(bump.kind == BumpKind::Built || street.quality > 0.8, "at {x}, {z}");
        }
        let kinds: Vec<_> = map.bumps.iter().map(|bump| bump.kind).collect();
        assert!(kinds.contains(&BumpKind::Built) && kinds.contains(&BumpKind::Laid));
    }

    #[test]
    fn every_building_looks_at_its_street() {
        let map = map();
        for Building { kind, area, towards, .. } in map.buildings() {
            let (x, z) = area.middle();
            let (width, depth, _) = kind.size();
            let (along_x, along_z) = area.size();
            let across = if towards.0 == 0.0 { along_z } else { along_x };
            assert!((across - depth).abs() < 1e-3 && (along_x + along_z - width - depth) < 1e-3);
            let near = (0..=20u8).any(|step| {
                let ahead = f32::from(step);
                let ahead = (x + ahead * towards.0, z + ahead * towards.1);
                map.streets.iter().any(|street| street.area(1.0).contains(ahead.0, ahead.1))
            });
            assert!(near, "{kind:?} at {x}, {z} looks away");
        }
    }

    #[test]
    fn objects_stand_beside_the_roads_and_not_in_each_other() {
        let map = map();
        let (objects, buildings, lamps) = (map.objects(), map.buildings(), map.lamps());
        for (at, object) in objects.iter().enumerate() {
            let (x, z) = object.at;
            assert!(map.has_ground(x, z));
            for street in &map.streets {
                assert!(!street.area(HALF_WIDTH + 1.0).contains(x, z), "{object:?} on a road");
            }
            let solid = object.solid().unwrap_or(Area::around(object.at, (0.1, 0.1)));
            assert!(buildings.iter().all(|it| !it.area.overlaps(&solid)), "{object:?} in a house");
            // A soak ride got stuck between goods, a pole and a house.
            let mut goods = buildings.iter().filter(|it| it.kind == BuildingKind::Goods);
            assert!(
                object.solid().is_none() || goods.all(|it| it.area.distance(x, z) > 2.9),
                "{object:?} closes the way behind the goods"
            );
            let away = |other: (f32, f32)| (other.0 - x).hypot(other.1 - z);
            assert!(lamps.iter().all(|it| away(it.at) > 0.5));
            assert!(objects[at + 1..].iter().all(|it| away(it.at) > 0.5));
            for stop in [KIOSK, WORKSHOP] {
                assert!(Area::around(stop, AROUND_A_STOP).distance(x, z) > 0.0, "{object:?}");
            }
        }
        for kind in ObjectKind::ALL {
            assert!(objects.iter().any(|it| it.kind == kind), "no {kind:?}");
        }
    }

    #[test]
    fn vehicles_stand_beside_the_roads_and_leave_a_way() {
        let map = map();
        let (vehicles, buildings) = (map.vehicles(), map.buildings());
        let (lamps, objects) = (map.lamps(), map.objects());
        assert!((25..=40).contains(&vehicles.len()), "{} vehicles", vehicles.len());
        for (at, vehicle) in vehicles.iter().enumerate() {
            let area = &vehicle.area;
            for street in &map.streets {
                assert!(!street.area(HALF_WIDTH).overlaps(area), "{vehicle:?} on a road");
            }
            let mut bumps = map.bumps.iter();
            assert!(bumps.all(|it| !it.area(0.5).overlaps(area)), "{vehicle:?} on a speed bump");
            let beside = area.grown(1.1);
            assert!(buildings.iter().all(|it| !it.area.overlaps(&beside)), "{vehicle:?}");
            assert!(vehicles[at + 1..].iter().all(|it| !it.area.overlaps(&beside)), "{vehicle:?}");
            assert!(lamps.iter().all(|it| !area.contains(it.at.0, it.at.1)), "{vehicle:?}");
            let mut solids = objects.iter().filter_map(Object::solid);
            assert!(solids.all(|it| !it.overlaps(area)), "{vehicle:?} against a pole");
            for stop in [KIOSK, WORKSHOP] {
                assert!(!Area::around(stop, AROUND_A_STOP).overlaps(area), "{vehicle:?}");
            }
            // Its length lies along the way that it looks.
            let (length, width, _) = vehicle.kind.size();
            let (along_x, along_z) = area.size();
            let ahead = if vehicle.towards.0 == 0.0 { along_z } else { along_x };
            assert!((ahead - length).abs() < 1e-3 && (along_x + along_z - length - width) < 1e-3);
        }
        for kind in VehicleKind::ALL {
            assert!(vehicles.iter().any(|it| it.kind == kind), "no {kind:?}");
        }
    }

    #[test]
    fn a_branch_warns_those_who_drive_up_to_the_broken_bus() {
        let map = map();
        let vehicles = map.vehicles();
        let mut buses = vehicles.iter().filter(|it| it.kind == VehicleKind::Bus);
        let bus = buses.next().expect("a bus");
        assert!(buses.next().is_none());
        let objects = map.objects();
        let branch = objects.iter().find(|it| it.kind == ObjectKind::Branch).expect("a branch");
        let (x, z) = bus.area.middle();
        let ahead = (branch.at.0 - x) * bus.towards.0 + (branch.at.1 - z) * bus.towards.1;
        assert!((-20.0..-8.0).contains(&ahead), "the branch is {ahead} m ahead");
    }

    #[test]
    fn the_road_works_are_whole() {
        let map = map();
        let objects = map.objects();
        for (kind, least) in
            WORKS.map(|(kind, ..)| (kind, WORKS.iter().filter(move |it| it.0 == kind)))
        {
            let found: Vec<_> = objects.iter().filter(|it| it.kind == kind).collect();
            assert_eq!(found.len(), least.count(), "{kind:?}");
            let far = |it: &&Object| (it.at.0 - found[0].at.0).abs() > 40.0;
            assert!(!found.iter().any(far), "{kind:?} stands alone");
        }
    }

    #[test]
    fn most_drivers_park_with_the_traffic_on_the_right() {
        let map = map();
        let vehicles = map.vehicles();
        let keeps_right = |it: &&Vehicle| {
            let ((x, z), (ahead_x, ahead_z)) = (it.area.middle(), it.towards);
            // The point 4 to 10 metres to its left is on its road.
            map.streets.iter().any(|street| {
                (4..=10u8)
                    .map(f32::from)
                    .any(|left| street.area(1.0).contains(x + ahead_z * left, z - ahead_x * left))
            })
        };
        let right = vehicles.iter().filter(keeps_right).count();
        assert!(right * 10 >= vehicles.len() * 6 && right < vehicles.len(), "{right}");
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
