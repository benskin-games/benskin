//! The kinds of trees and plants that take the place of the plain ones, from a level with shadows up. The light
//! levels keep one model for each kind of object: each other model costs a draw call.

use benskin_sim::{map::ObjectKind, quality::Level};
use bevy::prelude::*;

use super::{Look, Part, models::at};

/// A tree or a plant that people of the town know by its name.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Tree {
    /// A wide dark crown, with fruit.
    Mango,
    /// Leaves in flat floors, one above the other.
    Almond,
    /// A flat crown with red flowers.
    Flamboyant,
    /// A narrow column of leaves.
    Ashoka,
    /// A bare trunk, with leaves and fruit at the top.
    Papaya,
    /// A high pale trunk.
    Eucalyptus,
    /// A palm that leans.
    Coconut,
    /// A palm whose leaves stand like a fan.
    Traveller,
    /// High canes.
    Bamboo,
    /// A small field of maize.
    Maize,
    /// A palm without a trunk, for wine and for roofs.
    Raffia,
    /// Large leaves over roots that people eat.
    Cocoyam,
}

impl Tree {
    /// Every one of them.
    pub(super) const ALL: [Self; 12] = [
        Self::Mango,
        Self::Almond,
        Self::Flamboyant,
        Self::Ashoka,
        Self::Papaya,
        Self::Eucalyptus,
        Self::Coconut,
        Self::Traveller,
        Self::Bamboo,
        Self::Maize,
        Self::Raffia,
        Self::Cocoyam,
    ];

    /// The plain tree or plant in whose place it stands.
    pub(super) fn kind(self) -> ObjectKind {
        match self {
            Self::Mango | Self::Almond | Self::Flamboyant => ObjectKind::LargeTree,
            Self::Ashoka | Self::Papaya | Self::Eucalyptus => ObjectKind::SmallTree,
            Self::Coconut | Self::Traveller => ObjectKind::Palm,
            Self::Bamboo | Self::Maize | Self::Raffia => ObjectKind::BananaPlant,
            Self::Cocoyam => ObjectKind::Bush,
        }
    }

    pub(super) fn part(self) -> Part {
        match self {
            Self::Mango => at("prop-tree-mango", 0.0, 0.0, 0.0),
            Self::Almond => at("prop-tree-almond", 0.0, 0.0, 0.0),
            Self::Flamboyant => at("prop-tree-flamboyant", 0.0, 0.0, 0.0),
            Self::Ashoka => at("prop-tree-ashoka", 0.0, 0.0, 0.0),
            Self::Papaya => at("prop-tree-papaya", 0.0, 0.0, 0.0),
            Self::Eucalyptus => at("prop-tree-eucalyptus", 0.2, 0.2, 0.0),
            // It leans, and its foot is not in the middle of the model.
            Self::Coconut => at("prop-tree-coconut", 2.07, 0.0, 0.0),
            Self::Traveller => at("prop-plant-traveller", 0.0, 0.0, 0.0),
            Self::Bamboo => at("prop-plant-bamboo", 0.0, 0.0, 0.0),
            Self::Maize => at("prop-plant-maize", 0.0, 0.0, 0.0),
            Self::Raffia => at("prop-plant-raffia", 0.0, 0.0, 0.0),
            Self::Cocoyam => at("prop-plant-cocoyam", 0.0, 0.0, 0.0),
        }
    }
}

impl Look {
    /// The look of an object that stands here. Trees of one kind look different from each other, and
    /// each one always looks the same.
    pub(crate) fn of_object(kind: ObjectKind, at: Vec2) -> Self {
        let trees = || Tree::ALL.into_iter().filter(|it| it.kind() == kind);
        // The plain tree is one more of them.
        let place = (at.x * 7.0 + at.y * 13.0).abs() as usize % (trees().count() + 1);
        trees().nth(place).map_or(Self::Object(kind), Self::Tree)
    }

    /// What shows in its place on this level.
    pub(crate) fn on(self, level: Level) -> Self {
        match self {
            Self::Tree(tree) if matches!(level, Level::Least | Level::Light) => {
                Self::Object(tree.kind())
            }
            _ => self,
        }
    }
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use benskin_sim::map::Map;

    use super::*;

    #[test]
    fn every_tree_grows_on_the_map_but_not_on_the_light_levels() {
        let objects = Map::first(21).objects();
        let looks: HashSet<_> =
            objects.iter().map(|it| Look::of_object(it.kind, it.at.into())).collect();
        for tree in Tree::ALL {
            let look = Look::Tree(tree);
            assert!(looks.contains(&look), "no {tree:?}");
            assert!(look.is_plant());
            assert_eq!(look.on(Level::Light), Look::Object(tree.kind()));
            assert_eq!(look.on(Level::Medium), look);
        }
    }
}
