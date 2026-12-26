//! The models of the bridges. The game draws paving stones and asphalt on them itself.

use benskin_sim::water::{Bridge, BridgeKind};
use bevy::prelude::*;

use super::Part;

/// Which model a bridge has.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum BridgeLook {
    /// Planks for a track, over a brook.
    WoodShort,
    /// The same over a river.
    Wood,
    /// Planks for a path.
    Path,
    /// The same over a wide river.
    PathLong,
    /// Arches of stone, over a brook.
    StoneShort,
    /// The same over a river.
    Stone,
    /// Concrete, over a brook.
    TarShort,
    /// The same over a river.
    Tar,
}

/// A bridge between rails closer than this is one for a path, in metres.
const PATH: f32 = 1.0;

impl BridgeLook {
    /// All of them.
    pub const ALL: [Self; 8] = [
        Self::WoodShort,
        Self::Wood,
        Self::Path,
        Self::PathLong,
        Self::StoneShort,
        Self::Stone,
        Self::TarShort,
        Self::Tar,
    ];

    /// The look of this bridge: the nearest in length.
    pub(crate) fn of(bridge: &Bridge) -> Self {
        let [brook, river, wide] = Bridge::HALF_LENGTHS;
        let nearer = |one: f32, other: f32| bridge.half_length < f32::midpoint(one, other);
        match (bridge.kind, bridge.half_width < PATH) {
            (BridgeKind::Wood, true) if nearer(river, wide) => Self::Path,
            (BridgeKind::Wood, true) => Self::PathLong,
            (BridgeKind::Wood, false) if nearer(brook, river) => Self::WoodShort,
            (BridgeKind::Wood, false) => Self::Wood,
            (BridgeKind::Paving, _) if nearer(brook, river) => Self::StoneShort,
            (BridgeKind::Paving, _) => Self::Stone,
            (BridgeKind::Tar, _) if nearer(brook, river) => Self::TarShort,
            (BridgeKind::Tar, _) => Self::Tar,
        }
    }

    /// Half its length, and how far its foot is under the road, in metres.
    fn half_and_foot(self) -> (f32, f32) {
        let [brook, river, wide] = Bridge::HALF_LENGTHS;
        match self {
            Self::WoodShort | Self::StoneShort | Self::TarShort => (brook, 3.6),
            Self::Wood | Self::Path | Self::Stone | Self::Tar => (river, 4.5),
            Self::PathLong => (wide, 4.5),
        }
    }

    /// How much longer than its model this bridge is.
    pub(crate) fn stretched(self, bridge: &Bridge) -> Vec3 {
        Vec3::new(bridge.half_length / self.half_and_foot().0, 1.0, 1.0)
    }

    /// The posts of its model that stand in the water: where they are along the bridge and across it,
    /// and half their width.
    pub(crate) fn posts(self) -> (&'static [f32], &'static [f32], f32) {
        match self {
            Self::Tar => (&[-3.15, 3.15], &[-4.05, -2.02, 0.0, 2.02, 4.05], 0.31),
            // Two piers as long as the bridge is wide.
            Self::Stone => (&[-2.84, 2.84], &[-3.45, 3.45], 0.79),
            Self::Wood => (&[-6.1, -3.06, 0.0, 3.05, 6.09], &[-1.75, 0.0, 1.75], 0.13),
            Self::WoodShort => (&[-3.0, 3.0], &[-1.75, 0.0, 1.75], 0.13),
            Self::Path => (&[-6.4, -3.2, 0.0, 3.2, 6.4], &[-0.65, 0.65], 0.1),
            Self::PathLong => (&[-9.6, -6.4, -3.2, 0.0, 3.2, 6.4, 9.6], &[-0.65, 0.65], 0.1),
            Self::StoneShort | Self::TarShort => (&[], &[], 0.0),
        }
    }

    /// The size of a plain box in its place: nobody rides through it, so it is low.
    pub(super) fn size(self) -> Vec3 {
        Vec3::new(2.0 * self.half_and_foot().0, 0.02, 2.0)
    }

    pub(super) fn part(self) -> Part {
        let name = match self {
            Self::WoodShort => "building-bridge-wood-short",
            Self::Wood => "building-bridge-wood",
            Self::Path => "building-bridge-path",
            Self::PathLong => "building-bridge-path-long",
            Self::StoneShort => "building-bridge-stone-short",
            Self::Stone => "building-bridge-stone",
            Self::TarShort => "building-bridge-tar-short",
            Self::Tar => "building-bridge-tar",
        };
        Part::Model(name, Transform::from_xyz(0.0, -self.half_and_foot().1, 0.0))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::street;

    #[test]
    fn every_bridge_of_the_map_is_about_as_long_as_its_model() {
        for bridge in &street::map().waters.bridges {
            let look = BridgeLook::of(bridge);
            assert!((0.95..1.5).contains(&look.stretched(bridge).x), "{bridge:?} is {look:?}");
        }
    }
}
