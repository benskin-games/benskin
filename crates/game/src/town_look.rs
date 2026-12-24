//! Which models each thing of the town is made of, and from how far each of its looks shows.
//! `assets/models/SOURCES.txt` says where the models come from.

use std::f32::consts::{FRAC_PI_2, PI};

use benskin_sim::{
    map::{BuildingKind, ObjectKind, VehicleKind},
    quality::Level,
};
use bevy::prelude::*;

use crate::{
    lamps, parts,
    view::{CHARCOAL, RIPE_PLANTAIN},
};

/// Everything that may stand in the town. The number tells apart those of one kind.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Look {
    /// A building, or goods as large as a box.
    Building(BuildingKind, u8),
    /// A tree, a pole or a sign.
    Object(ObjectKind),
    /// A vehicle that stands beside the road.
    Vehicle(VehicleKind),
    /// A street lamp, without its light.
    Lamp,
    /// Where the driver deposits money.
    Kiosk,
    /// Where the driver repairs the bike.
    Workshop,
}

/// Something that a look is made of.
pub(crate) enum Part {
    /// A model by its file name, without `.glb`.
    Model(&'static str, Transform),
    /// A plain box: its middle, its size and its colour.
    Plain(Vec3, Vec3, Color),
}

fn model(name: &'static str) -> Part {
    Part::Model(name, Transform::IDENTITY)
}

/// A model that stands at `x`, `z`, turned by an angle in radians.
fn at(name: &'static str, x: f32, z: f32, turn: f32) -> Part {
    let place = Transform::from_xyz(x, 0.0, z).with_rotation(Quat::from_rotation_y(turn));
    Part::Model(name, place)
}

/// A table with a chair on two sides.
fn table(x: f32, chair: &'static str) -> [Part; 3] {
    [
        at("prop-plastic-table", x, 0.0, 0.0),
        at(chair, x - 0.68, 0.1, FRAC_PI_2),
        at(chair, x + 0.68, -0.1, -FRAC_PI_2),
    ]
}

/// A house behind two pieces of this wall, with a gate between them.
fn behind_a_wall(house: &'static str, wall: &'static str) -> Vec<Part> {
    vec![
        at(house, 0.0, -1.1, 0.0),
        at(wall, -4.3, 5.9, 0.0),
        at("building-gate", 0.0, 5.9, 0.0),
        at(wall, 4.3, 5.9, 0.0),
    ]
}

/// The same, with the booth of a guard beside the gate. It takes half of one piece of the wall.
fn behind_a_guard(house: &'static str, wall: &'static str) -> Vec<Part> {
    let mut parts = behind_a_wall(house, wall);
    let half = Transform::from_xyz(5.26, 0.0, 5.9).with_scale(Vec3::new(0.54, 1.0, 1.0));
    parts[3] = Part::Model(wall, half);
    parts.push(at("building-guard-booth", 3.22, 5.2, 0.0));
    parts
}

/// From how far each look shows, in metres.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Reach {
    /// Up to here, the whole model.
    pub(crate) whole: f32,
    /// Up to here, its main parts. Farther away, only the largest ones.
    pub(crate) middle: f32,
}

