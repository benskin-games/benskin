//! How far each thing in the town is seen.

use benskin_sim::{
    clutter::Clutter,
    map::{BuildingKind, Crop, ObjectKind, VehicleKind},
    quality::Level,
};

use super::{Look, Reach, Tree, cattle, hospital, port, quarry, scrap, village};
use crate::{goods_look, landmark_look, ministry_look, mosque_look, vehicle_look, village_look};

impl Look {
    /// Whether anybody would miss it from far. The goods in front of a shop are too small, and the
    /// posts of lamps and wires are too thin. A pole can fall too, so it is in no mesh of the far town.
    pub(crate) fn shows_from_afar(self) -> bool {
        !matches!(
            self.plain(),
            Self::Building(
                BuildingKind::Display | BuildingKind::SchoolBell | BuildingKind::Stretcher,
                _,
            )
                // A rider sees what is under its roof, so no box can lie there.
                | Self::Building(BuildingKind::OpenHut, _)
                | Self::Lamp
                | Self::Beside(_)
                | Self::Object(
                    ObjectKind::BrokenLamp
                        | ObjectKind::PowerPole
                        | ObjectKind::WashingLine
                        | ObjectKind::CookingPot
                        | ObjectKind::RoadSign
                        | ObjectKind::Sign(_)
                        | ObjectKind::TrafficCone
                        | ObjectKind::Barrier
                        | ObjectKind::Drum
                        | ObjectKind::Branch
                )
        )
    }

