//! The way to another town, with a client and their things on the bike.

use benskin_sim::region::Region;
use bevy::prelude::*;

use crate::{
    bargain::Agreed,
    bike::Bike,
    client::Client,
    ground::Town,
    rides::{GoesTo, Places},
    seeds::{Behaviour, Seeds, dice_at},
};

/// The town where a client goes, or someone who waits. Until they are there, they go to the gate that
/// leads towards it.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub struct Beyond(pub Region);

impl Beyond {
    /// Whether the gate from the map `here` to the map `to` is on the way.
    pub(crate) fn leads(self, here: Region, to: Region) -> bool {
        to == self.0 || to.town_after(here) == Some(self.0)
    }
}

type OnTheWay = (With<Client>, With<Beyond>);

/// On each map, the client names the next place: the gate at the end of the road, and then their new
/// home.
pub(super) fn ride_on(
    mut commands: Commands,
    (town, places, seeds): (Res<Town>, Res<Places>, Res<Seeds>),
    bike: Option<Single<&Transform, With<Bike>>>,
    mut clients: Query<(Entity, &Beyond, &mut Agreed), OnTheWay>,
) {
    let Some(from) = bike.map(|bike| (bike.translation.x, bike.translation.z)) else { return };
    for (client, beyond, mut agreed) in &mut clients {
        let mut client = commands.entity(client);
        let to = if town.0.region == beyond.0 {
            client.remove::<Beyond>();
            let roll = dice_at(seeds.of(Behaviour::Luggage), agreed.metres() as u64).f32();
            places.0.new_in_town(from, roll)
        } else {
            town.0.way_out(beyond.0)
        };
        // Every town has a house near its gate. Without one, the client is there already.
        let to = to.unwrap_or(from);
        let line = places.0.normal_line(from, to);
        agreed.shows(line.into_iter().map(Vec2::from).collect());
        client.insert(GoesTo(to.into()));
    }
}
