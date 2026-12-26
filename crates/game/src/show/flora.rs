//! Everything that grows: trees, palms, bushes and the plants of a garden. The game grows them when
//! it starts, from a few numbers for each kind, so they take no download. Each leaf comes from one
//! picture that all plants share, so they also share one material.

use bevy::prelude::*;
use fastrand::Rng;

use benskin_sim::{
    clutter::Clutter,
    map::{Crop, ObjectKind},
};

use crate::{
    patch,
    shade::Tree as Shade,
    town_look::{Look, Tree},
};

mod bark;
mod copse;
mod crown;
mod forest;
mod garden;
mod leafy;
mod leaves;
mod palms;
mod plant;
mod plots;
mod room;
mod sheet;
mod span;
mod trees;

pub(crate) use copse::{Copse, Nursery, Seen};
pub(crate) use forest::{Stand, Thicket};
pub(crate) use leafy::{FloraPlugin, Leafy, PlantPaint};
use plant::Plant;
pub(crate) use room::{Shapes, Solid, as_it_grew};
pub(crate) use sheet::Cell;
pub(crate) use span::Span;

/// How many leaves a plant has.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) enum Detail {
    /// Up close, on a strong computer.
    Best,
    /// Up close.
    Good,
    /// From some way off, and up close on the light levels.
    Some,
    /// From far.
    Far,
}

type Grow = fn(&mut Plant, Detail, &mut Rng);

/// How this look grows, if it is a plant.
fn way_to_grow(look: Look) -> Option<Grow> {
    Some(match look {
        Look::Tree(tree) => match tree {
            Tree::Mango => trees::mango,
            Tree::Almond => trees::almond,
            Tree::Flamboyant => trees::flamboyant,
            Tree::Ashoka => trees::ashoka,
            Tree::Papaya => palms::papaya,
            Tree::Eucalyptus => trees::eucalyptus,
            Tree::Coconut => palms::coconut,
            Tree::Traveller => palms::traveller,
            Tree::Bamboo => garden::bamboo,
            Tree::Maize => garden::maize,
            Tree::Raffia => palms::raffia,
            Tree::Bananas => palms::bananas,
            Tree::Cocoa => trees::cocoa,
            Tree::Cocoyam => garden::cocoyam,
            Tree::Kapok => trees::kapok,
        },
        Look::Object(ObjectKind::LargeTree) => trees::shade_tree,
        Look::Object(ObjectKind::SmallTree) => trees::young_tree,
        Look::Object(ObjectKind::Palm) => palms::palm,
        Look::Object(ObjectKind::BananaPlant) => palms::banana,
        Look::Object(ObjectKind::Bush) => trees::bush,
        Look::Object(ObjectKind::Crop(Crop::Tea)) => garden::tea,
        Look::Object(ObjectKind::Crop(Crop::Coffee)) => trees::coffee,
        Look::Beside(Clutter::Bougainvillea) => trees::bougainvillea,
        _ => return None,
    })
}

fn grown(look: Look, detail: Detail) -> Option<Plant> {
    let grow = way_to_grow(look)?;
    let mut plant = Plant::default();
    grow(&mut plant, detail, &mut Rng::with_seed(7));
    Some(plant)
}

/// The mesh of this plant.
pub(crate) fn mesh(look: Look, detail: Detail) -> Mesh {
    grown(look, detail).unwrap_or_default().mesh()
}

/// The dark patch that this plant leaves on the ground.
pub(crate) async fn patch(look: Look) -> Option<Mesh> {
    patch::patch_under(&Shade::grow(grown(look, Detail::Some)?.faces()).await)
}

#[cfg(test)]
mod tests;
