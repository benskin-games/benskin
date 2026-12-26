//! The buildings that have a detailed model for strong computers. `benskin-assets` builds them from
//! shapes: see "The buildings built from shapes" in its `docs/reference/recipes.md`.

use super::{Look, Part, Reach, Worn};
use benskin_sim::quality::Level;

/// Each plain model with a detailed one, that one, and its light copy, which wears the same picture.
const DETAILED: [[&str; 3]; 13] = [
    ["building-shop", "building-shop-fine", "building-shop-fine-light"],
    ["building-shop-planks", "building-shop-planks-fine", "building-shop-planks-fine-light"],
    [
        "building-shop-container",
        "building-shop-container-fine",
        "building-shop-container-fine-light",
    ],
    ["building-shop-row", "building-shop-row-fine", "building-shop-row-fine-light"],
    ["building-eatery", "building-eatery-fine", "building-eatery-fine-light"],
    ["building-callbox", "building-callbox-fine", "building-callbox-fine-light"],
    ["building-veranda", "building-veranda-fine", "building-veranda-fine-light"],
    ["building-tin-house", "building-tin-house-fine", "building-tin-house-fine-light"],
    ["building-two-storey", "building-two-storey-fine", "building-two-storey-fine-light"],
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
];

/// From how far the detailed models show. Beyond the first distance, a pixel is as wide as what the
/// light copy leaves out.
pub(super) const REACH: Reach = Reach { whole: 45.0, middle: 880.0 };

impl Look {
    /// The detailed model of a building in place of its plain one, on the level that shows it at every
    /// distance. Nobody sees a building change while they come closer.
    pub(super) fn detailed_on(self, level: Level) -> Self {
        match self {
            Self::Building(kind, edition)
                if level == Level::Full && detailed(&self.parts()).is_some() =>
            {
                Self::Detailed(kind, edition)
            }
            _ => self,
        }
    }

    /// The building that this look shows in detail, or the look itself.
    pub(crate) fn plain(self) -> Self {
        match self {
            Self::Detailed(kind, edition) => Self::Building(kind, edition),
            _ => self,
        }
    }
}

/// The detailed model of a building that is made of a single one, at the place of the plain one.
pub(super) fn detailed(parts: &[Part]) -> Option<Worn> {
    let [Part::Model(plain, place)] = parts else { return None };
    let [_, whole, light] = DETAILED.into_iter().find(|names| names[0] == *plain)?;
    Some(Worn { files: [whole, light], place: *place })
}

#[cfg(test)]
mod tests {
    use benskin_sim::map::BuildingKind;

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
    fn every_detailed_model_shows_in_the_game() {
        let shown: Vec<_> = Look::all().filter_map(|look| detailed(&look.parts())).collect();
        for [plain, whole, _] in DETAILED {
            assert!(shown.iter().any(|it| it.files[0] == whole), "no building shows {plain}");
        }
    }
}