impl Look {
    /// Its door: how far it is to the right of the middle of the front, and how far behind the front
    /// nobody sees a person any more, in metres. `None` when nobody can go inside.
    pub(crate) fn door(self) -> Option<(f32, f32)> {
        let Self::Building(kind, edition) = self else { return None };
        // Behind the veranda.
        let deep = 2.5;
        match (kind, edition) {
            (BuildingKind::House, 0) => Some((0.6, deep)),
            (BuildingKind::House, 1) => Some((-0.4, deep)),
            (BuildingKind::House, 2) => Some((0.0, deep)),
            (BuildingKind::House, 3) => Some((-1.65, deep)),
            (BuildingKind::House, _) => Some((-1.95, deep)),
            // Through the gate and the yard, into the house.
            (BuildingKind::Villa, _) => Some((0.0, 6.5)),
            (BuildingKind::Shop, 0) => Some((1.8, deep)),
            (BuildingKind::Shop, 1) => Some((1.4, deep)),
            (BuildingKind::Shop, 3) => Some((-1.0, 3.2)),
            (BuildingKind::Bar, _) => Some((0.35, 4.2)),
            (BuildingKind::TwoStorey, 0) => Some((1.0, deep)),
            (BuildingKind::TwoStorey, 1) => Some((-0.85, deep)),
            (BuildingKind::TwoStorey, _) => Some((-1.6, deep)),
            (BuildingKind::TallBuilding, _) => Some((0.0, deep)),
            // Nobody has measured the doors of the bank and the wide buildings yet.
            (
                BuildingKind::Shop
                | BuildingKind::Callbox
                | BuildingKind::Stall
                | BuildingKind::Bank
                | BuildingKind::Rooms
                | BuildingKind::TradingHouse
                | BuildingKind::GlassOffice
                | BuildingKind::Scrapyard
                | BuildingKind::Kitchen
                | BuildingKind::Unfinished
                | BuildingKind::Goods
                | BuildingKind::Terrace
                | BuildingKind::Display
                | BuildingKind::PoliceHut,
                _,
            ) => None,
        }
    }

    /// How many looks each kind of building has.
    fn editions(kind: BuildingKind) -> u8 {
        match kind {
            BuildingKind::House => 5,
            BuildingKind::Goods | BuildingKind::Shop => 4,
            BuildingKind::Villa => 4,
            BuildingKind::TwoStorey | BuildingKind::Unfinished => 3,
            BuildingKind::Rooms | BuildingKind::TradingHouse => 2,
            BuildingKind::Terrace | BuildingKind::Display | BuildingKind::Stall => 2,
            _ => 1,
        }
    }

    /// The look of this building.
    #[must_use]
    pub fn of(kind: BuildingKind, edition: u8) -> Self {
        Self::Building(kind, edition % Self::editions(kind))
    }

    /// Every look.
    pub fn all() -> impl Iterator<Item = Self> {
        let buildings = BuildingKind::ALL
            .into_iter()
            .flat_map(|kind| (0..Self::editions(kind)).map(move |it| Self::Building(kind, it)));
        buildings
            .chain(ObjectKind::ALL.map(Self::Object))
            .chain(VehicleKind::ALL.map(Self::Vehicle))
            .chain([Self::Lamp, Self::Kiosk, Self::Workshop])
    }

    /// Its size along `x`, up and along `z`. It shows as a plain box of this size when a model is
    /// missing.
    pub(crate) fn size(self) -> Vec3 {
        match self {
            Self::Building(kind, _) => {
                let (width, depth, height) = kind.size();
                Vec3::new(width, height, depth)
            }
            Self::Object(kind) => {
                kind.trunk().map_or(Vec3::ONE, |(half, height)| Vec3::new(2.0 * half, height, 0.3))
            }
            Self::Vehicle(kind) => {
                let (length, width, height) = kind.size();
                Vec3::new(width, height, length)
            }
            Self::Lamp => lamps::POLE,
            Self::Kiosk => crate::purse::KIOSK_SIZE,
            Self::Workshop => parts::WORKSHOP_SIZE,
        }
    }

    /// The size of the box that it fills on a stage: a tree is much wider than its trunk.
    #[must_use]
    pub fn stands_on(self) -> Vec3 {
        let size = self.size();
        if self.is_plant() { size.max(Vec3::new(size.y * 0.7, 1.2, size.y * 0.7)) } else { size }
    }

    /// Where the middle of its ground is, seen from its origin.
    #[must_use]
    pub fn middle_of_its_box(self) -> Vec3 {
        match self {
            Self::Kiosk | Self::Workshop => Vec3::NEG_Y * self.size().y / 2.0,
            _ => Vec3::ZERO,
        }
    }

    /// Whether it is goods, a tree, a pole or a sign: `town.rs` lets them appear later.
    pub(crate) fn is_small(self) -> bool {
        self.size().y < 2.0 || matches!(self, Self::Object(_))
    }

