//! The models of the town that have a light copy, a file with fewer triangles for the light levels.

use bevy::prelude::Transform;

use crate::town_look::{Look, Part};

/// The name of each model, with the file of its light copy.
macro_rules! light_copies {
    ($end:literal: $($model:literal)*) => { &[$(($model, concat!($model, $end))),*] };
}

/// The light copy shows the texture of the whole model.
const LIGHT_COPIES: &[(&str, &str)] = light_copies!["-light":
    "building-banana-shed"
    "building-bottling-works"
    "building-bridge-path"
    "building-bridge-path-long"
    "building-bridge-stone"
    "building-bridge-stone-short"
    "building-bridge-tar"
    "building-bridge-tar-short"
    "building-bridge-wood"
    "building-bridge-wood-short"
    "building-campus-gate"
    "building-cathedral"
    "building-cattle-pen"
    "building-cattle-ramp"
    "building-cattle-shed"
    "building-cocoa-dryer"
    "building-copy-shop"
    "building-covered-market"
    "building-factory"
    "building-faculty"
    "building-fuel-tanks"
    "building-goods-shed"
    "building-lecture-hall"
    "building-lecture-hall-2"
    "building-lele-monument"
    "building-market-gate"
    "building-market-shed-2"
    "building-monument-drums"
    "building-monument-rider"
    "building-mushroom-roofs"
    "building-old-wagon"
    "building-round-church"
    "building-parade-stand"
    "building-power-station"
    "building-stadium-gate"
    "building-stadium-roof"
    "building-stadium-stand"
    "building-stadium-terrace"
    "building-stadium-wall"
    "building-stadium-wall-2"
    "building-stall-cloth"
    "building-stall-food"
    "building-station"
    "building-student-rooms"
    "building-town-hall"
    "building-transformer-yard"
    "building-warehouse"
    "building-warehouse-2"
    "building-zebu-statue"
    "prop-barrier"
    "prop-billboard"
    "prop-bottle-crates"
    "prop-chair-blue"
    "prop-chair-red"
    "prop-chair-white"
    "prop-cooking-fire"
    "prop-cooking-pot"
    "prop-craft-basins"
    "prop-craft-bed"
    "prop-craft-doors"
    "prop-craft-gate"
    "prop-craft-pots"
    "prop-craft-sewing"
    "prop-craft-sofa"
    "prop-craft-stools"
    "prop-craft-workbench"
    "prop-drum"
    "prop-floodlight"
    "prop-fuel-bottles"
    "prop-goal"
    "prop-goods-charcoal"
    "prop-grill"
    "prop-jerrycan"
    "prop-notice-board"
    "prop-parasol-blue"
    "prop-parasol-green"
    "prop-parasol-red"
    "prop-parasol-yellow"
    "prop-plastic-table"
    "prop-road-divider"
    "prop-road-sign"
    "prop-rubbish-ashes"
    "prop-rubbish-bin"
    "prop-rubbish-container"
    "prop-rubbish-fridge"
    "prop-rubbish-heap"
    "prop-rubbish-litter"
    "prop-rubbish-rubble"
    "prop-rubbish-tv"
    "prop-sign-a-vendre"
    "prop-sign-coiffure"
    "prop-sign-couture"
    "prop-sign-marche"
    "prop-sign-menu"
    "prop-sign-milestone"
    "prop-sign-photo"
    "prop-sign-pneus"
    "prop-site-blocks"
    "prop-site-cement"
    "prop-site-gravel"
    "prop-site-mixer"
    "prop-site-poles"
    "prop-site-rebar"
    "prop-site-sand"
    "prop-site-scaffold"
    "prop-site-wheelbarrow"
    "prop-traffic-cone"
    "prop-washing-line"
];

/// The quarter on the hill. Its light copies show a texture of their own.
const HILL: &[(&str, &str)] = light_copies!["-simple":
    "building-hill-house"
    "building-hill-house-2"
    "building-hill-house-3"
    "building-hill-mast"
    "building-market-shed"
];

/// The food of the stalls, with what it lies in. It wears a shared picture: see `food.rs`.
const FOOD: &[(&str, &str)] = light_copies!["-simple":
    "prop-basket-peppers"
    "prop-basket-tomatoes"
    "prop-crate-mangoes"
    "prop-crate-oranges"
    "prop-crate-tomatoes"
    "prop-food-beignet-fire"
    "prop-food-beignet-stool"
    "prop-food-braise"
    "prop-food-breakfast"
    "prop-food-palm-wine"
    "prop-food-pot"
    "prop-food-soya"
    "prop-food-water"
    "prop-goods-avocados"
    "prop-goods-fish"
    "prop-goods-greens"
    "prop-goods-onions"
    "prop-goods-peanuts"
    "prop-goods-pineapples"
    "prop-goods-plantains"
    "prop-goods-potatoes"
    "prop-goods-roots"
    "prop-goods-tomatoes"
    "prop-goods-watermelons"
    "prop-tomato-table"
];

/// The file of the light copy of this model, if it has one.
pub(super) fn light_copy(model: &str) -> Option<&'static str> {
    let mut all = LIGHT_COPIES.iter().chain(HILL).chain(FOOD);
    all.find(|(whole, _)| *whole == model).map(|&(_, light)| light)
}

/// Whether this model wears the picture of the food.
pub(super) fn is_food(model: &str) -> bool {
    FOOD.iter().any(|(whole, _)| *whole == model)
}

/// Whether nothing of this look needs paint. So it is only the food that flies from a stall.
pub(super) fn is_only_food(look: Look) -> bool {
    matches!(look, Look::Ware(name) if is_food(name))
}

/// The food of this look: which model, and where it stands.
pub(super) fn food_of(look: Look) -> impl Iterator<Item = (&'static str, Transform)> {
    look.parts().into_iter().filter_map(|part| match part {
        Part::Model(name, place) if is_food(name) => Some((name, place)),
        _ => None,
    })
}
