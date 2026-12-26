//! How far each thing in the town is seen, and where its light is.

use benskin_sim::{
    clutter::Clutter,
    map::{BuildingKind, Crop, ObjectKind, VehicleKind},
    market::Pitch,
    quality::Level,
};
use bevy::prelude::*;

use super::{Look, Part, Reach, Tree};
use crate::{goods_look, landmark_look, ministry_look, vehicle_look, village_look};

impl Look {
    /// Whether anybody would miss it from far. The goods in front of a shop are too small, and the
    /// posts of lamps and wires are too thin. A pole can fall too, so it is in no mesh of the far town.
    pub(crate) fn shows_from_afar(self) -> bool {
        !matches!(
            self,
            Self::Building(BuildingKind::Display, _)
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
        match self {
            Self::Building(BuildingKind::EarthHouse | BuildingKind::OpenHut, _) => {
                village_look::MOST_FROM_AFAR
            }
            // Its light copy is a file. From far, its fence, its hut, its gate and its sign are boxes.
            Self::Building(BuildingKind::Scrapyard, _) => [2_950, 132],
            Self::Building(kind, _) if landmark_look::models(kind).is_some() => {
                landmark_look::MOST_FROM_AFAR
            }
            Self::Building(..) if self.is_textured() => ministry_look::MOST_FROM_AFAR,
            Self::Tree(Tree::Kapok) => [1_400, 240],
            // No light level shows it.
            Self::Tree(_) => [900, 240],
            Self::Beside(Clutter::Bougainvillea) => [210, 48],
            Self::Beside(_) if self.is_spread_goods() => goods_look::MOST_FROM_AFAR[1],
            Self::Beside(_) => [400, 16],
            // Without most of its leaves, a palm is a post.
            Self::Object(ObjectKind::Palm) => [480, 150],
            Self::Object(ObjectKind::BananaPlant) => [426, 126],
            Self::Object(ObjectKind::LargeTree) => [333, 108],
            Self::Object(ObjectKind::SmallTree) => [130, 72],
            Self::Object(ObjectKind::Bush) => [100, 36],
            Self::Object(ObjectKind::Crop(Crop::Tea)) => [76, 28],
            // This look replaces the whole one on the light levels: see `reach`.
            Self::Building(BuildingKind::Villa, 2..) => [560, 30],
            // The leaves of its gate are small parts.
            Self::Building(BuildingKind::Villa, _) => [240, 30],
            // Its column and its steps are many small parts.
            Self::Building(BuildingKind::Monument, _) => [240, 60],
            Self::Building(BuildingKind::RiderMonument | BuildingKind::DrumMonument, _) => {
                [400, 96]
            }
            // Its posts and its rail tell it from a plain house.
            Self::Building(BuildingKind::Veranda, _) => [240, 30],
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
            // Openwork, posts and rails are small parts, and they are what one knows each of them by.
            Self::Building(
                BuildingKind::RailwayStation
                | BuildingKind::GoodsShed
                | BuildingKind::CoveredMarket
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

    /// From where nobody sees it any more, in metres. Nothing for what the mesh of its part of the town
    /// shows from there on.
    pub(crate) fn last_seen(self, level: Level) -> Option<f32> {
        use ObjectKind::{Branch, Bush, CookingPot, PowerPole, TrafficCone};
        let by_level = |far: [f32; 5]| Some(far[level as usize]);
        match self {
            // A field has hundreds of them.
            Self::Object(ObjectKind::Crop(Crop::Tea)) => {
                by_level([70.0, 90.0, 250.0, 250.0, 250.0])
            }
            // Without its goods, a street of traders looks deserted from here.
            Self::Beside(Clutter::Market(_)) => by_level([50.0, 60.0, 200.0, 200.0, 200.0]),
            Self::Ware(_) if self.is_spread_goods() => by_level([30.0, 40.0, 60.0, 90.0, 120.0]),
            Self::Beside(_) => by_level([40.0, 50.0, 85.0, 130.0, 130.0]),
            Self::Lamp => by_level([110.0, 130.0, 200.0, 380.0, 380.0]),
            // From here, a bush is about 5 pixels high.
            Self::Object(Bush) => by_level([90.0, 110.0, 250.0, 250.0, 250.0]),
            Self::Object(TrafficCone | CookingPot | Branch) => {
                by_level([25.0, 35.0, 130.0, 250.0, 250.0])
            }
            // Its goods have many triangles, and they are as small as a cone.
            Self::Building(BuildingKind::Display, _) => by_level([25.0, 35.0, 130.0, 250.0, 250.0]),
            // The trunk under it shows as far as a building.
            Self::Tree(Tree::Kapok) => None,
            _ if self.is_plant() => Some(250.0),
            Self::Object(PowerPole) => by_level([90.0, 110.0, 180.0, 250.0, 250.0]),
            // Each kind of sign in a view is a draw call, and a full street has many.
            _ if !self.shows_from_afar() => by_level([35.0, 45.0, 120.0, 250.0, 250.0]),
            _ => None,
        }
    }

    /// How far its nearer looks show.
    pub(crate) fn reach(self, level: Level) -> Reach {
        let reach = self.reach_from_afar(level);
        match self.last_seen(level) {
            // No farther look takes over.
            Some(middle) if !self.is_plant() && !self.is_spread_goods() => {
                Reach { middle, ..reach }
            }
            Some(last) => Reach { middle: reach.middle.min(last * 0.8), ..reach },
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
        if self.is_spread_goods() {
            return goods_look::reach(level);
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
                Level::Medium => Reach { whole: 25.0, middle: 110.0 },
                Level::Strong => Reach { whole: 60.0, middle: 250.0 },
                Level::Full => Reach { whole: 120.0, middle: 500.0 },
            };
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
                Level::Least => return Reach { whole: 8.0, middle: 65.0 },
                Level::Light => return Reach { whole: 9.0, middle: 65.0 },
                _ => {}
            }
        }
        if self.is_goods() || matches!(self, Self::Building(BuildingKind::Display, _)) {
            // Its food has up to 30,000 triangles, so its light copy takes over earlier: see
            // `whole_food`.
            return match level {
                Level::Least => Reach { whole: 4.0, middle: 25.0 },
                Level::Light => Reach { whole: 5.0, middle: 35.0 },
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
                Level::Least => return Reach { whole: 0.1, middle: 65.0 },
                Level::Light => return Reach { whole: 0.2, middle: 65.0 },
                _ => {}
            }
        }
        let is_tall = matches!(self, Self::Building(BuildingKind::TwoStorey, _));
        // A roof on many posts has up to 3,000 triangles, and trucks stand beside the stalls and the
        // market. Rows of cars wait at the gate of the station.
        let is_open = matches!(
            self,
            Self::Building(
                BuildingKind::Unfinished
                    | BuildingKind::MarketShed
                    | BuildingKind::Stall
                    | BuildingKind::StationGate,
                _
            )
        );
        let is_stall = matches!(self, Self::Building(BuildingKind::Stall, _));
        let is_pole = matches!(self, Self::Object(ObjectKind::PowerPole | ObjectKind::BrokenLamp));
        match (level, self.is_small()) {
            // Two of them can face each other across a street, with 2,000 triangles each, and two
            // cars with 6,000 each can stand in front.
            (Level::Least, false) if is_open => Reach { whole: 12.0, middle: 65.0 },
            (Level::Light, false) if is_open => Reach { whole: 13.0, middle: 65.0 },
            (Level::Least, false) if is_tall => Reach { whole: 15.0, middle: 65.0 },
            (Level::Light, false) if is_tall => Reach { whole: 16.0, middle: 65.0 },
            (Level::Least, true) => Reach { whole: 8.0, middle: 25.0 },
            // Every packet on the shelves of a shop is a part, so shops are the heaviest of all.
            (Level::Least, false) if self.sells() => Reach { whole: 13.0, middle: 65.0 },
            (Level::Least, false) => Reach { whole: 20.0, middle: 65.0 },
            (Level::Light, true) => Reach { whole: 10.0, middle: 35.0 },
            (Level::Light, false) if self.sells() => Reach { whole: 14.0, middle: 65.0 },
            (Level::Light, false) => Reach { whole: 22.0, middle: 65.0 },
            (Level::Medium, true) if is_pole => Reach { whole: 30.0, middle: 85.0 },
            // Many of them stand close together, with up to 4,500 triangles each.
            (Level::Medium, true) => Reach { whole: 20.0, middle: 85.0 },
            (Level::Medium, false) if is_stall => Reach { whole: 20.0, middle: 130.0 },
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

    /// The middle of each bulb that lights what it sells, in the space of its `parts`, in metres:
    /// up from the ground, and in front of the wall. `lamps.rs` makes the light.
    pub(crate) fn bulbs(self) -> &'static [Vec3] {
        let (kind, edition) = match self {
            Self::Building(kind, edition) => (kind, edition),
            Self::Kiosk => return const { &[Vec3::new(0.0, 1.95, 1.4)] },
            Self::Workshop => return const { &[Vec3::new(0.0, 2.3, 1.4)] },
            Self::Beside(Clutter::Market(pitch)) => return bulb_of(pitch),
            _ => return &[],
        };
        // Each model of a shop has a bulb on a wire here.
        match (kind, edition) {
            // Under the roof of its porch.
            (BuildingKind::PoliceHut, _) => const { &[Vec3::new(0.0, 2.1, 1.3)] },
            (BuildingKind::Shop, 0) => const { &[Vec3::new(-0.75, 2.18, 1.93)] },
            (BuildingKind::Shop, 1) => const { &[Vec3::new(-0.55, 2.02, 2.49)] },
            (BuildingKind::Shop, 2) => const { &[Vec3::new(0.0, 2.2, 2.21)] },
            (BuildingKind::Shop, _) => const { &[Vec3::new(-1.55, 2.2, 1.93)] },
            (BuildingKind::Bar, _) => {
                const { &[Vec3::new(-1.1, 2.2, 1.76), Vec3::new(1.9, 2.08, 2.36)] }
            }
            (BuildingKind::Callbox, _) => const { &[Vec3::new(0.22, 1.86, 0.49)] },
            (BuildingKind::Stall, 0) => const { &[Vec3::new(0.3, 1.86, 0.8)] },
            (BuildingKind::Stall, _) => const { &[Vec3::new(0.3, 1.86, 0.78)] },
            (BuildingKind::Kitchen, _) => const { &[Vec3::new(0.2, 1.9, 1.15)] },
            // On the pole of the parasol, but for the stand of cloth, which has its own.
            (BuildingKind::Goods, 0) => const { &[Vec3::new(-1.2, 1.7, 0.2)] },
            (BuildingKind::Goods, 1) => const { &[Vec3::new(-1.0, 1.86, 0.78)] },
            (BuildingKind::Goods, 2) => const { &[Vec3::new(-1.7, 1.7, 0.1)] },
            (BuildingKind::Goods, 3) => const { &[Vec3::new(-0.6, 1.7, 0.2)] },
            (BuildingKind::Goods, 4) => const { &[Vec3::new(-0.7, 1.7, 0.2)] },
            (BuildingKind::Goods, 5) => const { &[Vec3::new(-1.1, 1.7, 0.2)] },
            (BuildingKind::Goods, _) => const { &[Vec3::new(1.1, 1.7, 0.2)] },
            _ => &[],
        }
    }

    /// The middle of each fire that this place cooks on after dark, in the space of its `parts`.
    pub(crate) fn fires(self) -> Vec<Vec3> {
        let flame = |part: Part| {
            let Part::Model(name, place) = part else { return None };
            // The height of its coals or of its flames, in metres.
            let height = match name {
                "prop-grill" => 0.86,
                "prop-food-soya" => 0.64,
                "prop-food-braise" => 0.32,
                "prop-food-beignet-fire" | "prop-cooking-fire" => 0.12,
                _ => return None,
            };
            Some(place * (Vec3::Y * height))
        };
        self.parts().into_iter().filter_map(flame).collect()
    }

    /// The parasol that a bulb hangs under. Its cloth lets the light through.
    pub(crate) fn lit_cloth(self) -> Option<(Vec3, Part)> {
        let &bulb = self.bulbs().first()?;
        // A parasol further away than its pole has no bulb.
        let is_over_it = |part: &Part| {
            matches!(part, Part::Model(name, place) if name.starts_with("prop-parasol")
                && place.translation.xz().distance(bulb.xz()) < 0.5)
        };
        Some((bulb, self.parts().into_iter().find(is_over_it)?))
    }
}

/// The bulb on the pole of the parasol of this pitch. The small ones get light from their neighbours.
fn bulb_of(pitch: Pitch) -> &'static [Vec3] {
    match pitch {
        Pitch::Vegetables => const { &[Vec3::new(0.35, 1.7, 0.1)] },
        Pitch::Fruit => const { &[Vec3::new(-0.35, 1.7, 0.15)] },
        Pitch::Roots => const { &[Vec3::new(0.75, 1.7, 0.1)] },
        Pitch::Fish => const { &[Vec3::new(-0.85, 1.7, 0.02)] },
        Pitch::Pots => const { &[Vec3::new(-0.15, 1.7, 0.1)] },
        Pitch::Food => const { &[Vec3::new(-0.25, 1.7, 0.1)] },
        Pitch::Sacks | Pitch::Plantains | Pitch::Tomatoes | Pitch::Cane | Pitch::Harvest => &[],
        // They have no parasol.
        Pitch::Leaves | Pitch::Smoked | Pitch::Medicine | Pitch::Orchard => &[],
    }
}
