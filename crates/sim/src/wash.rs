//! Someone beside the road who washes bikes, with a drum of water, a bucket and a sponge: where they
//! stand, and what they ask for. Free of any engine.
//!
//! A wash changes no ride. Clients in [some quarters](crate::standards) pay more for a clean bike. A river
//! washes for nothing.

use crate::{
    Outcome,
    clutter::{Clutter, Kept},
    map::{Building, BuildingKind, Lot, Map},
    tariffs::Tariffs,
};

/// How near the bike must be to the drum, in metres.
pub const NEAR: f32 = 9.0;
/// Two of them are at least this far from each other, in metres.
const APART: f32 = 300.0;
/// From the middle of the road to the front of the house beside which they wash, at most, in metres.
/// The bike stops on the road, and it must be near enough there.
const ROADSIDE: f32 = 12.0;
/// How far behind the front of the house the drum may stand, in metres: before it, if there is room.
pub(crate) const BACK: [f32; 3] = [-1.5, -0.7, 0.0];
/// Beside whom they wash: first those with the most bikes in front of them.
const HOSTS: [BuildingKind; 9] = [
    BuildingKind::Shop,
    BuildingKind::Bar,
    BuildingKind::TradingHouse,
    BuildingKind::Rooms,
    BuildingKind::House,
    BuildingKind::EarthHouse,
    BuildingKind::StiltHouse,
    BuildingKind::TwoStorey,
    BuildingKind::Unfinished,
];

/// What a driver with a dirty bike does beside a washer.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Answer {
    /// Pays, and waits until the bike is clean.
    Pay,
    /// Rides on with the mud.
    RideOn,
}

/// What the answer costs.
#[must_use]
pub fn resolve(answer: Answer, tariffs: &Tariffs) -> Outcome {
    match answer {
        Answer::Pay => Outcome {
            paid: tariffs.wash.bike,
            delay: tariffs.time.pay + tariffs.time.wash,
            ..Outcome::default()
        },
        Answer::RideOn => Outcome::default(),
    }
}

/// The buildings beside a road where someone could wash bikes, the best ones first.
pub(crate) fn beside<'a>(map: &Map, buildings: &'a [Building]) -> Vec<&'a Building> {
    let is_near = |it: &&Building| {
        let ((x, z), half) = (it.area.middle(), it.kind.size().1 / 2.0);
        let front = (x + it.towards.0 * half, z + it.towards.1 * half);
        map.streets.iter().any(|street| {
            let place = street.locate(front.0, front.1);
            !street.life.is_tended() && place.across.abs() < ROADSIDE && place.beyond <= 0.0
        })
    };
    let of = |kind| buildings.iter().filter(move |it| it.kind == kind).filter(is_near);
    HOSTS.into_iter().flat_map(of).collect()
}

/// Whether nobody washes bikes near this place yet.
pub(crate) fn is_apart(kept: &[Kept], place: &Lot) -> bool {
    let (x, z) = place.middle();
    let mut others = kept.iter().filter(|it| it.kind == Clutter::Wash);
    others.all(|it| it.area.distance(x, z) >= APART)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{clutter::clutter, region::Region};

    #[test]
    fn a_wash_costs_its_price_and_its_time_and_to_ride_on_costs_nothing() {
        let tariffs = Tariffs::shipped().unwrap();
        let paid = resolve(Answer::Pay, &tariffs);
        assert_eq!(paid.paid, 200);
        assert_eq!(paid.delay, tariffs.time.pay + tariffs.time.wash);
        assert_eq!((paid.repair, paid.robbed), (0, false));
        assert_eq!(resolve(Answer::RideOn, &tariffs), Outcome::default());
    }

    #[test]
    fn each_town_has_someone_who_washes_a_bike_that_stops_on_the_road() {
        for region in Region::ALL {
            let map = Map::of(region, 21);
            let washes: Vec<_> =
                clutter(&map).into_iter().filter(|it| it.kind == Clutter::Wash).collect();
            println!("{region:?}: {} of them", washes.len());
            assert!(!washes.is_empty(), "nobody in {region:?}");
            for (number, wash) in washes.iter().enumerate() {
                for other in &washes[number + 1..] {
                    let (x, z) = other.area.middle();
                    assert!(wash.area.distance(x, z) >= APART, "{region:?}");
                }
                let (x, z) = wash.area.middle();
                let near = map.streets.iter().any(|street| {
                    let (at_x, at_z) = street.nearest(x, z);
                    (at_x - x).hypot(at_z - z) < NEAR + crate::map::HALF_WIDTH
                });
                assert!(near, "{wash:?} in {region:?}");
            }
        }
    }
}
