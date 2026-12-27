//! From where on each thing in the town is gone.

use benskin_sim::{
    clutter::Clutter,
    map::{BuildingKind, Crop, ObjectKind},
    quality::Level,
};

use super::{Look, Tree};

impl Look {
    /// From where nobody sees it any more, in metres. Nothing for what the mesh of its part of the town
    /// shows from there on.
    pub(crate) fn last_seen(self, level: Level) -> Option<f32> {
        use ObjectKind::{Branch, Bush, CookingPot, PowerPole, TrafficCone};
        let by_level = |far: [f32; 5]| Some(far[level as usize]);
        match self {
            Self::ObjectInDetail(kind) => Self::Object(kind).last_seen(level),
            // A field has hundreds of them.
            Self::Object(ObjectKind::Crop(Crop::Tea | Crop::Coffee)) => {
                by_level([70.0, 90.0, 250.0, 250.0, 250.0])
            }
            // Without its goods, a street of traders looks deserted from here.
            Self::Beside(Clutter::Market(_)) => by_level([50.0, 60.0, 200.0, 200.0, 200.0]),
            Self::Ware(_) if self.is_spread_goods() => by_level([30.0, 40.0, 60.0, 90.0, 120.0]),
            // On an empty beach, a boat that goes away is easy to see.
            Self::Beside(kind) if kind.is_boat() => Some(250.0),
            Self::Beside(_) | Self::BesideInDetail(_) => by_level([40.0, 50.0, 85.0, 130.0, 130.0]),
            Self::Lamp => by_level([110.0, 130.0, 200.0, 380.0, 380.0]),
            // From here, a bush is about 5 pixels high.
            Self::Object(Bush) => by_level([90.0, 110.0, 250.0, 250.0, 250.0]),
            Self::Object(TrafficCone | CookingPot | Branch) => {
                by_level([25.0, 35.0, 130.0, 250.0, 250.0])
            }
            // Its goods have many triangles, and they are as small as a cone.
            Self::Building(BuildingKind::Display, _) => by_level([25.0, 35.0, 130.0, 250.0, 250.0]),
            // The trunk under it shows as far as a building.
            Self::Tree(Tree::Kapok) => None,
            // Each kind of tree in a view is a draw call.
            _ if self.is_plant() => by_level([140.0, 200.0, 250.0, 250.0, 250.0]),
            // As far as the mesh of the town on a light level, and nearer than `town.rs` puts it there.
            _ if self.stands_alone() => by_level([220.0, 220.0, 380.0, 380.0, 380.0]),
            Self::Object(PowerPole) => by_level([90.0, 110.0, 180.0, 250.0, 250.0]),
            // Each kind of sign in a view is a draw call, and a full street has many.
            _ if !self.shows_from_afar() => by_level([35.0, 45.0, 120.0, 250.0, 250.0]),
            _ => None,
        }
    }
}
