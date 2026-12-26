//! Clients who look for a clean bike.

use super::*;

fn net(washes: Washes, stays_near: bool) -> i64 {
    let tariffs = Tariffs::shipped().unwrap();
    let care = Care { washes, stays_near };
    average_net(Driver { care, ..Rider::ReadsClues.into() }, &tariffs, DAYS)
}

#[test]
fn a_clean_bike_pays_for_a_driver_who_stays_where_clients_look_at_it() {
    let reads = net(Washes::WhenItPays, true);
    for washes in [Washes::Never, Washes::Always] {
        let reflex = net(washes, true);
        assert!(reflex < reads, "{washes:?} earns {reflex} of {reads}");
    }
    assert!(reads > net(Washes::WhenItPays, false));
}

#[test]
fn washing_the_bike_all_the_time_costs_more_than_it_brings() {
    assert!(net(Washes::Always, false) < net(Washes::Never, false));
}
