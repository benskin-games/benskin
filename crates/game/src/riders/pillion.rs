//! The client whom another rider takes: they walk to the bike while the two bargain, and ride away on it. The
//! player sees where they go. `show/pillion_view.rs` puts them on the seat.

use bevy::prelude::*;

use super::{
    Far, OtherRider,
    clients::{NEXT_TO, Waving, is_on_the_main_street},
};
use crate::{bike::Bike, bystanders::Astray, client, ground::Shape, rides, second_client::Seats};

/// How fast they go to the bike, in metres per second: they are there when the bargain ends.
const WALKS: f32 = 1.7;
/// Where they stand beside the bike, from its middle, in metres.
const BESIDE: f32 = 0.75;
/// This near to a place they are there, in metres.
const THERE: f32 = 0.02;

/// A client who sits behind another rider.
#[derive(Component, Debug, Clone, Copy, PartialEq)]
pub struct RidesWith {
    /// The bike of the rider.
    pub bike: Entity,
    /// Where the client got on.
    pub from: Vec3,
}

/// Where a client waited before they walked to a bike.
#[derive(Component, Debug, Clone, Copy, PartialEq)]
pub(super) struct StoodAt(f32);

type WhoWaits<'w, 's> = Query<
    'w,
    's,
    (Entity, &'static Waving, &'static mut Transform, Option<&'static StoodAt>),
    (Without<OtherRider>, Without<Astray>),
>;

type PlayersBike = (With<Bike>, Without<Waving>);

/// The client nearest to a rider who bargains goes across the road to the bike. When the rider leaves without
/// them, they go back. Whoever can get on the player's bike stands still for it.
pub(super) fn walk_to_the_bike(
    mut commands: Commands,
    (time, shape): (Res<Time>, Res<Shape>),
    riders: Query<(&OtherRider, &Transform), Without<Far>>,
    (player, seats): (Query<&Transform, PlayersBike>, Seats),
    mut clients: WhoWaits,
) {
    let step = WALKS * time.delta_secs();
    let bikes: Vec<Vec3> =
        riders.iter().filter(|it| it.0.bargains()).map(|it| it.1.translation).collect();
    for (entity, client, mut place, stood) in &mut clients {
        if bikes.is_empty() && stood.is_none() || !client.waits() || !is_on_the_main_street(&place)
        {
            continue;
        }
        let here = place.translation;
        if seats.has_a_free_one()
            && player.iter().any(|it| it.translation.distance(here) < rides::NEXT_TO)
        {
            continue;
        }
        let away = |bike: &&Vec3| (bike.z - here.z).abs();
        let bike = bikes
            .iter()
            .filter(|bike| away(bike) < NEXT_TO)
            .min_by(|one, other| away(one).total_cmp(&away(other)));
        let to = match (bike, stood) {
            // From the side where they are.
            (Some(bike), _) => bike.x + BESIDE.copysign(here.x - bike.x),
            (None, Some(stood)) => stood.0,
            (None, None) => continue,
        };
        if stood.is_none() {
            commands.entity(entity).insert(StoodAt(here.x));
        }
        let x = here.x + (to - here.x).clamp(-step, step);
        place.translation = Vec3::new(x, shape.0.height(x, here.z) + client::SIZE.y / 2.0, here.z);
        if bike.is_none() && (to - x).abs() < THERE {
            commands.entity(entity).remove::<StoodAt>();
        }
    }
}