    /// Whether it is a place where people buy, with its goods.
    fn sells(self) -> bool {
        use BuildingKind::{Bar, Callbox, Kitchen, Shop, Stall};
        matches!(self, Self::Building(Shop | Bar | Callbox | Kitchen | Stall, _))
    }

    /// Whether it grows. From far, plants show one by one: they have too many triangles to be seen
    /// together with the houses behind the player.
    pub fn is_plant(self) -> bool {
        use ObjectKind::{BananaPlant, Bush, LargeTree, Palm, SmallTree};
        matches!(self, Self::Object(LargeTree | SmallTree | Palm | BananaPlant | Bush))
    }

    /// The files of its model when a texture gives its colours, as for a vehicle: the whole one, and
    /// a light copy that shows the same texture.
    pub(crate) fn textured(self) -> Option<[&'static str; 2]> {
        let Self::Vehicle(kind) = self else { return None };
        Some(match kind {
            VehicleKind::Taxi => ["prop-taxi", "prop-taxi-light"],
            VehicleKind::Car => ["prop-car", "prop-car-light"],
            VehicleKind::Suv => ["prop-suv", "prop-suv-light"],
            VehicleKind::Minibus => ["prop-minibus", "prop-minibus-light"],
            VehicleKind::Truck => ["prop-truck", "prop-truck-light"],
        })
    }

    /// The boxes that stand in for its largest parts from far: their middles, their sizes, and
    /// their colours when they have not that of the model. A frame that a rider sees through needs
    /// them, for its floors would float without posts. So does a vehicle, whose body is one part.
    pub(crate) fn frame(self) -> Vec<(Vec3, Vec3, Option<Color>)> {
        match self {
            Self::Building(BuildingKind::Unfinished, 0) => {
                unfinished().into_iter().map(|(at, size)| (at, size, None)).collect()
            }
            Self::Vehicle(kind) => vehicle(kind),
            _ => Vec::new(),
        }
    }
    /// Whether anybody would miss it from far. The goods in front of a shop are too small, and the
    /// bent post of a lamp is too thin.
    pub(crate) fn shows_from_afar(self) -> bool {
        !matches!(
            self,
            Self::Building(BuildingKind::Display, _)
                | Self::Lamp
                | Self::Object(ObjectKind::BrokenLamp)
        )
    }

    /// The most triangles that it takes from some way off, and from far.
    pub(crate) fn most_from_afar(self) -> [usize; 2] {
        match self {
            // Without most of its leaves, a palm is a post.
            Self::Object(ObjectKind::Palm) => [320, 100],
            Self::Object(ObjectKind::BananaPlant) => [284, 84],
            Self::Object(ObjectKind::LargeTree) => [222, 72],
            Self::Object(ObjectKind::SmallTree) => [86, 48],
            Self::Object(ObjectKind::Bush) => [60, 24],
            // This look replaces the whole one on the light levels: see `reach`.
            Self::Building(BuildingKind::Villa, 2..) => [560, 30],
            // The leaves of its gate are small parts.
            Self::Building(BuildingKind::Villa, _) => [240, 30],
            // A wall without windows does not look like flats.
            Self::Building(BuildingKind::TallBuilding, _) => [360, 20],
            Self::Building(BuildingKind::Unfinished, 0) => [300, 108],
            Self::Building(BuildingKind::Unfinished, _) => [250, 30],
            // Without its balcony and its doors, it is a plain block.
            Self::Building(BuildingKind::TwoStorey, 1..) => [200, 30],
            Self::Building(BuildingKind::Goods, _) => [300, 16],
            // Its board, its open front and its roof tell a shop from a house.
            Self::Building(BuildingKind::Shop | BuildingKind::Bar, _) => [150, 18],
            Self::Building(BuildingKind::Callbox | BuildingKind::Stall, _) => [110, 16],
            Self::Building(..) if self.is_small() => [220, 16],
            Self::Object(_) => [120, 16],
            Self::Vehicle(VehicleKind::Truck) => [800, 30],
            Self::Vehicle(_) => [500, 20],
            _ => [120, 18],
        }
    }

