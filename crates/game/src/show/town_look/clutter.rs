//! How the things that people keep beside their houses stand together.

use std::f32::consts::{FRAC_PI_2, PI};

use benskin_sim::{clutter::Clutter, market::Pitch};

use super::{
    Part,
    models::{at, on_a_table},
};

/// The models of these things. The street is at `+z`.
pub(super) fn parts(kind: Clutter) -> Vec<Part> {
    match kind {
        Clutter::Sand => vec![
            at("prop-site-sand", 0.0, -1.0, 0.0),
            at("prop-site-wheelbarrow", 0.2, 1.4, -FRAC_PI_2 + 0.3),
        ],
        Clutter::Blocks => vec![
            at("prop-site-rebar", -0.95, 0.0, FRAC_PI_2),
            at("prop-site-poles", -0.2, -0.4, FRAC_PI_2),
            at("prop-site-blocks", 0.75, 1.2, FRAC_PI_2),
        ],
        Clutter::Concrete => vec![
            at("prop-site-gravel", 0.0, -1.15, 0.0),
            at("prop-site-cement", -0.4, 0.4, 0.0),
            at("prop-site-mixer", 0.3, 1.5, 0.0),
        ],
        Clutter::Scaffold => vec![at("prop-site-scaffold", 0.0, 0.0, FRAC_PI_2)],
        Clutter::Rubble => vec![at("prop-rubbish-rubble", 0.0, 0.0, 0.0)],
        Clutter::Carpentry => vec![
            at("prop-craft-doors", 0.0, -1.65, 0.0),
            at("prop-craft-bed", 0.0, 0.0, 0.0),
            at("prop-craft-workbench", 0.1, 1.7, 0.0),
        ],
        Clutter::Sofas => {
            vec![at("prop-craft-sofa", 0.0, -0.45, 0.0), at("prop-craft-stools", 0.3, 0.65, 0.0)]
        }
        Clutter::Gate => vec![at("prop-craft-gate", 0.0, 0.0, 0.0)],
        Clutter::Sewing => vec![at("prop-craft-sewing", 0.0, 0.0, 0.0)],
        Clutter::Pots => {
            vec![at("prop-craft-pots", -0.4, 0.0, 0.0), at("prop-craft-basins", 0.6, 0.0, 0.0)]
        }
        Clutter::Rubbish => {
            vec![at("prop-rubbish-heap", 0.0, -0.85, 0.0), at("prop-rubbish-litter", 0.1, 1.1, 0.0)]
        }
        Clutter::Container => vec![
            at("prop-rubbish-container", 0.0, -0.85, 0.0),
            at("prop-rubbish-litter", 0.3, 0.75, PI),
        ],
        Clutter::Machines => {
            vec![at("prop-rubbish-fridge", 0.0, -0.4, 0.0), at("prop-rubbish-tv", 0.0, 0.7, 0.0)]
        }
        Clutter::Ashes => vec![at("prop-rubbish-ashes", 0.0, 0.0, 0.0)],
        Clutter::Bin => vec![at("prop-rubbish-bin", 0.0, 0.0, 0.0)],
        Clutter::Flowers => vec![
            at("prop-plant-tyre-pot", 0.0, -0.45, 0.0),
            at("prop-plant-tyre-pot", 0.0, 0.45, 2.0),
        ],
        Clutter::Bougainvillea => Vec::new(),
        // `village.rs` names their files.
        Clutter::Nets | Clutter::Boat | Clutter::BlueBoat | Clutter::OldBoat => Vec::new(),
        Clutter::Fence => vec![
            at("prop-plant-thorn-fence", 0.0, -1.22, FRAC_PI_2),
            at("prop-plant-thorn-fence", 0.0, 1.22, -FRAC_PI_2),
        ],
        // Nothing stands before them: the one who washes does.
        Clutter::Wash => vec![
            at("prop-drum", -0.5, -0.7, 0.0),
            at("prop-craft-basins", 0.35, -0.6, 0.0),
            at("prop-jerrycan", 0.7, 0.05, 0.4),
            at("prop-jerrycan", -0.72, 0.0, -0.3),
        ],
        Clutter::Market(pitch) => pitch_of(pitch),
    }
}

