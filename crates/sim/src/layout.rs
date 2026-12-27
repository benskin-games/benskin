//! The streets, the ground and the places of every map: the large town, the other towns and the roads
//! between them.

use crate::{
    map::{Life, Object, Street},
    region::Region,
    warnings::Warned,
};

mod drawn;
mod hills;
mod large_town;
pub(crate) mod quarters;
pub(crate) mod regions;
pub(crate) mod repair_shops;
mod waters;

pub(crate) use hills::HILLS;
pub(crate) use quarters::{Field, QUARTER, Standing};
pub(crate) use regions::hamlets;
pub(crate) use waters::{BEACH, waters};

type Point = (f32, f32);

/// The large power lines of a map, each from its source to its end. Only the large town has any.
pub(crate) fn power_lines(region: Region) -> &'static [Vec<Point>] {
    if region == Region::LargeTown { large_town::power_lines() } else { &[] }
}

/// What warns the drivers of a map. Only the large town has anything.
pub(crate) fn warned(region: Region) -> Option<&'static Warned> {
    (region == Region::LargeTown).then_some(&large_town::WARNED)
}

/// What the quarters of the large town, or the file of another map, put at one spot each.
pub(crate) fn standing(region: Region) -> impl Iterator<Item = Standing> {
    let quarters = large_town::LANDMARKS
        .into_iter()
        .chain(quarters::standing())
        .filter(move |_| region == Region::LargeTown);
    quarters
        .chain(regions::standing(region).iter().copied())
        .chain(repair_shops::standing(region).iter().copied())
}

/// The plants of the fields of a map, whether there is room for them or not.
pub(crate) fn plants(region: Region) -> impl Iterator<Item = Object> {
    let quarters = quarters::plants().filter(move |_| region == Region::LargeTown);
    quarters.chain(regions::fields(region).iter().flat_map(Field::plants))
}

/// The streets of these lanes. Each one knows its lane, and how far along it is.
fn numbered(lanes: Vec<Vec<Street>>) -> Vec<Street> {
    let numbered = (0..).zip(lanes);
    numbered
        .flat_map(|(lane, parts)| {
            let mut before = 0.0;
            parts.into_iter().map(move |part| {
                let part = part.part_of(lane, before);
                before += part.length();
                part
            })
        })
        .collect()
}

/// A lane through these points, one after the other.
fn lane(points: &[Point], quality: f32, life: Life) -> Vec<Street> {
    points.windows(2).map(|ends| Street::new(ends[0], ends[1], quality, life)).collect()
}
