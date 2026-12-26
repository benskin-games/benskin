//! Which model each thing beside a road is made of.

use benskin_sim::{map::ObjectKind, signs::Sign};
use bevy::prelude::*;

use super::{Part, models::model};

fn painted(sign: Sign) -> &'static str {
    match sign {
        Sign::Hair => "prop-sign-coiffure",
        Sign::Tailor => "prop-sign-couture",
        Sign::Photos => "prop-sign-photo",
        Sign::Tyres => "prop-sign-pneus",
        Sign::Menu => "prop-sign-menu",
        Sign::ForSale => "prop-sign-a-vendre",
        Sign::Market => "prop-sign-marche",
        Sign::Milestone => "prop-sign-milestone",
    }
}

pub(super) fn object(kind: ObjectKind) -> Vec<Part> {
    if kind == ObjectKind::CookingPot {
        // The pot stands on the stones of the fire.
        let pot = Transform::from_xyz(0.0, 0.17, 0.0);
        return vec![model("prop-cooking-fire"), Part::Model("prop-cooking-pot", pot)];
    }
    vec![model(match kind {
        // `flora.rs` grows them.
        ObjectKind::Crop(_)
        | ObjectKind::LargeTree
        | ObjectKind::SmallTree
        | ObjectKind::Palm
        | ObjectKind::BananaPlant
        | ObjectKind::Bush => return Vec::new(),
        ObjectKind::PowerPole => "prop-power-pole",
        // `lamp_post.rs` makes it.
        ObjectKind::BrokenLamp => return Vec::new(),
        ObjectKind::Billboard => "prop-billboard",
        ObjectKind::WashingLine => "prop-washing-line",
        ObjectKind::CookingPot => "prop-cooking-pot",
        ObjectKind::Sign(sign) => painted(sign),
        ObjectKind::RoadSign => "prop-road-sign",
        ObjectKind::TrafficCone => "prop-traffic-cone",
        ObjectKind::RoadDivider => "prop-road-divider",
        ObjectKind::Barrier => "prop-barrier",
        ObjectKind::Drum => "prop-drum",
        ObjectKind::Branch => "prop-branch",
    })]
}
