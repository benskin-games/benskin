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
