//! The buildings that have a detailed model for strong computers. `benskin-assets` builds them from
//! shapes: see "The buildings built from shapes" in its `docs/reference/recipes.md`.

use bevy::prelude::Transform;

use super::{Look, Part, Reach, Worn};
use benskin_sim::{map::BuildingKind, quality::Level};

/// Each plain model with a detailed one, that one, and its light copy, which wears the same picture.
const DETAILED: [[&str; 3]; 57] = [
    ["building-shop", "building-shop-fine", "building-shop-fine-light"],
    ["building-shop-planks", "building-shop-planks-fine", "building-shop-planks-fine-light"],
    [
        "building-shop-container",
        "building-shop-container-fine",
        "building-shop-container-fine-light",
    ],
    ["building-shop-row", "building-shop-row-fine", "building-shop-row-fine-light"],
    ["building-eatery", "building-eatery-fine", "building-eatery-fine-light"],
    ["building-bar", "building-bar-fine", "building-bar-fine-light"],
    ["building-stall-food", "building-stall-food-fine", "building-stall-food-fine-light"],
    ["building-stall-cloth", "building-stall-cloth-fine", "building-stall-cloth-fine-light"],
    ["building-callbox", "building-callbox-fine", "building-callbox-fine-light"],
    ["building-veranda", "building-veranda-fine", "building-veranda-fine-light"],
    ["building-tin-house", "building-tin-house-fine", "building-tin-house-fine-light"],
    ["building-two-storey", "building-two-storey-fine", "building-two-storey-fine-light"],
    ["building-balcony-house", "building-balcony-house-fine", "building-balcony-house-fine-light"],
    [
        "building-balcony-house-2",
        "building-balcony-house-2-fine",
        "building-balcony-house-2-fine-light",
    ],
    ["building-plank-house", "building-plank-house-fine", "building-plank-house-fine-light"],
    ["building-plank-house-2", "building-plank-house-2-fine", "building-plank-house-2-fine-light"],
    [
        "building-earth-brick-house",
        "building-earth-brick-house-fine",
        "building-earth-brick-house-fine-light",
    ],
    [
        "building-earth-brick-house-2",
        "building-earth-brick-house-2-fine",
        "building-earth-brick-house-2-fine-light",
    ],
    ["building-bank", "building-bank-fine", "building-bank-fine-light"],
    ["building-glass-office", "building-glass-office-fine", "building-glass-office-fine-light"],
    ["building-water-tower", "building-water-tower-fine", "building-water-tower-fine-light"],
    ["building-station-gate", "building-station-gate-fine", "building-station-gate-fine-light"],
    ["building-market-hall", "building-market-hall-fine", "building-market-hall-fine-light"],
    [
        "building-merchant-house",
        "building-merchant-house-fine",
        "building-merchant-house-fine-light",
    ],
    [
        "building-merchant-house-2",
        "building-merchant-house-2-fine",
        "building-merchant-house-2-fine-light",
    ],
    ["building-chief-hall", "building-chief-hall-fine", "building-chief-hall-fine-light"],
    ["building-stilt-house", "building-stilt-house-fine", "building-stilt-house-fine-light"],
    ["building-stilt-house-2", "building-stilt-house-2-fine", "building-stilt-house-2-fine-light"],
    ["building-monument", "building-monument-fine", "building-monument-fine-light"],
    ["building-hill-mast", "building-hill-mast-fine", "building-hill-mast-fine-light"],
    ["building-power-station", "building-power-station-fine", "building-power-station-fine-light"],
    ["building-fuel-tanks", "building-fuel-tanks-fine", "building-fuel-tanks-fine-light"],
    [
        "building-transformer-yard",
        "building-transformer-yard-fine",
        "building-transformer-yard-fine-light",
    ],
    ["building-warehouse", "building-warehouse-fine", "building-warehouse-fine-light"],
    ["building-warehouse-2", "building-warehouse-2-fine", "building-warehouse-2-fine-light"],
    [
        "building-bottling-works",
        "building-bottling-works-fine",
        "building-bottling-works-fine-light",
    ],
    ["building-factory", "building-factory-fine", "building-factory-fine-light"],
    [
        "building-stadium-terrace",
        "building-stadium-terrace-fine",
        "building-stadium-terrace-fine-light",
    ],
    ["building-stadium-gate", "building-stadium-gate-fine", "building-stadium-gate-fine-light"],
    ["building-stadium-wall", "building-stadium-wall-fine", "building-stadium-wall-fine-light"],
    [
        "building-stadium-wall-2",
        "building-stadium-wall-2-fine",
        "building-stadium-wall-2-fine-light",
    ],
    ["building-cattle-pen", "building-cattle-pen-fine", "building-cattle-pen-fine-light"],
    ["building-cattle-shed", "building-cattle-shed-fine", "building-cattle-shed-fine-light"],
    ["building-cattle-ramp", "building-cattle-ramp-fine", "building-cattle-ramp-fine-light"],
    ["building-cocoa-dryer", "building-cocoa-dryer-fine", "building-cocoa-dryer-fine-light"],
    ["building-banana-shed", "building-banana-shed-fine", "building-banana-shed-fine-light"],
    ["building-police-hut", "building-police-hut-fine", "building-police-hut-fine-light"],
    ["building-market-shed-2", "building-market-shed-2-fine", "building-market-shed-2-fine-light"],
    [
        "building-monument-drums",
        "building-monument-drums-fine",
        "building-monument-drums-fine-light",
    ],
    [
        "building-monument-rider",
        "building-monument-rider-fine",
        "building-monument-rider-fine-light",
    ],
    ["building-zebu-statue", "building-zebu-statue-fine", "building-zebu-statue-fine-light"],
    ["building-flats", "building-flats-fine", "building-flats-fine-light"],
    [
        "building-half-finished-home",
        "building-half-finished-home-fine",
        "building-half-finished-home-fine-light",
    ],
    [
        "building-half-finished-home-2",
        "building-half-finished-home-2-fine",
        "building-half-finished-home-2-fine-light",
    ],
    ["building-room-row", "building-room-row-fine", "building-room-row-fine-light"],
    ["building-room-row-2", "building-room-row-2-fine", "building-room-row-2-fine-light"],
    ["building-unfinished", "building-unfinished-fine", "building-unfinished-fine-light"],
];