    /// From where nobody sees it any more, in metres, when that is nearer than where it goes away.
    pub(crate) fn last_seen(self, level: Level) -> Option<f32> {
        // From here, a bush is about 5 pixels high.
        match (self, level) {
            (Self::Object(ObjectKind::Bush), Level::Least) => Some(90.0),
            (Self::Object(ObjectKind::Bush), Level::Light) => Some(110.0),
            _ => None,
        }
    }

    pub(crate) fn reach(self, level: Level) -> Reach {
        if matches!(self, Self::Vehicle(_)) {
            // The light copy keeps the texture, so a light level never needs more.
            return match level {
                Level::Least => Reach { whole: 0.1, middle: 30.0 },
                Level::Light => Reach { whole: 0.2, middle: 40.0 },
                Level::Medium => Reach { whole: 25.0, middle: 110.0 },
                Level::Strong => Reach { whole: 60.0, middle: 250.0 },
                Level::Full => Reach { whole: 120.0, middle: 500.0 },
            };
        }
        if matches!(self, Self::Building(BuildingKind::Villa, 2..)) {
            // Its barbed wire alone has 1,800 triangles: too many beside the road for a light level.
            match level {
                Level::Least => return Reach { whole: 8.0, middle: 65.0 },
                Level::Light => return Reach { whole: 9.0, middle: 78.0 },
                _ => {}
            }
        }
        let is_tall = matches!(self, Self::Building(BuildingKind::TwoStorey, _));
        match (level, self.is_small()) {
            // Two of them can face each other across a street, with 2,000 triangles each.
            (Level::Least, false) if is_tall => Reach { whole: 11.0, middle: 65.0 },
            (Level::Light, false) if is_tall => Reach { whole: 12.0, middle: 78.0 },
            (Level::Least, true) => Reach { whole: 4.0, middle: 25.0 },
            // Every packet on the shelves of a shop is a part, so shops are the heaviest of all.
            (Level::Least, false) if self.sells() => Reach { whole: 9.0, middle: 65.0 },
            (Level::Least, false) => Reach { whole: 14.0, middle: 65.0 },
            (Level::Light, true) => Reach { whole: 5.0, middle: 35.0 },
            (Level::Light, false) if self.sells() => Reach { whole: 11.0, middle: 78.0 },
            (Level::Light, false) => Reach { whole: 15.0, middle: 78.0 },
            (Level::Medium, true) => Reach { whole: 40.0, middle: 110.0 },
            (Level::Medium, false) => Reach { whole: 60.0, middle: 180.0 },
            (Level::Strong, true) => Reach { whole: 80.0, middle: 250.0 },
            (Level::Strong, false) => Reach { whole: 140.0, middle: 440.0 },
            (Level::Full, true) => Reach { whole: 160.0, middle: 500.0 },
            (Level::Full, false) => Reach { whole: 280.0, middle: 880.0 },
        }
    }

    /// The middle of each bulb that lights what it sells, in the space of its `parts`, in metres:
    /// up from the ground, and in front of the wall. `lamps.rs` makes the light.
    pub(crate) fn bulbs(self) -> &'static [Vec3] {
        let (kind, edition) = match self {
            Self::Building(kind, edition) => (kind, edition),
            Self::Kiosk => return const { &[Vec3::new(0.0, 1.95, 1.4)] },
            Self::Workshop => return const { &[Vec3::new(0.0, 2.3, 1.4)] },
            _ => return &[],
        };
        // Each model of a shop has a bulb on a wire here.
        match (kind, edition) {
            (BuildingKind::PoliceHut, _) => const { &[Vec3::new(0.0, 1.95, 1.4)] },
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
            (BuildingKind::Goods, _) => const { &[Vec3::new(-0.6, 1.7, 0.2)] },
            _ => &[],
        }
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

