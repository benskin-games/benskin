//! A second client, who waves while the first one is on board.

use super::*;

fn net(second: SecondClient) -> i64 {
    let tariffs = Tariffs::shipped().unwrap();
    average_net(Driver { second, ..Rider::ReadsClues.into() }, &tariffs, DAYS)
}

#[test]
fn choosing_whom_to_take_along_beats_taking_everyone_and_taking_nobody() {
    let chosen = net(SecondClient::WhenItFits);
    for second in [SecondClient::Never, SecondClient::Always] {
        let reflex = net(second);
        assert!(0 < reflex && reflex * 100 <= chosen * 85, "{second:?} earns {reflex} of {chosen}");
    }
}

#[test]
fn a_second_client_takes_time_from_the_other_rides() {
    let tariffs = Tariffs::shipped().unwrap();
    let rides = |second| -> u32 {
        let driver = Driver { second, ..Rider::ReadsClues.into() };
        (0..500).map(|seed| play(driver, &tariffs, seed).rides).sum()
    };
    assert!(rides(SecondClient::Always) < rides(SecondClient::Never));
}

#[test]
fn reading_the_officers_still_pays_with_two_clients() {
    let tariffs = Tariffs::shipped().unwrap();
    let net = |rider| {
        let driver = Driver { second: SecondClient::WhenItFits, ..Driver::from(rider) };
        average_net(driver, &tariffs, DAYS)
    };
    let reader = net(Rider::ReadsClues);
    for rider in REFLEXES {
        assert!(net(rider) < reader, "{rider:?} earns {}, reading earns {reader}", net(rider));
    }
}
