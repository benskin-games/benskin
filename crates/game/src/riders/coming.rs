//! Who is on the street when a game opens.

use benskin_sim::traffic::Manner;
use bevy::prelude::*;

use super::{END, Far, OtherRider, Traffic, Waving, moto_taxi};
use crate::{
    ground::Shape,
    seeds::{Behaviour, Seeds},
};

/// The riders of a game start at one of this many places in the row of bikes and clothes.
const LOOKS: u64 = 64;

type Anyone = Or<(With<OtherRider>, With<Waving>)>;

/// In another game, other people are on the street.
pub(super) fn clear(mut commands: Commands, people: Query<Entity, Anyone>) {
    people.iter().for_each(|it| commands.entity(it).despawn());
}

pub(super) fn spawn(
    mut commands: Commands,
    (traffic, seeds): (Res<Traffic>, Res<Seeds>),
    shape: Res<Shape>,
) {
    let seed = seeds.with(Behaviour::Riders, traffic.seed);
    let looks = (seeds.of(Behaviour::RiderLooks) % LOOKS) as u32;
    let count = u32::from(traffic.from_the_front);
    for number in 0..count {
        let z = -END * (number + 1) as f32 / count as f32;
        let rider = OtherRider::new(Manner::Ordinary, seed, number, 0, 1.0);
        commands.spawn((moto_taxi(&shape, rider, number + looks, z), Far));
    }
    for number in 0..traffic.same_way {
        let pair = f32::from(number / 2);
        let (manner, z) = if number.is_multiple_of(2) {
            (load(seed, number), -45.0 - 70.0 * pair)
        } else {
            (Manner::Hurried, 60.0 + 70.0 * pair)
        };
        let number = count + u32::from(number);
        let rider = OtherRider::new(manner, seed, number, 0, -1.0);
        commands.spawn((moto_taxi(&shape, rider, number + looks, z.min(END)), Far));
    }
    let clients = seeds.with(Behaviour::Clients, traffic.seed);
    for number in 0..u32::from(traffic.clients) {
        let client = Waving { number, turn: 0, away: None };
        let place = client.place(&traffic, clients, &shape, (-END, END));
        let who = client.who(&traffic, clients);
        commands.spawn((Name::new("Waving client"), client, who, place, Visibility::default()));
    }
}

fn load(seed: u64, number: u8) -> Manner {
    const LOADS: [Manner; 3] = [Manner::ThreeClients, Manner::WithMattress, Manner::WithGoat];
    LOADS[((seed % 3 + u64::from(number / 2)) % 3) as usize]
}