    /// What it is made of. Its front looks towards `+z`.
    pub(crate) fn parts(self) -> Vec<Part> {
        match self {
            Self::Building(kind, edition) => building(kind, edition),
            Self::Object(kind) => object(kind),
            // `textured` names its model.
            Self::Vehicle(_) => Vec::new(),
            Self::Lamp => vec![Part::Model("prop-street-lamp", lamps::MODEL_PLACE)],
            Self::Kiosk => vec![
                model("building-kiosk"),
                Part::Plain(Vec3::new(0.0, 2.72, 0.9), Vec3::new(2.5, 0.62, 0.1), CHARCOAL),
                Part::Plain(Vec3::new(0.0, 2.72, 0.93), Vec3::new(2.3, 0.44, 0.1), RIPE_PLANTAIN),
            ],
            Self::Workshop => vec![
                model("building-kitchen"),
                at("prop-tyre-pile", 2.6, 1.0, FRAC_PI_2),
                at("prop-jerrycan", -1.6, 2.1, 0.4),
                Part::Plain(Vec3::new(0.0, 3.0, 1.2), Vec3::new(2.2, 0.6, 0.1), RIPE_PLANTAIN),
            ],
        }
    }
}

fn unfinished() -> Vec<(Vec3, Vec3)> {
    // They lie inside the parts of the model, at the same places.
    let floors = [3.3, 6.5, 9.7].map(|y| (Vec3::new(0.0, y, 0.0), Vec3::new(10.9, 0.18, 8.8)));
    let posts = [(-4.8, 3.65), (-4.8, -3.95), (4.8, 3.65), (4.8, -3.95)]
        .map(|(x, z)| (Vec3::new(x, 4.9, z), Vec3::new(0.3, 9.6, 0.3)));
    let walls = (Vec3::new(0.0, 1.6, -3.82), Vec3::new(9.1, 2.7, 0.1));
    let tank = (Vec3::new(-0.7, 11.0, -2.35), Vec3::new(3.3, 2.3, 2.3));
    floors.into_iter().chain(posts).chain([walls, tank]).collect()
}

/// The body of a vehicle and its cabin, or its load. They lie inside the parts of the model.
fn vehicle(kind: VehicleKind) -> Vec<(Vec3, Vec3, Option<Color>)> {
    const YELLOW: Color = Color::srgb_u8(0xe9, 0xae, 0x1e);
    const GREY: Color = Color::srgb_u8(0x8d, 0x90, 0x88);
    const BLACK: Color = Color::srgb_u8(0x2b, 0x2d, 0x33);
    const PALE: Color = Color::srgb_u8(0xd8, 0xcd, 0xb6);
    const BEIGE: Color = Color::srgb_u8(0x8f, 0x84, 0x70);
    const COVER: Color = Color::srgb_u8(0x7e, 0x85, 0x78);
    const GLASS: Color = Color::srgb_u8(0x45, 0x55, 0x60);
    // From its rear to its front, half its width, and from its lowest to its highest point.
    let part = |(rear, front): (f32, f32), half: f32, (low, high): (f32, f32), color| {
        let middle = Vec3::new(0.0, low.midpoint(high), rear.midpoint(front));
        (middle, Vec3::new(2.0 * half, high - low, front - rear), Some(color))
    };
    match kind {
        VehicleKind::Taxi => vec![
            part((-1.95, 1.8), 0.66, (0.28, 0.67), YELLOW),
            part((-1.15, 0.3), 0.52, (0.67, 1.1), GLASS),
        ],
        VehicleKind::Car => vec![
            part((-1.95, 1.8), 0.7, (0.28, 0.76), GREY),
            part((-1.15, 0.3), 0.55, (0.76, 1.18), GLASS),
        ],
        VehicleKind::Suv => vec![
            part((-1.95, 1.9), 0.75, (0.35, 1.03), BLACK),
            part((-1.9, 0.5), 0.64, (1.03, 1.44), GLASS),
        ],
        VehicleKind::Minibus => vec![
            part((-2.1, 1.95), 0.85, (0.42, 1.25), PALE),
            part((-2.05, 1.4), 0.75, (1.25, 1.88), PALE),
        ],
        VehicleKind::Truck => vec![
            part((-3.2, 2.9), 0.44, (0.65, 1.15), BEIGE),
            part((0.9, 1.6), 0.82, (0.8, 2.25), BEIGE),
            part((-3.3, 0.45), 1.05, (1.15, 2.76), COVER),
        ],
    }
}

