//! The places where small plants grow lie on a net over the whole country, and not over each map. So the
//! same tuft stands at the same place on both maps of a gate, and stays when the map changes.

use std::f32::consts::TAU;

use benskin_sim::{
    country::Laid,
    map::{Area, Lot},
    region::Region,
};
use bevy::prelude::*;

/// The net as one map sees it. Meshes of plants are made on the metres of the country, and
/// [`Net::place`] turns them onto the map.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Net(Laid);

impl Net {
    pub(crate) fn over(region: Region) -> Self {
        Self(region.laid())
    }

    /// This place of the map in the country, `x` before `z`.
    pub(crate) fn out(self, at: Vec2) -> Vec2 {
        self.0.out(at.into()).into()
    }

    /// This place of the country on the map.
    pub(crate) fn back(self, at: Vec2) -> Vec2 {
        self.0.back(at.into()).into()
    }

    /// Where a mesh around this place of the country goes on the map.
    pub(crate) fn place(self, at: Vec2) -> Transform {
        let at = self.back(at);
        Transform::from_xyz(at.x, 0.0, at.y).with_rotation(Quat::from_rotation_y(self.0.turn))
    }

    /// The part of the map that holds all of this part of the country.
    pub(crate) fn part(self, area: &Area) -> Area {
        let (width, depth) = area.size();
        let ahead = self.0.turned_back((1.0, 0.0));
        Lot::around(self.0.back(area.middle()), (width / 2.0, depth / 2.0), ahead).bounds()
    }

    /// Which way a plant of the map looks in the country, as a share of a whole turn.
    pub(crate) fn turned(self, turn: f32) -> f32 {
        // A game turns things the other way round than a map does.
        (turn - self.0.turn / TAU).rem_euclid(1.0)
    }
}

/// Whether a place of the country is in this part of it. Each place is in one square of a net.
pub(crate) fn holds(area: &Area, at: Vec2) -> bool {
    (area.low.0..area.high.0).contains(&at.x) && (area.low.1..area.high.1).contains(&at.y)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_mesh_lies_on_the_map_where_its_plants_grow() {
        for region in Region::ALL {
            let net = Net::over(region);
            let (middle, aside) = (Vec2::new(1900.0, -1100.0), Vec2::new(7.0, -3.0));
            let shown = net.place(middle) * Vec3::new(aside.x, 0.0, aside.y);
            assert!(shown.xz().distance(net.back(middle + aside)) < 0.01, "{region:?}");
            // Something that looks north on the map looks the same way when the mesh turned it.
            let turned = net.place(middle).rotation * Quat::from_rotation_y(net.turned(0.2) * TAU);
            assert!(turned.angle_between(Quat::from_rotation_y(0.2 * TAU)) < 0.001, "{region:?}");
        }
    }
}
