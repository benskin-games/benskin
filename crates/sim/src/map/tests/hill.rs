//! The quarter on the hill.

use super::*;

#[test]
fn only_houses_on_a_base_of_stones_stand_on_the_slopes_of_a_hill() {
    let map = map();
    let buildings = map.buildings();
    // The wall around the mast goes into the ground.
    use BuildingKind::{HillHouse, HillMast};
    let is_on_a_slope = |it: &&Building| {
        let ups = it
            .area
            .corners()
            .map(|(x, z)| map.hills.iter().map(|hill| hill.lifts(x, z)).sum::<f32>());
        let (low, high) =
            ups.iter().fold((f32::MAX, 0.0f32), |(low, high), &up| (low.min(up), high.max(up)));
        high - low > crate::map::hill::MOST_FALL
    };
    let steep: Vec<_> = buildings.iter().filter(is_on_a_slope).collect();
    assert!(steep.len() > 80, "{} houses", steep.len());
    let sinks = steep.iter().find(|it| !matches!(it.kind, HillHouse | HillMast));
    assert!(sinks.is_none(), "{sinks:?}");
}

#[test]
fn the_market_of_the_hill_has_its_two_roofs_beside_its_street() {
    let map = map();
    let sheds = map.buildings().into_iter().filter(|it| it.kind == BuildingKind::HillShed);
    let middles: Vec<_> = sheds.map(|it| it.area.middle()).collect();
    assert_eq!(middles.len(), 2);
    let is_near = |place: &crate::map::Place| {
        place.kind == PlaceKind::SmallMarket && middles.iter().all(|&at| apart(at, place.at) < 30.0)
    };
    assert!(map.places.iter().any(is_near));
}
