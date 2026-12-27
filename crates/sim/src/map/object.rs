//! What stands beside a road: objects and parked vehicles.

use super::Lot;
use crate::signs::Sign;

/// What grows in rows in a field. Every plant of a field is of the same kind.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Crop {
    /// Banana plants.
    Banana,
    /// Low trees with large leaves, whose fruit grows on the trunk.
    Cocoa,
    /// Tea: two pieces of hedge, cut flat, which go on in the next plant of the row.
    Tea,
    /// Coffee: bushes as high as a person, with red fruit along their branches.
    Coffee,
}

impl Crop {
    /// The plant beside a street that takes as much room.
    #[must_use]
    pub fn plain(self) -> ObjectKind {
        match self {
            Self::Banana => ObjectKind::BananaPlant,
            Self::Cocoa => ObjectKind::SmallTree,
            Self::Tea | Self::Coffee => ObjectKind::Bush,
        }
    }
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
    /// A plant of a field.
    Crop(Crop),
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
    /// A sign that somebody painted.
    Sign(Sign),
    /// A sign that warns of the road ahead.
    RoadSign,
    /// A cone in red and white.
    TrafficCone,
    /// A low concrete wall that closes a part of a road.
    RoadDivider,
    /// A barrier of planks in red and white.
    Barrier,
    /// An empty oil drum that marks the edge of a building site.
    Drum,
    /// A branch that a driver lays behind a broken vehicle, to warn the others.
    Branch,
}

impl ObjectKind {
    /// Every kind, except the crops: each takes the room of another plant.
    pub const ALL: [Self; 24] = [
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
        Self::Barrier,
        Self::Drum,
        Self::Branch,
        Self::Sign(Sign::Hair),
        Self::Sign(Sign::Tailor),
        Self::Sign(Sign::Photos),
        Self::Sign(Sign::Tyres),
        Self::Sign(Sign::Menu),
        Self::Sign(Sign::ForSale),
        Self::Sign(Sign::Market),
        Self::Sign(Sign::Milestone),
    ];

    /// Half the width and half the depth of what stops a bike, and its height. A bike goes through
    /// leaves and clothes, and a cone flies off without stopping it.
    #[must_use]
    pub fn trunk(self) -> Option<(f32, f32, f32)> {
        match self {
            Self::Crop(crop) => crop.plain().trunk(),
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
            Self::Sign(sign) => Some(sign.trunk()),
            Self::RoadDivider => Some((1.25, 0.3, 0.8)),
            Self::Barrier => Some((1.0, 0.29, 1.04)),
            Self::Drum => Some((0.3, 0.3, 0.9)),
        }
    }

    /// Whether it stands close to the road. All others keep behind the fronts of the houses.
    pub(super) fn is_close(self) -> bool {
        matches!(
            self,
            Self::PowerPole
                | Self::BrokenLamp
                | Self::RoadSign
                | Self::Sign(_)
                | Self::TrafficCone
                | Self::RoadDivider
                | Self::Barrier
                | Self::Drum
                | Self::Branch
        )
    }

