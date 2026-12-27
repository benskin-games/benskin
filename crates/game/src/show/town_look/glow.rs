//! Where the light of each thing in the town is: its bulbs, its fires, and the cloth that glows.

use benskin_sim::{clutter::Clutter, map::BuildingKind, market::Pitch};
use bevy::prelude::*;

use super::{Look, Part};
use crate::mosque_look;

impl Look {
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
            // Under the roof over its tables.
            (BuildingKind::DockerBar, _) => const { &[Vec3::new(-0.45, 2.2, 0.75)] },
            // On the beam at the front of its roof.
            (BuildingKind::BeachTerrace, _) => {
                const { &[Vec3::new(-1.5, 2.2, 0.3), Vec3::new(1.6, 2.2, 0.3)] }
            }
            (BuildingKind::Kitchen, _) => const { &[Vec3::new(0.2, 1.9, 1.15)] },
            (BuildingKind::SoyaGrill, _) => {
                const { &[Vec3::new(-1.9, 2.0, 1.2), Vec3::new(0.9, 2.0, 1.1)] }
            }
            (BuildingKind::RepairShop, _) => const { &[Vec3::new(0.0, 2.3, 2.04)] },
            (BuildingKind::Butcher, _) => const { &[Vec3::new(-0.9, 2.15, 0.5)] },
            (BuildingKind::Tailor, _) => {
                const { &[Vec3::new(-0.6, 2.1, 0.6), Vec3::new(1.4, 2.1, 0.6)] }
            }
            (BuildingKind::Embroiderer, _) => const { &[Vec3::new(-0.2, 1.95, 0.6)] },
            // The globe beside the door.
            (BuildingKind::LaneHouse, _) => const { &[Vec3::new(1.15, 2.0, 3.2)] },
            (BuildingKind::PassageHouse, _) => const { &[Vec3::new(-0.6, 2.2, 3.1)] },
            (BuildingKind::BalconyHouse, _) => const { &[Vec3::new(0.85, 2.2, 2.6)] },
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
        if matches!(self, Self::Building(BuildingKind::SoyaGrill, _)) {
            return mosque_look::COALS.to_vec();
        }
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
