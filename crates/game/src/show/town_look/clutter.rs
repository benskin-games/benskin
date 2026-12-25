//! How the things that people keep beside their houses stand together.

use std::f32::consts::{FRAC_PI_2, PI};

use benskin_sim::clutter::Clutter;

use super::{Part, models::at};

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
        Clutter::Bougainvillea => vec![at("prop-plant-bougainvillea", 0.0, 0.0, 0.0)],
        // `village.rs` names their files.
        Clutter::Nets | Clutter::Boat | Clutter::BlueBoat | Clutter::OldBoat => Vec::new(),
        Clutter::Fence => vec![
            at("prop-plant-thorn-fence", 0.0, -1.22, FRAC_PI_2),
            at("prop-plant-thorn-fence", 0.0, 1.22, -FRAC_PI_2),
        ],
    }
}
