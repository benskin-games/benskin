//! What a ride to another map tells the rest of the game.

use super::*;

#[test]
fn only_a_ride_through_a_gate_tells_where_the_player_came_to() {
    #[derive(Resource, Default)]
    struct Told(Vec<Region>);
    let mut app = game();
    app.init_resource::<Told>().add_systems(
        Last,
        |mut came: MessageReader<CameTo>, mut told: ResMut<Told>| {
            told.0.extend(came.read().map(|it| it.0));
        },
    );
    ride_through_the_gate(&mut app, Region::FirstRoad);
    ride_through_the_gate(&mut app, Region::MountainTown);
    open_on(app.world_mut(), Region::MarketTown);
    (0..5).for_each(|_| app.update());
    assert_eq!(app.world().resource::<Told>().0, [Region::FirstRoad, Region::MountainTown]);
}

/// Without ground there, the bike would fall for ever.
#[test]
fn every_map_has_ground_where_a_rider_comes_to_it() {
    for region in Region::ALL {
        let map = Map::of(region, street::SEED);
        let shape = Shape(benskin_sim::relief::Relief::of(&map));
        let from = map.gates.iter().map(|gate| Some(gate.to));
        for from in from.chain([None]) {
            let at = first_place(&map, &shape, from).translation;
            assert!(map.has_ground(at.x, at.z), "{region:?} from {from:?}: no ground at {at}");
        }
    }
}