fn building(kind: BuildingKind, edition: u8) -> Vec<Part> {
    match (kind, edition) {
        (BuildingKind::House, 0) => vec![model("building-tin-house")],
        (BuildingKind::House, 1) => vec![model("building-plank-house")],
        (BuildingKind::House, 2) => vec![model("building-plank-house-2")],
        (BuildingKind::House, 3) => vec![model("building-earth-brick-house")],
        (BuildingKind::House, _) => vec![model("building-earth-brick-house-2")],
        (BuildingKind::Villa, 0) => behind_a_wall("building-villa", "building-wall"),
        (BuildingKind::Villa, 1) => behind_a_wall("building-brick-hipped-house", "building-wall"),
        (BuildingKind::Villa, 2) => {
            behind_a_wall("building-brick-hipped-house-2", "building-barbed-wall")
        }
        (BuildingKind::Villa, _) => behind_a_guard("building-villa", "building-barbed-wall"),
        (BuildingKind::Kitchen, _) => vec![model("building-eatery")],
        // The fronts of all four stand at the same distance from the road.
        (BuildingKind::Shop, 0) => vec![model("building-shop")],
        (BuildingKind::Shop, 1) => vec![at("building-shop-planks", 0.0, 0.65, 0.0)],
        (BuildingKind::Shop, 2) => vec![at("building-shop-container", 0.0, 1.14, 0.0)],
        (BuildingKind::Shop, _) => vec![at("building-shop-row", 0.0, 0.2, 0.0)],
        (BuildingKind::Bar, _) => vec![model("building-bar")],
        (BuildingKind::Callbox, _) => vec![model("building-callbox")],
        (BuildingKind::Stall, 0) => vec![model("building-stall-food")],
        (BuildingKind::Stall, _) => vec![model("building-stall-cloth")],
        (BuildingKind::Bank, _) => vec![model("building-bank")],
        (BuildingKind::TwoStorey, 0) => vec![model("building-two-storey")],
        (BuildingKind::TwoStorey, 1) => vec![model("building-balcony-house")],
        (BuildingKind::TwoStorey, _) => vec![model("building-balcony-house-2")],
        (BuildingKind::TallBuilding, _) => vec![model("building-flats")],
        (BuildingKind::Unfinished, 0) => vec![model("building-unfinished")],
        // People live on its ground floor.
        (BuildingKind::Unfinished, 1) => vec![model("building-half-finished-home")],
        (BuildingKind::Unfinished, _) => vec![model("building-half-finished-home-2")],
        (BuildingKind::Rooms, 0) => vec![model("building-room-row")],
        (BuildingKind::Rooms, _) => vec![model("building-room-row-2")],
        (BuildingKind::TradingHouse, 0) => vec![model("building-merchant-house")],
        (BuildingKind::TradingHouse, _) => vec![model("building-merchant-house-2")],
        (BuildingKind::GlassOffice, _) => vec![model("building-glass-office")],
        (BuildingKind::Scrapyard, _) => vec![model("building-scrapyard")],
        (BuildingKind::PoliceHut, _) => vec![
            model("building-kiosk"),
            Part::Plain(Vec3::new(0.0, 2.72, 0.9), Vec3::new(2.5, 0.5, 0.1), POLICE_BLUE),
        ],
        (BuildingKind::Terrace, 0) => {
            let mut parts = vec![
                at("prop-parasol-red", -1.95, 0.0, 0.0),
                at("prop-bottle-crates", 2.1, -0.3, 0.0),
            ];
            parts.extend(table(-1.95, "prop-chair-red"));
            parts.extend(table(0.25, "prop-chair-red"));
            parts
        }
        (BuildingKind::Terrace, _) => {
            let mut parts =
                vec![at("prop-parasol-green", 1.95, 0.0, 0.0), at("prop-grill", -2.2, 0.1, 0.0)];
            parts.extend(table(1.95, "prop-chair-blue"));
            parts.extend(table(-0.25, "prop-chair-white"));
            parts
        }
        (BuildingKind::Display, 0) => vec![
            at("prop-tomato-table", -1.25, 0.0, 0.0),
            at("prop-basket", -0.2, 0.0, 0.0),
            at("prop-jerrycan", 1.2, 0.0, 0.2),
            at("prop-jerrycan", 1.6, 0.1, -0.3),
        ],
        (BuildingKind::Display, _) => vec![
            at("prop-bottle-crates", -1.3, 0.0, 0.0),
            at("prop-jerrycan", -0.3, 0.0, 0.3),
            at("prop-fruit-crate", 1.0, 0.0, 0.0),
            at("prop-basket", 1.7, 0.1, 1.0),
        ],
        (BuildingKind::Goods, 0) => vec![
            at("prop-tomato-table", -2.0, 0.0, 0.0),
            at("prop-tomato-table", -0.45, 0.0, PI),
            at("prop-parasol-yellow", -1.2, -0.1, 0.0),
            at("prop-fruit-crate", 0.8, 0.2, 0.0),
            at("prop-basket", 1.6, 0.1, 0.0),
            at("prop-basket", 2.3, -0.1, 0.7),
        ],
        (BuildingKind::Goods, 1) => vec![
            at("building-stall-cloth", -1.3, 0.0, 0.0),
            at("prop-tomato-table", 1.5, 0.1, 0.0),
            at("prop-parasol-blue", 1.6, -0.1, 0.0),
            at("prop-basket", 2.6, 0.1, 0.0),
        ],
        (BuildingKind::Goods, 2) => vec![
            at("prop-fruit-crate", -2.4, 0.3, 0.0),
            at("prop-fruit-crate", -1.7, 0.3, 0.1),
            at("prop-parasol-green", -1.7, -0.2, 0.0),
            at("prop-basket", -0.6, 0.2, 0.0),
            at("prop-plastic-table", 0.7, 0.0, 0.0),
            at("prop-chair-white", 0.8, -0.55, PI),
            at("prop-jerrycan", 1.9, 0.2, 0.4),
        ],
        (BuildingKind::Goods, _) => vec![
            at("prop-grill", -1.9, 0.0, 0.0),
            at("prop-parasol-red", -0.6, -0.1, 0.0),
            at("prop-plastic-table", -0.6, 0.0, 0.0),
            at("prop-chair-blue", 0.2, 0.1, -FRAC_PI_2),
            at("prop-tomato-table", 1.9, 0.1, 0.0),
        ],
    }
}

