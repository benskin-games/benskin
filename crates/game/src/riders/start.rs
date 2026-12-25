//! Who rides and waits on a map when the player comes to it.

use benskin_sim::{region::Region, traffic::Manner};
use bevy::prelude::*;

use super::{END, Far, RidersRoad, Traffic, Waving, from_the_front, the_same_way};
use crate::ground::{Shape, Town};

/// The riders ride where the main street of the map is. Whoever starts the game says it for the large
/// town.
pub(super) fn measure_the_road(
    town: Res<Town>,
    mut last: Local<Region>,
    mut road: ResMut<RidersRoad>,
) {
    let region = town.0.region;
    if std::mem::replace(&mut *last, region) == region {
        return;
    }
    let ends = town.0.main_street().filter(|_| region != Region::LargeTown);
    *road = ends.map_or_else(RidersRoad::default, |(far, near)| RidersRoad {
        far: far + 10.0,
        near: near - 10.0,
        around_the_player: true,
    });
}

/// Nobody rides, and nobody waits beside the street, on a map without a main street.
pub(super) fn spawn(
    mut commands: Commands,
    traffic: Res<Traffic>,
    (shape, town): (Res<Shape>, Res<Town>),
    road: Res<RidersRoad>,
) {
    if town.0.main_street().is_none() {
        return;
    }
    let (far, near) = (road.far.max(-END), road.near.min(END));
    let count = u32::from(traffic.from_the_front);
    for number in 0..count {
        let z = -END * (number + 1) as f32 / count as f32;
        let rider = from_the_front(&shape, traffic.seed, number, z.max(far));
        commands.spawn((rider, Far));
    }
    for number in 0..traffic.same_way {
        let pair = f32::from(number / 2);
        let (manner, z) = if number.is_multiple_of(2) {
            (load(traffic.seed, number), -45.0 - 70.0 * pair)
        } else {
            (Manner::Hurried, 60.0 + 70.0 * pair)
        };
        let number = count + u32::from(number);
        let z = z.clamp(far, near);
        commands.spawn((the_same_way(&shape, manner, traffic.seed, number, z), Far));
    }
    for number in 0..u32::from(traffic.clients) {
        let client = Waving { number, turn: 0, away: None };
        let place = client.place(&traffic, &shape, (far, near));
        let who = client.who(&traffic);
        commands.spawn((Name::new("Waving client"), client, who, place, Visibility::default()));
    }
}

fn load(seed: u64, number: u8) -> Manner {
    const LOADS: [Manner; 3] = [Manner::ThreeClients, Manner::WithMattress, Manner::WithGoat];
    LOADS[((seed + u64::from(number / 2)) % 3) as usize]
}
