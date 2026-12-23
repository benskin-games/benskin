//! Which models each thing of the town is made of, and from how far each of its looks shows.
//! `assets/models/SOURCES.txt` says where the models come from.

use std::f32::consts::{FRAC_PI_2, PI};

use benskin_sim::{
    map::{BuildingKind, ObjectKind},
    quality::Quality,
};
use bevy::prelude::*;

use crate::{
    lamps, parts,
    view::{CHARCOAL, CREAM, RIPE_PLANTAIN},
};

/// Everything that may stand in the town. The number tells apart those of one kind.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Look {
    /// A building, or goods as large as a box.
    Building(BuildingKind, u8),
    /// A tree, a pole or a sign.
    Object(ObjectKind),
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

/// From how far each look shows, in metres.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Reach {
    /// Up to here, the whole model.
    pub(crate) whole: f32,
    /// Up to here, its main parts. Farther away, only the largest ones.
    pub(crate) middle: f32,
}

impl Look {
    /// How many looks each kind of building has.
    fn editions(kind: BuildingKind) -> u8 {
        match kind {
            BuildingKind::Goods => 4,
            BuildingKind::Terrace | BuildingKind::Display => 2,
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
        buildings.chain(ObjectKind::ALL.map(Self::Object)).chain([
            Self::Lamp,
            Self::Kiosk,
            Self::Workshop,
        ])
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
            Self::Lamp => lamps::POLE,
            Self::Kiosk => crate::purse::KIOSK_SIZE,
            Self::Workshop => parts::WORKSHOP_SIZE,
        }
    }

    /// Whether it is goods, a tree, a pole or a sign: `town.rs` lets them appear later.
    pub(crate) fn is_small(self) -> bool {
        self.size().y < 2.0 || matches!(self, Self::Object(_))
    }

    /// Whether it grows. From far, plants show one by one: they have too many triangles to be seen
    /// together with the houses behind the player.
    pub(crate) fn is_plant(self) -> bool {
        use ObjectKind::{BananaPlant, Bush, LargeTree, Palm, SmallTree};
        matches!(self, Self::Object(LargeTree | SmallTree | Palm | BananaPlant | Bush))
    }

    /// Whether anybody would miss it from far. The goods in front of a shop are too small.
    pub(crate) fn shows_from_afar(self) -> bool {
        !matches!(self, Self::Building(BuildingKind::Display, _))
    }

    /// The most triangles that it takes from some way off, and from far.
    pub(crate) fn most_from_afar(self) -> [usize; 2] {
        match self {
            // Without most of its leaves, a palm is a post.
            Self::Object(ObjectKind::Palm) => [320, 176],
            Self::Object(ObjectKind::BananaPlant) => [284, 180],
            Self::Object(ObjectKind::LargeTree) => [222, 144],
            Self::Object(ObjectKind::SmallTree) => [86, 86],
            // The leaves of its gate are small parts.
            Self::Building(BuildingKind::Villa, _) => [240, 60],
            // A wall without windows does not look like flats.
            Self::Building(BuildingKind::TallBuilding, _) => [480, 40],
            // Its floors would float without their posts.
            Self::Building(BuildingKind::Unfinished, _) => [400, 180],
            Self::Building(BuildingKind::Goods, _) => [420, 48],
            Self::Building(..) if self.is_small() => [300, 48],
            _ => [132, 40],
        }
    }

    pub(crate) fn reach(self, tier: Quality) -> Reach {
        match (tier, self.is_small()) {
            (Quality::Low, true) => Reach { whole: 5.0, middle: 35.0 },
            (Quality::Low, false) => Reach { whole: 30.0, middle: 90.0 },
            (Quality::Medium, true) => Reach { whole: 40.0, middle: 110.0 },
            (Quality::Medium, false) => Reach { whole: 60.0, middle: 180.0 },
            (Quality::High, true) => Reach { whole: 80.0, middle: 250.0 },
            (Quality::High, false) => Reach { whole: 140.0, middle: 440.0 },
        }
    }

    /// What it is made of. Its front looks towards `+z`.
    pub(crate) fn parts(self) -> Vec<Part> {
        match self {
            Self::Building(kind, edition) => building(kind, edition),
            Self::Object(kind) => object(kind),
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

fn building(kind: BuildingKind, edition: u8) -> Vec<Part> {
    match (kind, edition) {
        (BuildingKind::House, _) => vec![model("building-tin-house")],
        (BuildingKind::Villa, _) => vec![
            at("building-villa", 0.0, -1.1, 0.0),
            at("building-wall", -4.3, 5.9, 0.0),
            at("building-gate", 0.0, 5.9, 0.0),
            at("building-wall", 4.3, 5.9, 0.0),
        ],
        (BuildingKind::Kitchen, _) => vec![model("building-kitchen")],
        (BuildingKind::Shop, _) => vec![model("building-shop")],
        (BuildingKind::Bar, _) => vec![model("building-bar")],
        // No bank has a model yet: a house of two floors with a dark sign across its front.
        (BuildingKind::Bank, _) => vec![
            model("building-two-storey"),
            Part::Plain(Vec3::new(0.0, 5.75, 3.35), Vec3::new(7.4, 0.8, 0.2), CHARCOAL),
            Part::Plain(Vec3::new(0.0, 5.75, 3.42), Vec3::new(7.0, 0.5, 0.2), CREAM),
        ],
        (BuildingKind::TwoStorey, _) => vec![model("building-two-storey")],
        (BuildingKind::TallBuilding, _) => vec![model("building-flats")],
        (BuildingKind::Unfinished, _) => vec![model("building-unfinished")],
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
            at("prop-fruit-crate", -1.6, 0.0, 0.0),
            at("prop-fruit-crate", -0.95, 0.05, 0.1),
            at("prop-basket", -0.2, 0.0, 0.0),
            at("prop-jerrycan", 1.2, 0.0, 0.2),
            at("prop-jerrycan", 1.6, 0.1, -0.3),
        ],
        (BuildingKind::Display, _) => vec![
            at("prop-bottle-crates", -1.2, 0.0, 0.0),
            at("prop-jerrycan", 0.0, 0.0, 0.3),
            at("prop-basket", 1.0, 0.0, 0.0),
            at("prop-basket", 1.6, 0.1, 1.0),
        ],
        (BuildingKind::Goods, 0) => vec![
            at("prop-food-stall", -1.8, 0.0, 0.0),
            at("prop-parasol-yellow", -1.8, 0.0, 0.0),
            at("prop-fruit-crate", 0.2, 0.3, 0.0),
            at("prop-basket", 1.1, 0.2, 0.0),
            at("prop-basket", 1.9, -0.2, 0.7),
        ],
        (BuildingKind::Goods, 1) => vec![
            at("prop-cloth-stall", -1.9, 0.0, 0.0),
            at("prop-cloth-stall", 0.4, 0.0, 0.0),
            at("prop-parasol-blue", -0.7, -0.1, 0.0),
            at("prop-basket", 2.2, 0.1, 0.0),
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
            at("prop-cloth-stall", 1.9, 0.0, 0.0),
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
    fn a_better_tier_shows_whole_models_from_further() {
        for look in Look::all() {
            for pair in Quality::ALL.windows(2) {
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
