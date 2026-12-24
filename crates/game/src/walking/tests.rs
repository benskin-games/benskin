use super::*;

#[test]
fn a_goat_walks_across_the_street_and_runs_when_bumped() {
    assert_eq!(Model::Goat.movement(1.2).map(|it| it.0), Some("walk"));
    assert_eq!(Model::Goat.movement(6.0).map(|it| it.0), Some("run"));
}

#[test]
fn those_who_stand_look_around_or_peck_and_the_pusher_stops_in_his_step() {
    assert_eq!(Model::Zebu.movement(0.0), Some(("idle", 1.0)));
    assert_eq!(Model::Hen.movement(0.0), Some(("peck", 1.0)));
    assert_eq!(Model::Pusher.movement(0.0), Some(("push", 0.0)));
}

#[test]
fn a_movement_plays_faster_for_someone_who_goes_faster() {
    let pace = |speed| Model::Zebu.movement(speed).map_or(0.0, |it| it.1);
    assert!((pace(1.25 * ZEBU) - 1.0).abs() < 1e-6 && pace(1.5) > pace(1.0));
}