/// What a trader spreads out: the heaps that sell best in front, and the rest behind them. The seller
/// stands behind it all, at `-z`.
fn pitch_of(pitch: Pitch) -> Vec<Part> {
    match pitch {
        Pitch::Vegetables => vec![
            at("prop-tomato-table", -1.45, 0.3, 0.0),
            at("prop-goods-greens", -1.5, -0.5, 0.0),
            at("prop-basket-tomatoes", -0.4, 0.5, 0.0),
            at("prop-goods-onions", 0.2, 0.48, 0.0),
            at("prop-basket-peppers", 0.8, 0.5, 0.0),
            at("prop-goods-greens", 1.65, 0.48, PI),
            at("prop-parasol-green", 0.3, -0.2, 0.0),
            at("prop-goods-potatoes", 1.0, -0.15, 0.0),
            at("prop-goods-tomatoes", 1.7, -0.2, 0.0),
        ],
        Pitch::Fruit => vec![
            at("prop-goods-watermelons", -1.75, 0.4, 0.0),
            at("prop-crate-oranges", -1.7, -0.35, 0.0),
            at("prop-goods-pineapples", -1.05, 0.5, 0.0),
            at("prop-crate-mangoes", -0.45, 0.5, 0.0),
            at("prop-parasol-yellow", -0.4, -0.15, 0.0),
            at("prop-crate-oranges", 0.2, 0.5, PI),
            at("prop-goods-avocados", 1.05, 0.4, 0.0),
            at("prop-goods-watermelons", 1.7, -0.35, PI),
            at("prop-goods-pineapples", 1.85, 0.5, 0.0),
        ],
        Pitch::Roots => vec![
            at("prop-goods-plantains", -1.7, 0.4, 0.0),
            at("prop-goods-plantains", -1.5, -0.4, PI),
            at("prop-goods-roots", -0.85, 0.45, 0.0),
            at("prop-goods-plantains", 0.0, 0.4, PI),
            at("prop-goods-potatoes", 0.75, 0.5, 0.0),
            at("prop-parasol-blue", 0.7, -0.2, 0.0),
            at("prop-goods-onions", 1.35, 0.48, 0.0),
            at("prop-goods-roots", 1.6, -0.3, PI),
            at("prop-goods-potatoes", 1.92, 0.5, PI),
        ],
        Pitch::Fish => vec![
            at("prop-plastic-table", -1.4, 0.2, 0.0),
            on_a_table("prop-goods-fish", -1.4, 0.2),
            at("prop-parasol-blue", -0.9, -0.45, 0.0),
            at("prop-plastic-table", -0.4, 0.2, 0.0),
            on_a_table("prop-goods-fish", -0.4, 0.2),
            at("prop-goods-fish", 0.5, 0.4, 0.0),
            at("prop-craft-basins", 0.6, -0.4, 0.0),
            at("prop-jerrycan", 1.05, 0.5, 0.0),
            at("prop-plastic-table", 1.7, 0.1, 0.0),
            on_a_table("prop-goods-fish", 1.7, 0.1),
        ],
        Pitch::Pots => vec![
            at("prop-craft-pots", -1.6, 0.4, 0.0),
            at("prop-jerrycan", -1.7, -0.3, 0.0),
            at("prop-jerrycan", -1.3, -0.3, 0.0),
            at("prop-craft-basins", -0.6, 0.45, 0.0),
            at("prop-parasol-red", -0.2, -0.2, 0.0),
            at("prop-craft-basins", 0.15, 0.45, PI),
            at("prop-craft-pots", 1.1, 0.4, PI),
            at("prop-craft-stools", 1.4, -0.4, 0.0),
            at("prop-jerrycan", 1.95, 0.5, 0.0),
        ],
        Pitch::Food => vec![
            at("prop-food-beignet-fire", -1.7, 0.35, 0.0),
            at("prop-food-beignet-stool", -0.85, 0.35, 0.0),
            at("prop-parasol-red", -0.3, -0.35, 0.0),
            at("prop-food-pot", 0.0, 0.28, 0.0),
            at("prop-food-breakfast", 0.98, 0.4, 0.0),
            at("prop-chair-blue", 1.0, -0.4, 0.0),
            at("prop-chair-red", 1.7, -0.35, 0.0),
            at("prop-food-water", 1.86, 0.5, 0.0),
        ],
        Pitch::Sacks => vec![
            at("prop-goods-onions", -0.6, 0.4, 0.0),
            at("prop-goods-potatoes", -0.6, -0.25, 0.0),
            at("prop-goods-peanuts", 0.4, 0.5, 0.0),
            at("prop-goods-charcoal", 0.4, -0.15, 0.0),
        ],
        Pitch::Plantains => vec![
            at("prop-goods-plantains", -0.5, 0.35, 0.0),
            at("prop-parasol-green", -0.3, -0.35, 0.0),
            at("prop-goods-plantains", 0.45, 0.4, PI),
            at("prop-basket-peppers", 0.5, -0.3, 0.0),
        ],
        Pitch::Tomatoes => vec![
            at("prop-crate-tomatoes", -0.6, 0.45, 0.0),
            at("prop-crate-tomatoes", -0.5, -0.2, PI),
            at("prop-basket-tomatoes", 0.0, 0.45, 0.0),
            at("prop-goods-tomatoes", 0.62, 0.4, 0.0),
            at("prop-basket-tomatoes", 0.35, -0.25, PI),
        ],
        Pitch::Leaves => vec![
            at("prop-goods-ndole", -1.55, 0.2, 0.0),
            at("prop-goods-okra", -0.45, 0.32, 0.1),
            at("prop-goods-cassava-sticks", 0.4, 0.45, 0.0),
            at("prop-goods-cassava-sticks", 0.45, -0.3, 1.2),
            at("prop-goods-okra", 1.6, 0.3, PI),
        ],
        Pitch::Smoked => vec![
            at("prop-goods-smoked-fish", -1.75, 0.42, 0.0),
            at("prop-goods-crayfish", -1.55, -0.4, 0.2),
            at("prop-goods-smoked-meat", -0.85, 0.4, 0.0),
            at("prop-goods-smoked-fish", 0.05, 0.42, 1.4),
            at("prop-goods-crayfish", 0.9, 0.3, -0.3),
            at("prop-goods-smoked-meat", 1.7, 0.35, PI),
        ],
        Pitch::Medicine => vec![
            at("prop-goods-medicine", -1.45, 0.15, 0.0),
            at("prop-goods-kola", -0.4, 0.5, 0.0),
            at("prop-goods-ginger", 0.25, 0.45, 0.0),
            at("prop-goods-herbs", 0.95, 0.42, 0.0),
            at("prop-goods-kola", 1.6, 0.5, 2.0),
            at("prop-goods-herbs", 1.75, -0.2, 2.5),
        ],
        Pitch::Orchard => vec![
            at("prop-goods-papaya-soursop", -1.7, 0.35, 0.0),
            at("prop-goods-safou", -0.75, 0.25, 0.0),
            at("prop-goods-palm-nuts", 0.45, 0.15, 0.0),
            at("prop-goods-papaya-soursop", 1.65, 0.35, PI),
        ],
        Pitch::Cane => {
            vec![
                at("prop-goods-sugar-cane", -0.32, 0.4, 0.0),
                at("prop-goods-herbs", 0.6, 0.4, 0.6),
            ]
        }
        Pitch::Harvest => vec![
            at("prop-goods-cocoa", -0.42, 0.25, 0.0),
            at("prop-goods-coffee", 0.45, 0.42, 0.0),
            at("prop-tea-basket", 0.55, -0.3, 0.4),
        ],
    }
}
