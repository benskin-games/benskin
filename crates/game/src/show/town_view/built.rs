//! What stands on the map.

use benskin_sim::map::Map;
use bevy::prelude::*;

use super::far::{Region, region};
use crate::{
    coats,
    ground::{Shape, Span},
    lamps,
    soup::Soup,
    standing,
    town_look::{BridgeLook, Look},
};

/// Something that stands on the map, where, and its coat if it has one.
pub(super) struct BuiltThing {
    pub(super) look: Look,
    pub(super) place: Transform,
    pub(super) region: Region,
    pub(super) coat: Option<&'static coats::Coat>,
}

/// Everything that stands on the map, plants included, but for the kiosk and the workshop.
pub(super) fn all_things(map: &Map, shape: &Shape) -> Vec<BuiltThing> {
    let buildings = map
        .buildings()
        .into_iter()
        .map(|it| (Look::of(it.kind, it.variant), standing::building(&it, shape)));
    let objects = map
        .objects()
        .into_iter()
        .map(|it| (Look::of_object(it.kind, it.at.into()), standing::object(&it, shape)));
    let lamps = map.lamps().into_iter().map(|it| (Look::Lamp, lamps::place_of(&it, shape)));
    let vehicles = map.vehicles().into_iter().map(|it| {
        let place = standing::vehicle(&it, shape);
        (Look::Vehicle(it.kind), place, coats::coat_of(it.kind, it.variant))
    });
    let bridges = map.waters.bridges.iter().map(|&it| {
        let look = BridgeLook::of(&it);
        (Look::Bridge(look), Span(it, shape.0.deck(&it)).place().with_scale(look.stretched(&it)))
    });
    let quays = map.waters.quays.iter().flat_map(super::quays::parts);
    let all = buildings
        .chain(objects)
        .chain(lamps)
        .chain(bridges)
        .chain(quays)
        .map(|(look, place)| (look, place, None))
        .chain(vehicles);
    all.map(|(look, place, coat)| {
        let region = region(map, place.translation);
        BuiltThing { look, place, region, coat }
    })
    .collect()
}

/// The boxes and the slopes that stand in for this look from far. Those without a colour get this one.
pub(super) fn frame_of(look: Look, plain: [f32; 4]) -> Soup {
    let mut frame = boxed(&look.frame(), plain);
    for (place, size, color) in look.slopes() {
        frame.add(&Soup::boxed(Vec3::ZERO, size, color.to_linear().to_f32_array()), place);
    }
    frame
}

/// Joins these boxes. Those without a colour get this one.
pub(super) fn boxed(boxes: &[(Vec3, Vec3, Option<Color>)], plain: [f32; 4]) -> Soup {
    let mut joined = Soup::default();
    for &(at, size, color) in boxes {
        let color = color.map_or(plain, |it| it.to_linear().to_f32_array());
        joined.add(&Soup::boxed(at, size, color), Transform::IDENTITY);
    }
    joined
}