    /// How much free ground it needs around its middle.
    pub(crate) fn room(self) -> f32 {
        match self {
            // More of them stand around the one in the middle.
            Self::Crop(Crop::Banana) => 3.6,
            Self::Crop(Crop::Tea) => 2.0,
            Self::Crop(Crop::Coffee) => 1.4,
            Self::Crop(crop) => crop.plain().room(),
            Self::LargeTree => 2.8,
            Self::Palm | Self::Billboard => 2.3,
            Self::BananaPlant => 1.7,
            Self::Sign(_) => 0.7,
            Self::WashingLine => 2.2,
            Self::CookingPot => 0.5,
            Self::SmallTree => 1.5,
            Self::Bush => 0.9,
            Self::PowerPole | Self::BrokenLamp | Self::RoadSign | Self::TrafficCone => 0.3,
            Self::Drum => 0.4,
            Self::Barrier => 1.1,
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
    pub fn solid(&self) -> Option<Lot> {
        let (half, deep, _) = self.kind.trunk()?;
        Some(Lot::around(self.at, (deep, half), self.towards))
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
    /// The same with a heap of sand in its box.
    SandTricycle,
    /// The same with sacks, cans and plantains.
    GoodsTricycle,
    /// A yellow tricycle with a roof, which takes people around their quarter.
    Keke,
    /// A truck that brings sand.
    DumpTruck,
    /// A truck that brings fuel.
    Tanker,
}

impl VehicleKind {
    /// Every kind.
    pub const ALL: [Self; 15] = [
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
        Self::SandTricycle,
        Self::GoodsTricycle,
        Self::Keke,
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
            Self::Tricycle | Self::SandTricycle | Self::GoodsTricycle => (3.3, 1.24, 1.44),
            Self::Keke => (2.6, 1.32, 1.75),
            Self::DumpTruck => (7.0, 3.12, 3.58),
            Self::Tanker => (8.2, 3.04, 3.16),
        }
    }

    /// Where its tyres touch the ground, seen from its middle: how far aside and how far ahead, in
    /// metres. A test of the game compares them with its model.
    #[must_use]
    pub fn tyres(self) -> [(f32, f32); 4] {
        // Half the distance between the two wheels in front, and how far ahead they are. Then the
        // same for those behind. Of two tyres side by side, it is the middle between them.
        let (front, rear) = match self {
            Self::Taxi => ((0.74, 1.33), (0.74, -1.31)),
            Self::Car => ((0.74, 1.33), (0.74, -1.31)),
            Self::Suv => ((0.79, 1.49), (0.79, -1.27)),
            Self::Minibus => ((0.76, 1.26), (0.76, -1.23)),
            Self::Truck => ((0.9, 2.22), (0.81, -1.61)),
            Self::Bus => ((1.09, 3.04), (0.93, -2.28)),
            Self::Hatchback => ((0.71, 1.14), (0.71, -1.22)),
            Self::Pickup => ((0.78, 1.51), (0.78, -1.34)),
            Self::StationWagon => ((0.74, 1.61), (0.74, -1.25)),
            // These have one wheel in front.
            Self::Tricycle | Self::SandTricycle | Self::GoodsTricycle => {
                ((0.0, 1.32), (0.5, -0.85))
            }
            Self::Keke => ((0.0, 1.02), (0.53, -0.93)),
            Self::DumpTruck => ((1.07, 1.83), (0.93, -1.9)),
            Self::Tanker => ((1.04, 2.6), (0.92, -1.84)),
        };
        [(-front.0, front.1), front, (-rear.0, rear.1), rear]
    }

    /// Whether it is a tricycle. These are small, and have as many triangles as a car or more.
    #[must_use]
    pub fn has_three_wheels(self) -> bool {
        matches!(self, Self::Tricycle | Self::SandTricycle | Self::GoodsTricycle | Self::Keke)
    }

    /// What stands here, by any number, where a driver of this kind parked. It never takes more ground:
    /// tricycles carry different loads, and some taxis have three wheels.
    pub(super) fn instead(self, number: u8) -> Self {
        const LOADS: [VehicleKind; 3] =
            [VehicleKind::GoodsTricycle, VehicleKind::Tricycle, VehicleKind::SandTricycle];
        match self {
            Self::Tricycle => LOADS[usize::from(number) % LOADS.len()],
            Self::Taxi if number.is_multiple_of(KEKES) => Self::Keke,
            _ => self,
        }
    }
}

/// One parked taxi in so many has three wheels.
const KEKES: u8 = 5;

/// A vehicle that stands beside a road.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Vehicle {
    /// What it is.
    pub kind: VehicleKind,
    /// The ground it takes.
    pub area: Lot,
    /// Which way its front looks: along its street.
    pub towards: (f32, f32),
    /// Any number: it picks the colour of its paint.
    pub variant: u8,
}
