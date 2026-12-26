//! People who move house with everything they have.

use super::*;

fn net(moves: Moves) -> i64 {
    let tariffs = Tariffs::shipped().unwrap();
    average_net(Driver { moves, ..Rider::ReadsClues.into() }, &tariffs, DAYS)
}

#[test]
fn a_driver_who_looks_back_at_the_load_earns_more_than_any_reflex() {
    let looks = net(Moves::LooksBack);
    for moves in [Moves::Never, Moves::RushesOn, Moves::TiesOften] {
        let reflex = net(moves);
        assert!(reflex < looks, "{moves:?} earns {reflex}, looking back {looks}");
    }
}

#[test]
fn a_move_takes_the_time_of_several_rides() {
    let tariffs = Tariffs::shipped().unwrap();
    let rides = |moves| -> u32 {
        let driver = Driver { moves, ..Rider::ReadsClues.into() };
        (0..500).map(|seed| play(driver, &tariffs, seed).rides).sum()
    };
    assert!(rides(Moves::LooksBack) < rides(Moves::Never));
}
