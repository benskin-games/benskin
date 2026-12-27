//! What the player sees on the way from one map to the next.

use benskin_sim::region::Region;
use bevy::prelude::*;

use super::{Unit, ready::is_ready, unit};
use crate::{
    bike::Bike,
    ground::Town,
    travel::{CameTo, RodeInto},
};

pub(super) const UNITS: &[Unit] =
    &[unit("arrival", "The name of the town or village, as if the bike just came in", |app, _| {
        app.add_message::<CameTo>()
            .add_message::<RodeInto>()
            .add_systems(Update, arrive.run_if(is_ready));
    })];

/// Says once that the player came to the map of the demo, and to the village where the bike is.
fn arrive(
    town: Res<Town>,
    bike: Single<&Transform, With<Bike>>,
    (mut came, mut rode): (MessageWriter<CameTo>, MessageWriter<RodeInto>),
    mut told: Local<Option<Region>>,
) {
    let region = town.0.region;
    if told.replace(region) != Some(region) {
        came.write(CameTo(region));
        let at = bike.translation;
        let village = region.villages().iter().find(|it| it.area.contains(at.x, at.z));
        rode.write_batch(village.copied().map(RodeInto));
    }
}