    /// The most triangles that it takes from some way off, and from far.
    pub(crate) fn most_from_afar(self) -> [usize; 2] {
        if let Self::Building(kind, _) = self
            && let Some(most) = mosque_look::most_from_afar(kind)
        {
            return most;
        }
        if let Self::Building(kind, _) = self
            && let Some(most) = cattle::most_from_afar(kind)
        {
            return most;
        }
        if let Some(most) = scrap::most_from_afar(self) {
            return most;
        }
        if village::models(self).is_some() {
            return village::most_from_afar(self);
        }
        if port::models(self).is_some() {
            return port::most_from_afar(self);
        }
        match self {
            Self::Building(BuildingKind::EarthHouse | BuildingKind::OpenHut, _) => {
                village_look::MOST_FROM_AFAR
            }
            // Its light copy is a file. From far, its fence, its hut, its gate and its sign are boxes.
            Self::Building(BuildingKind::Scrapyard, _) => [2_950, 132],
            Self::Building(kind, _) if hospital::models(kind).is_some() => hospital::MOST,
            Self::Building(kind, _) if kind.is_of_a_quarry() => quarry::most_from_afar(kind),
            Self::Building(kind, _) if landmark_look::models(kind).is_some() => {
                landmark_look::MOST_FROM_AFAR
            }
            Self::Building(..) if self.is_textured() => ministry_look::MOST_FROM_AFAR,
            Self::Tree(Tree::Kapok) => [1_400, 240],
            // No light level shows it.
            Self::Tree(_) => [900, 240],
            Self::Beside(Clutter::Bougainvillea) => [210, 110],
            Self::Beside(_) if self.is_spread_goods() => goods_look::MOST_FROM_AFAR[1],
            Self::Beside(_) => [400, 16],
            // Without most of its leaves, a palm is a post.
            Self::Object(ObjectKind::Palm) => [480, 150],
            Self::Object(ObjectKind::BananaPlant) => [426, 126],
            Self::Object(ObjectKind::LargeTree) => [400, 108],
            Self::Object(ObjectKind::SmallTree) => [190, 72],
            Self::Object(ObjectKind::Bush) => [170, 36],
            Self::Object(ObjectKind::Crop(Crop::Tea)) => [110, 28],
            // With one picture for the fruit of each branch.
            Self::Object(ObjectKind::Crop(Crop::Coffee)) => [140, 28],
            // This look replaces the whole one on the light levels: see `reach`.
            Self::Building(BuildingKind::Villa, 2..) => [560, 30],
            // The leaves of its gate are small parts.
            Self::Building(BuildingKind::Villa, _) => [240, 30],
            // Its column and its steps are many small parts.
            Self::Building(BuildingKind::Monument, _) => [240, 60],
            Self::Building(BuildingKind::RiderMonument | BuildingKind::DrumMonument, _) => {
                [400, 96]
            }
            // With fewer, its ribs close to a block around the foot.
            Self::Building(BuildingKind::MushroomRoofs, _) => [500, 60],
            // The last number is that of their boxes: see `frame`. With fewer than the first, the
            // faculty loses the sheets of its roof.
            Self::Building(BuildingKind::Faculty, _) => [1500, 108],
            Self::Building(BuildingKind::CampusGate, _) => [400, 84],
            // Its long sides are many roofs behind each other, each of them a small part.
            Self::Building(BuildingKind::Cathedral, _) => [400, 90],
            // Its rows of doors show from far.
            Self::Building(BuildingKind::StudentRooms, _) => [400, 40],
            // Its posts and its rail tell it from a plain house.
            Self::Building(BuildingKind::Veranda, _) => [240, 30],
            Self::Building(BuildingKind::HillHouse, _) => [240, 36],
            // Without its posts, its roof floats.
            Self::Building(BuildingKind::HillShed, _) => [500, 84],
            // There is one, and each leg and brace of its lattice shows against the sky.
            Self::Building(BuildingKind::HillMast, _) => [1_600, 84],
            // Many pieces stand side by side, and each one is a plain slab.
            Self::Building(BuildingKind::YardWall, _) => [24, 12],
            Self::Building(BuildingKind::StadiumWall, 0..2) => [60, 12],
            // The words on its boards tell whose stadium it is.
            Self::Building(BuildingKind::StadiumWall, _) => [150, 12],
            // Only the seats and the roof tell a stand from a wall.
            Self::Building(BuildingKind::StadiumStand, _) => [500, 60],
            Self::Building(BuildingKind::StadiumTerrace, _) => [240, 30],
            // Its arch, its ball and its two booths.
            Self::Building(BuildingKind::StadiumGate, _) => [400, 60],
            // The mast is thin, and it shows from far away.
            Self::Building(BuildingKind::Floodlight, _) => [160, 40],
            Self::Building(BuildingKind::MarketShed, _) => [240, 30],
            // A wall without windows does not look like flats.
            Self::Building(BuildingKind::TallBuilding, _) => [360, 20],
            Self::Building(BuildingKind::Unfinished, 0) => [300, 108],
            Self::Building(BuildingKind::Unfinished, _) => [250, 30],
            // Without its balcony and its doors, it is a plain block.
            Self::Building(BuildingKind::TwoStorey, 1..) => [300, 30],
            // Without enough triangles, tables lose their legs and parasols their poles.
            Self::Building(
                BuildingKind::Goods | BuildingKind::Display | BuildingKind::Terrace,
                _,
            ) => [400, 16],
            // Its board, its open front and its roof tell a shop from a house.
            Self::Building(BuildingKind::Shop | BuildingKind::Bar, _) => [230, 18],
            Self::Building(BuildingKind::Callbox | BuildingKind::Stall, _) => [110, 16],
            // Its two towers show from far away.
            Self::Building(BuildingKind::PowerStation, _) => [500, 90],
            // Without its posts and its wires, the yard is a plain slab.
            Self::Building(BuildingKind::TransformerYard, _) => [420, 60],
            Self::Building(BuildingKind::FuelTanks | BuildingKind::BottlingWorks, _) => [320, 60],
            Self::Building(BuildingKind::Factory, _) => [260, 50],
            // Openwork, posts and rails are small parts, and they are what one knows each of them by.
            Self::Building(
                BuildingKind::RailwayStation
                | BuildingKind::GoodsShed
                | BuildingKind::CoveredMarket
                | BuildingKind::RoundChurch
                | BuildingKind::TownHall
                | BuildingKind::ParadeStand,
                _,
            ) => [400, 60],
            Self::Building(BuildingKind::MarketGate | BuildingKind::LeleMonument, _) => [320, 60],
            Self::Building(BuildingKind::OldWagon, _) => [260, 40],
            // One street of trade shows many of them at once.
            Self::Building(BuildingKind::Kitchen, _) => [160, 16],
            Self::Building(..) if self.is_small() => [220, 16],
            // The letters are the smallest parts, and a sign without them says nothing.
            Self::Object(ObjectKind::Sign(_)) => [340, 16],
            Self::Object(ObjectKind::BrokenLamp) => [170, 18],
            Self::Object(_) => [120, 16],
            Self::Vehicle(kind) => vehicle_look::most_from_afar(kind),
            // `lamp_post.rs` makes what shows from some way off.
            Self::Lamp => [160, 18],
            // Its rails tell it from the road.
            Self::Bridge(_) => [500, 60],
            // With fewer, a house loses its doors and its windows.
            Self::Ware(_) if self.is_spread_goods() => goods_look::MOST_FROM_AFAR[0],
            _ => [220, 18],
        }
    }