// The colour of the police hut.
const POLICE_BLUE: Color = Color::srgb_u8(0x2e, 0x4a, 0x7d);

fn object(kind: ObjectKind) -> Vec<Part> {
    vec![model(match kind {
        ObjectKind::LargeTree => "prop-tree-large",
        ObjectKind::SmallTree => "prop-tree-small",
        ObjectKind::Palm => "prop-palm",
        ObjectKind::BananaPlant => "prop-banana-plant",
        ObjectKind::Bush => "prop-bush",
        ObjectKind::PowerPole => "prop-power-pole",
        ObjectKind::BrokenLamp => "prop-street-lamp-broken",
        ObjectKind::Billboard => "prop-billboard",
    })]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_higher_level_shows_whole_models_from_further() {
        for look in Look::all() {
            for pair in Level::ALL.windows(2) {
                let (under, over) = (look.reach(pair[0]), look.reach(pair[1]));
                assert!(under.whole < over.whole && under.middle < over.middle, "{look:?}");
                assert!(under.whole < under.middle);
            }
        }
    }

    #[test]
    fn any_number_gives_a_look_that_exists() {
        let all: Vec<_> = Look::all().collect();
        for kind in BuildingKind::ALL {
            assert!((0..=u8::MAX).all(|number| all.contains(&Look::of(kind, number))));
        }
    }
}
