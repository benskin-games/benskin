//! The other riders, who want the same clients.

use super::*;
use crate::colleagues::{Deed, Opinion};

const RUNS: u32 = 100;
const MONTH: u32 = 30;

fn with(manners: Manners) -> Driver {
    Driver { manners, ..Rider::ReadsClues.into() }
}

#[test]
fn always_racing_and_always_giving_way_both_earn_less_than_reading_the_road() {
    let tariffs = Tariffs::shipped().unwrap();
    let net = |manners| average_net_in_a_row(with(manners), &tariffs, RUNS, MONTH);
    let [reads, races, yields] = Manners::ALL.map(net);
    assert!(reads > 0 && races * 100 <= reads * 90, "{races} always racing, {reads} reading");
    assert!(yields * 100 <= reads * 90, "{yields} always giving way, {reads} reading");
}

#[test]
fn a_month_makes_a_colleague_of_a_fair_driver_and_a_rival_of_a_racer() {
    let tariffs = Tariffs::shipped().unwrap();
    let ends = |manners, opinion| {
        let last = |run: u64| play_in_a_row(with(manners), &tariffs, run * 100, MONTH).pop();
        (0..50).filter_map(last).filter(|day| day.respect.opinion() == opinion).count()
    };
    let fair = ends(Manners::AlwaysGivesWay, Opinion::Colleague);
    assert_eq!(fair, 50);
    assert_eq!(ends(Manners::AlwaysRaces, Opinion::Rival), 50);
    let reader = ends(Manners::ReadsTheRoad, Opinion::Colleague);
    assert!(reader >= 40, "{reader} of 50 readers are colleagues");
}

#[test]
fn what_the_others_think_is_worth_money_the_next_morning() {
    let tariffs = Tariffs::shipped().unwrap();
    let net = |deed| {
        let respect = [deed; 10].into_iter().fold(Respect::default(), Respect::after);
        average_net(Driver { respect, ..Rider::ReadsClues.into() }, &tariffs, DAYS)
    };
    let (colleague, rival) = (net(Deed::Helped), net(Deed::Stole));
    assert!(colleague > rival, "{colleague} as a colleague, {rival} as a rival");
}
