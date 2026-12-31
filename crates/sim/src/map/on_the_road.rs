//! Which ground belongs to the roads. A rectangle beside each street leaves a gap on the outer side of a
//! bend: whoever only asks for those puts a tree on the road there.

use super::{Building, BuildingKind, Life, Lot, Map, Street};

/// Between the edge of a road and the foot of a tree or a sign, at least, in metres.
const FROM_THE_EDGE: f32 = 0.6;

impl Street {
    /// Whether this lot reaches onto its road. The road is round at both ends, as in a bend.
    fn carries(&self, lot: &Lot) -> bool {
        self.area(self.half_width).overlaps(*lot)
            || [self.from, self.to].iter().any(|end| lot.distance(end.0, end.1) < self.half_width)
    }

    /// How far a place is from the middle of its road, in metres.
    fn away(&self, (x, z): (f32, f32)) -> f32 {
        let place = self.locate(x, z);
        place.across.hypot(place.beyond)
    }
}

impl Map {
    /// Whether a building leaves every road free. Traders lay out their goods on their own roads.
    pub(super) fn leaves_the_roads(&self, building: &Building) -> bool {
        if building.kind == BuildingKind::Goods {
            return self.sells_beside_the_roads(&building.area);
        }
        !self.streets.iter().any(|street| street.carries(&building.area))
    }

    /// Whether the goods of a trader leave the road of every street free that is not one of traders. Cars
    /// drive there.
    pub(crate) fn sells_beside_the_roads(&self, goods: &Lot) -> bool {
        let is_of_traders = |it: &&Street| matches!(it.life, Life::Trade | Life::Crafts);
        let mut others = self.streets.iter().filter(|it| !is_of_traders(it));
        !others.any(|street| street.carries(goods))
    }

    /// Whether the foot of something narrow is beside the roads, and on none of them.
    pub(super) fn is_beside_the_roads(&self, at: (f32, f32)) -> bool {
        self.streets.iter().all(|street| street.away(at) >= street.half_width + FROM_THE_EDGE)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{region::Region, relief::Relief};

    #[test]
    fn nothing_that_stops_a_bike_stands_on_a_road() {
        for region in Region::ALL {
            let map = Map::of(region, 21);
            for building in map.buildings().iter().filter(|it| it.kind != BuildingKind::Goods) {
                let on = map.streets.iter().find(|it| it.carries(&building.area));
                assert_eq!(on, None, "{region:?}: {building:?}");
            }
            for object in map.objects().iter().filter(|it| it.solid().is_some()) {
                let on = map.streets.iter().find(|it| it.away(object.at) < it.half_width);
                assert_eq!(on, None, "{region:?}: {object:?}");
            }
            for vehicle in map.vehicles() {
                let on = map.streets.iter().find(|it| it.carries(&vehicle.area));
                assert_eq!(on, None, "{region:?}: {vehicle:?}");
            }
        }
    }

    #[test]
    fn no_road_leads_into_deep_water() {
        for region in Region::ALL {
            let map = Map::of(region, 21);
            let waters = &map.waters;
            for street in &map.streets {
                for step in 0..=street.length() as u16 {
                    let (x, z) = street.point(f32::from(step).min(street.length()), 0.0);
                    let is_carried = waters.bridge_at(x, z).is_some()
                        || waters.has_a_deck_at(x, z)
                        || waters.has_a_quay_at(x, z);
                    let depth = waters.depth(x, z);
                    let is_safe = is_carried || depth <= crate::water::WADED;
                    assert!(is_safe, "{region:?}: {depth} m of water on the road at {x}, {z}");
                }
            }
        }
    }

    #[test]
    fn no_step_on_a_street_stops_a_bike() {
        const APART: f32 = 0.25;
        const STEP: f32 = 0.2;
        for region in Region::ALL {
            let map = Map::of(region, 21);
            let relief = Relief::of(&map);
            for street in &map.streets {
                let mut before: Option<f32> = None;
                for number in 0..=(street.length() / APART) as u16 {
                    let (x, z) = street.point(f32::from(number) * APART, 0.0);
                    let height = relief.height(x, z);
                    let step = before.map_or(0.0, |before| (height - before).abs());
                    assert!(step < STEP, "{region:?}: a step of {step} m at {x}, {z}");
                    before = Some(height);
                }
            }
        }
    }
}
