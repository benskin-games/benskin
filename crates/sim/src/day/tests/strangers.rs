//! Strangers, and the bandits among them.

use super::*;

fn net(trust: Trust) -> i64 {
    let driver = Driver { trust, ..Rider::ReadsClues.into() };
    average_net(driver, &Tariffs::shipped().unwrap(), DAYS)
}

#[test]
fn reading_the_clues_of_a_stranger_beats_every_reflex() {
    let reader = net(Trust::ReadsClues);
    for trust in Trust::ALL.into_iter().filter(|&it| it != Trust::ReadsClues) {
        let other = net(trust);
        assert!(other < reader, "{trust:?} earns {other}, reading the clues earns {reader}");
    }
}