/// The same for what stands on the terrace of a bar, once a hit sends it flying.
const OFF_A_TERRACE: [[&str; 3]; 8] = [
    ["prop-bottle-crates", "prop-bottle-crates-fine", "prop-bottle-crates-fine-light"],
    ["prop-chair-blue", "prop-chair-blue-fine", "prop-chair-blue-fine-light"],
    ["prop-chair-red", "prop-chair-red-fine", "prop-chair-red-fine-light"],
    ["prop-chair-white", "prop-chair-white-fine", "prop-chair-white-fine-light"],
    ["prop-grill", "prop-grill-fine", "prop-grill-fine-light"],
    ["prop-parasol-green", "prop-parasol-green-fine", "prop-parasol-green-fine-light"],
    ["prop-parasol-red", "prop-parasol-red-fine", "prop-parasol-red-fine-light"],
    ["prop-plastic-table", "prop-plastic-table-fine", "prop-plastic-table-fine-light"],
];

/// A look that is detailed as a whole: a house with the wall and the gate of its yard, the terrace of a
/// bar, or a market with its goods. Its model stands in the middle of the ground.
type Together = (BuildingKind, u8, [&'static str; 2]);
const TOGETHER: [Together; 9] = [
    (BuildingKind::Villa, 0, ["building-villa-yard-fine", "building-villa-yard-fine-light"]),
    (BuildingKind::Villa, 1, ["building-brick-villa-fine", "building-brick-villa-fine-light"]),
    (BuildingKind::Villa, 2, ["building-brick-villa-2-fine", "building-brick-villa-2-fine-light"]),
    (BuildingKind::Villa, 3, ["building-villa-guarded-fine", "building-villa-guarded-fine-light"]),
    (BuildingKind::YardWall, 0, ["building-yard-wall-fine", "building-yard-wall-fine-light"]),
    (BuildingKind::StadiumStand, 0, ["building-stadium-fine", "building-stadium-fine-light"]),
    (BuildingKind::HillShed, 0, ["building-market-shed-fine", "building-market-shed-fine-light"]),
    (BuildingKind::Terrace, 0, ["building-terrace-fine", "building-terrace-fine-light"]),
    (BuildingKind::Terrace, 1, ["building-terrace-2-fine", "building-terrace-2-fine-light"]),
];

/// The houses of the hill, by the number of their look, each with its own foundation of stones.
const ON_THE_HILL: [[&str; 2]; 3] = [
    ["building-hill-house-fine", "building-hill-house-fine-light"],
    ["building-hill-house-2-fine", "building-hill-house-2-fine-light"],
    ["building-hill-house-3-fine", "building-hill-house-3-fine-light"],
];
/// How far their foundation reaches below the ground, in metres. Their models start at its foot.
const FOUNDATION: f32 = 0.9;

/// The models of the stalls, by the number of their look.
const STALLS: [&str; 2] = ["building-stall-food", "building-stall-cloth"];

/// From how far the detailed models show. Beyond the first distance, a pixel is as wide as what the
/// light copy leaves out.
pub(super) const REACH: Reach = Reach { whole: 45.0, middle: 880.0 };

impl Look {
    /// The detailed model of a building in place of its plain one, on the level that shows it at every
    /// distance. Nobody sees a building change while they come closer.
    pub(super) fn detailed_on(self, level: Level) -> Self {
        if level != Level::Full {
            return self.plain();
        }
        match self {
            Self::Building(kind, edition) if self.in_detail().is_some() => {
                Self::Detailed(kind, edition)
            }
            Self::Ware(model) => overturned(model).unwrap_or(self),
            _ => self,
        }
    }

    /// The detailed model of a building, and where it stands.
    pub(super) fn in_detail(self) -> Option<Worn> {
        let (kind, edition) = match self {
            Self::Building(kind, edition) | Self::Detailed(kind, edition) => (kind, edition),
            Self::OffATerrace(_) => return detailed(&self.parts(), &OFF_A_TERRACE),
            _ => return None,
        };
        if kind == BuildingKind::HillHouse {
            let files = *ON_THE_HILL.get(usize::from(edition))?;
            return Some(Worn { files, place: Transform::from_xyz(0.0, -FOUNDATION, 0.0) });
        }
        let whole = TOGETHER.into_iter().find(|it| (it.0, it.1) == (kind, edition));
        whole
            .map(|it| Worn { files: it.2, place: Transform::IDENTITY })
            .or_else(|| detailed(&self.parts(), &DETAILED))
    }

    /// What a hit sends off the terrace of a bar.
    pub(crate) fn off_a_terrace() -> impl Iterator<Item = Self> {
        OFF_A_TERRACE.into_iter().map(|names| Self::OffATerrace(names[0]))
    }

    /// The model whose large picture is in a file of its own, beside it.
    pub(crate) fn large_picture(self) -> Option<&'static str> {
        let Self::Detailed(..) = self else { return None };
        Some(self.in_detail()?.files[0])
    }

    /// The look that this one shows in detail, or the look itself.
    pub(crate) fn plain(self) -> Self {
        match self {
            Self::Detailed(kind, edition) => Self::Building(kind, edition),
            Self::OffATerrace(part) => Self::Ware(part),
            _ => self,
        }
    }
}

/// A stall that a bike has overturned looks as it did while it stood.
fn overturned(model: &str) -> Option<Look> {
    STALLS
        .iter()
        .zip(0..)
        .find(|it| *it.0 == model)
        .map(|it| Look::Detailed(BuildingKind::Stall, it.1))
}

/// The detailed model of something that is made of a single one, at the place of the plain one.
fn detailed(parts: &[Part], models: &[[&'static str; 3]]) -> Option<Worn> {
    let [Part::Model(plain, place)] = parts else { return None };
    let [_, whole, light] = *models.iter().find(|names| names[0] == *plain)?;
    Some(Worn { files: [whole, light], place: *place })
}

#[cfg(test)]
mod tests {
    use super::*;

    const SHOP: Look = Look::Building(BuildingKind::Shop, 1);

    #[test]
    fn only_the_highest_level_shows_a_detailed_building() {
        assert_eq!(SHOP.on(Level::Full), Look::Detailed(BuildingKind::Shop, 1));
        assert_eq!(SHOP.on(Level::Full).plain(), SHOP);
        for level in [Level::Least, Level::Light, Level::Medium, Level::Strong] {
            assert_eq!(SHOP.on(level), SHOP);
        }
    }

    #[test]
    fn a_detailed_building_stands_where_the_plain_one_does() {
        let [Part::Model(_, plain)] = SHOP.parts()[..] else { panic!("a shop is one model") };
        assert_eq!(SHOP.on(Level::Full).textured()[0].place, plain);
    }

    #[test]
    fn an_overturned_stall_keeps_its_look() {
        for (model, edition) in STALLS.into_iter().zip(0..) {
            let standing = Look::Building(BuildingKind::Stall, edition);
            assert_eq!(Look::Ware(model).on(Level::Full), standing.on(Level::Full));
            assert_eq!(Look::Ware(model).on(Level::Strong), Look::Ware(model));
        }
        assert_eq!(Look::Ware("prop-drum").on(Level::Full), Look::Ware("prop-drum"));
    }

    #[test]
    fn what_flies_off_a_terrace_keeps_its_look() {
        for edition in 0..2 {
            for part in Look::Building(BuildingKind::Terrace, edition).parts() {
                let Part::Model(name, _) = part else { panic!("a terrace is made of models") };
                let look = Look::OffATerrace(name);
                assert!(look.on(Level::Full).in_detail().is_some(), "{name} turns plain");
                assert_eq!(look.on(Level::Strong), Look::Ware(name));
                let [detailed, plain] = [look, look.plain()].map(|it| it.reach(Level::Full).middle);
                assert_eq!(detailed, plain, "{name} shows from too far");
            }
        }
    }

    #[test]
    fn every_detailed_model_shows_in_the_game() {
        let shown: Vec<_> = Look::all().filter_map(Look::in_detail).collect();
        for [plain, whole, _] in DETAILED {
            assert!(shown.iter().any(|it| it.files[0] == whole), "no building shows {plain}");
        }
        for [whole, _] in ON_THE_HILL {
            assert!(shown.iter().any(|it| it.files[0] == whole), "no house shows {whole}");
        }
        for (kind, edition, [whole, _]) in TOGETHER {
            assert!(
                shown.iter().any(|it| it.files[0] == whole),
                "no {kind:?} {edition} shows {whole}"
            );
        }
    }
}
