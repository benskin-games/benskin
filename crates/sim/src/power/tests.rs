use super::*;
use crate::{
    cars::lanes,
    map::{HALF_WIDTH, Life},
    region::Region,
};

/// The least free way that a bike needs beside a low wire.
const FREE_WAY: f32 = 2.0;

fn town() -> (Map, Network) {
    let map = Map::first(21);
    let network = Network::of(&map);
    (map, network)
}

fn points(network: &Network, cable: &Cable) -> [[f32; 3]; POINTS] {
    let [one, other] = network.ends(cable);
    hang(one, other, cable.length)
}

fn of_kind(network: &Network, kind: CableKind) -> impl Iterator<Item = &Cable> {
    network.cables.iter().filter(move |it| it.kind == kind)
}

#[test]
fn a_town_has_lines_wires_to_its_houses_and_some_low_wires() {
    let (_, network) = town();
    let count = |kind| of_kind(&network, kind).count();
    assert!(count(CableKind::Line) > 250, "{}", count(CableKind::Line));
    assert!(count(CableKind::Service) > 300, "{}", count(CableKind::Service));
    // A larger town has more of them, but never one at every corner.
    let low = count(CableKind::Low);
    assert!(low >= 8 && 12 * low < network.poles.len(), "{low} of {}", network.poles.len());
}

#[test]
fn the_same_map_gives_the_same_network() {
    let (map, network) = town();
    assert_eq!(Network::of(&map), network);
}

#[test]
fn almost_every_pole_has_a_line() {
    let (_, network) = town();
    let alone = |pole: &usize| network.cables_of(*pole).all(|it| it.kind != CableKind::Line);
    let alone = (0..network.poles.len()).filter(alone).count();
    assert!(20 * alone < network.poles.len(), "{alone} of {}", network.poles.len());
}

#[test]
fn the_lines_are_high_enough_for_everyone() {
    let (_, network) = town();
    for line in of_kind(&network, CableKind::Line) {
        assert!(points(&network, line).iter().all(|it| it[1] > 5.0), "{line:?}");
    }
}

#[test]
fn a_low_wire_stops_a_driver_on_one_side_and_leaves_the_side_of_its_pole_free() {
    let (map, network) = town();
    for low in of_kind(&network, CableKind::Low) {
        let pole = network.poles[low.from].at;
        let street = map
            .streets
            .iter()
            .find(|it| {
                let place = it.locate(pole.0, pole.1);
                place.beyond == 0.0 && (place.across - crate::map::POLE_ASIDE).abs() < 0.05
            })
            .unwrap();
        let [one, other] = network.ends(low);
        let across = |it: [f32; 3]| street.locate(it[0], it[2]).across;
        // Its height over the road, this far from the middle.
        let height = |at: f32| {
            let share = (across(one) - at) / (across(one) - across(other));
            let points = points(&network, low);
            let place = share * (POINTS - 1) as f32;
            let (left, part) = (place as usize, place.fract());
            points[left][1] + (points[left + 1][1] - points[left][1]) * part
        };
        assert!(height(-1.5) < IN_THE_WAY, "{low:?}");
        assert!(height(HALF_WIDTH + 1.0 - FREE_WAY) > IN_THE_WAY + 0.2, "{low:?}");
        assert!(!street.main && street.life != Life::Axis, "a car would meet {low:?}");
    }
}

#[test]
fn a_hanging_cable_keeps_its_ends_and_its_length() {
    let (one, other) = ([0.0, 7.0, 0.0], [30.0, 6.0, 5.0]);
    let points = hang(one, other, 31.0);
    assert_eq!((points[0], points[POINTS - 1]), (one, other));
    let walked: f32 = points.windows(2).map(|two| apart(two[0], two[1])).sum();
    assert!((walked - 31.0).abs() < 0.1, "{walked}");
}

#[test]
fn a_cable_that_is_too_short_is_straight() {
    let middle = hang([0.0, 4.0, 0.0], [10.0, 2.0, 0.0], 5.0)[POINTS / 2];
    assert_eq!(middle, [5.0, 3.0, 0.0]);
}

#[test]
fn a_line_comes_down_on_the_road_with_its_pole() {
    let (_, network) = town();
    let line = of_kind(&network, CableKind::Line).next().unwrap();
    let [mut top, other] = network.ends(line);
    top[1] = 0.2;
    let down = hang(top, other, line.length);
    assert!(down.iter().filter(|it| it[1] < IN_THE_WAY).count() >= 3, "{down:?}");
}

#[test]
fn no_low_wire_holds_up_the_cars() {
    for region in Region::ALL {
        let map = Map::of(region, 21);
        let (network, lanes) = (Network::of(&map), lanes(&map));
        for low in of_kind(&network, CableKind::Low) {
            for [x, height, z] in points(&network, low) {
                let is_over = lanes.iter().any(|it| it.locate((x, z)).1 < 1.5);
                assert!(
                    !is_over || height > 3.2,
                    "{region:?}: {height} m over the cars at {x}, {z}"
                );
            }
        }
    }
}