    /// How far its nearer looks show.
    pub(crate) fn reach(self, level: Level) -> Reach {
        let reach = self.reach_from_afar(level);
        match self.last_seen(level) {
            // No farther look takes over.
            Some(middle) if !self.stands_alone() => Reach { middle, ..reach },
            // Each look needs its own room before the next one takes over.
            Some(last) => {
                let middle = reach.middle.min(last * 0.8);
                Reach { whole: reach.whole.min(middle * 0.8), middle }
            }
            None => reach,
        }
    }

    fn reach_from_afar(self, level: Level) -> Reach {
        use VehicleKind::{Bus, DumpTruck, Tanker, Truck};

        if matches!(self, Self::Vehicle(Truck | DumpTruck | Tanker | Bus)) && level.is_light() {
            // Its plain model has up to 9,000 triangles. Beside a market or a row of shops, that is too
            // much for a light level. Only somebody on foot comes this near.
            let (whole, middle) = if level == Level::Least { (3.0, 28.0) } else { (3.5, 30.0) };
            return Reach { whole, middle };
        }
        if matches!(self, Self::OffATerrace(_)) {
            // A chair is too small for the reach of a house.
            let Reach { middle, .. } = self.plain().reach_from_afar(level);
            return Reach { middle, ..super::detailed::REACH };
        }
        if self != self.plain() {
            let reach = super::detailed::REACH;
            let nearer = super::detailed::WHOLE_ON_MEDIUM;
            let whole = if level == Level::Medium { nearer } else { reach.whole };
            let reach = Reach { whole, ..reach };
            if !self.plain().is_textured() {
                return reach;
            }
            // The low things of the port and the small houses of the mosque are gone earlier.
            let Reach { middle, .. } = self.plain().reach_from_afar(level);
            return Reach { middle: middle.min(reach.middle), ..reach };
        }
        if self.is_spread_goods() {
            return goods_look::reach(level);
        }
        if crate::flora::has_portrait(self) {
            // Then a picture of the same leaves takes over, for a few triangles. That of a very high tree
            // is not as sharp.
            let high = if matches!(self, Self::Tree(Tree::Kapok)) { 2.5 } else { 1.0 };
            let (whole, middle) = match level {
                Level::Least => (8.0, 18.0),
                Level::Light => (10.0, 20.0),
                Level::Medium => (12.0, 26.0),
                Level::Strong => (30.0, 62.0),
                Level::Full => (60.0, 160.0),
            };
            return Reach { whole: whole * high, middle: middle * high };
        }
        if let Self::Building(kind, _) = self
            && kind.is_of_a_quarry()
        {
            return quarry::reach(kind, level);
        }
        if let Some(reach) = scrap::reach(self, level) {
            return reach;
        }
        let is_yard = matches!(self, Self::Building(BuildingKind::Scrapyard, _));
        if is_yard || matches!(self, Self::Vehicle(_)) {
            return match level {
                // The light copy keeps the texture. Only the corners of a vehicle beside the
                // player show in a small picture.
                Level::Least if is_yard => Reach { whole: 0.1, middle: 26.0 },
                Level::Light if is_yard => Reach { whole: 0.2, middle: 30.0 },
                Level::Least => Reach { whole: 6.0, middle: 28.0 },
                Level::Light => Reach { whole: 6.5, middle: 30.0 },
                Level::Medium if matches!(self, Self::Vehicle(it) if it.has_three_wheels()) => {
                    Reach { whole: 14.0, middle: 110.0 }
                }
                Level::Medium => Reach { whole: 25.0, middle: 110.0 },
                Level::Strong => Reach { whole: 60.0, middle: 250.0 },
                Level::Full => Reach { whole: 120.0, middle: 500.0 },
            };
        }
        if village::models(self).is_some() {
            return village::reach(self, level);
        }
        if let Self::Building(kind, _) = self
            && let Some(reach) = mosque_look::reach(kind, level)
        {
            return reach;
        }
        if let Self::Building(kind, _) = self
            && hospital::models(kind).is_some()
        {
            return hospital::reach(kind, level);
        }
        if port::models(self).is_some() {
            return port::reach(self, level);
        }
        if matches!(self, Self::Building(BuildingKind::EarthHouse | BuildingKind::OpenHut, _)) {
            return village_look::reach(level);
        }
        if let Self::Building(kind, _) = self
            && landmark_look::models(kind).is_some()
        {
            return landmark_look::reach(level);
        }
        if matches!(self, Self::Building(..)) && self.is_textured() {
            return ministry_look::reach(level);
        }
        if matches!(self, Self::Building(BuildingKind::Villa, 2..)) {
            // Its barbed wire alone has 1,800 triangles: too many beside the road for a light level.
            match level {
                Level::Least => return Reach { whole: 8.0, middle: 42.0 },
                Level::Light => return Reach { whole: 9.0, middle: 48.0 },
                _ => {}
            }
        }
        if self.is_goods() || matches!(self, Self::Building(BuildingKind::Display, _)) {
            // Its food has up to 30,000 triangles, so its light copy takes over earlier: see
            // `whole_food`.
            return match level {
                Level::Least => Reach { whole: 4.0, middle: 25.0 },
                Level::Light => Reach { whole: 5.0, middle: 32.0 },
                Level::Medium if matches!(self, Self::Beside(_)) => {
                    Reach { whole: 9.0, middle: 110.0 }
                }
                Level::Medium => Reach { whole: 12.0, middle: 110.0 },
                Level::Strong => Reach { whole: 40.0, middle: 250.0 },
                Level::Full => Reach { whole: 60.0, middle: 500.0 },
            };
        }
        if matches!(self, Self::Lamp) && !level.is_light() {
            // Nobody sees its bolts from further.
            return match level {
                Level::Full => Reach { whole: 90.0, middle: 880.0 },
                Level::Strong => Reach { whole: 50.0, middle: 440.0 },
                _ => Reach { whole: 28.0, middle: 180.0 },
            };
        }
        if matches!(self, Self::Beside(_)) {
            // Several models stand together, and the light levels leave them out. Each shows in two
            // looks only, so it goes away after the second one.
            return match level {
                Level::Least => Reach { whole: 4.0, middle: 25.0 },
                Level::Light => Reach { whole: 5.0, middle: 35.0 },
                Level::Medium => Reach { whole: 10.0, middle: 70.0 },
                Level::Strong => Reach { whole: 40.0, middle: 90.0 },
                Level::Full => Reach { whole: 80.0, middle: 100.0 },
            };
        }
        if matches!(self, Self::Building(BuildingKind::YardWall | BuildingKind::StadiumWall, _)) {
            // It is a plain slab: a second look for the same wall is one more draw call.
            match level {
                Level::Least => return Reach { whole: 0.1, middle: 42.0 },
                Level::Light => return Reach { whole: 0.2, middle: 48.0 },
                _ => {}
            }
        }
        let is_tall = matches!(self, Self::Building(BuildingKind::TwoStorey, _));
        // A roof on many posts has up to 3,000 triangles, and trucks stand beside the stalls and the
        // market. The bars, the stones and the stairs of a house on the hill have as many. Rows of
        // cars wait at the gate of the station.
        let is_open = matches!(
            self,
            Self::Building(
                BuildingKind::Unfinished
                    | BuildingKind::MarketShed
                    | BuildingKind::StadiumGate
                    | BuildingKind::HillHouse
                    | BuildingKind::Stall
                    | BuildingKind::StationGate
                    | BuildingKind::FuelTanks,
                _
            )
        );
        let is_stall = matches!(self, Self::Building(BuildingKind::Stall, _));
        let is_on_stilts = matches!(self, Self::Building(BuildingKind::StiltHouse, _));
        let is_pole = matches!(self, Self::Object(ObjectKind::PowerPole | ObjectKind::BrokenLamp));
        match (level, self.is_small()) {
            // Two of them can face each other across a street, with 2,000 triangles each, and two
            // cars with 6,000 each can stand in front.
            (Level::Least, false) if is_open => Reach { whole: 11.0, middle: 42.0 },
            (Level::Light, false) if is_open => Reach { whole: 12.0, middle: 48.0 },
            (Level::Least, false) if is_tall => Reach { whole: 15.0, middle: 42.0 },
            (Level::Light, false) if is_tall => Reach { whole: 16.0, middle: 48.0 },
            (Level::Least, true) => Reach { whole: 8.0, middle: 25.0 },
            // Every packet on the shelves of a shop is a part, so shops are the heaviest of all.
            (Level::Least, false) if self.sells() => Reach { whole: 11.0, middle: 42.0 },
            (Level::Least, false) => Reach { whole: 20.0, middle: 42.0 },
            (Level::Light, true) => Reach { whole: 10.0, middle: 35.0 },
            (Level::Light, false) if self.sells() => Reach { whole: 12.0, middle: 48.0 },
            (Level::Light, false) => Reach { whole: 22.0, middle: 48.0 },
            (Level::Medium, true) if is_pole => Reach { whole: 30.0, middle: 85.0 },
            // Many of them stand close together, with up to 4,500 triangles each.
            (Level::Medium, true) => Reach { whole: 20.0, middle: 85.0 },
            (Level::Medium, false) if is_stall => Reach { whole: 20.0, middle: 130.0 },
            // On a lake nothing stands in front of the houses, so many show at once.
            (Level::Medium, false) if is_on_stilts => Reach { whole: 30.0, middle: 90.0 },
            // Close by, a house has 12,000 triangles.
            (Level::Medium, false) => Reach { whole: 42.0, middle: 130.0 },
            (Level::Strong, true) => Reach { whole: 80.0, middle: 250.0 },
            (Level::Strong, false) => Reach { whole: 140.0, middle: 440.0 },
            (Level::Full, true) => Reach { whole: 160.0, middle: 500.0 },
            (Level::Full, false) => Reach { whole: 280.0, middle: 880.0 },
        }
    }

    /// Up to where the food of a stall shows its whole model, in metres. A light level shows the light
    /// copy from the start.
    pub(crate) fn whole_food(self, level: Level) -> f32 {
        // The pitches of a market stand side by side.
        let is_pitch = matches!(self, Self::Beside(_));
        match level {
            Level::Least | Level::Light => 0.0,
            Level::Medium if is_pitch => 4.0,
            Level::Strong if is_pitch => 12.0,
            Level::Full if is_pitch => 20.0,
            Level::Medium => 5.0,
            Level::Strong => 20.0,
            Level::Full => 30.0,
        }
    }
}
