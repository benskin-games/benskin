//! Makes the maps, each with what shows behind its gates, and keeps those that the game asks for again.

use std::sync::{Arc, Mutex, PoisonError};

use benskin_sim::{
    map::{Days, Map},
    region::Region,
    relief::Relief,
};
use bevy::prelude::*;

use crate::{
    ground::{Shape, Town},
    street, work,
};

/// The ground of a map, and its shape.
pub(super) type Land = (Map, Relief);

/// A map without what lies behind its gates.
type Alone = (Arc<Map>, Relief);

/// The game keeps so many maps: all of one day, or those around the player on two days.
const KEPT: usize = 8;

/// The maps that the game made last.
static ALONE: Mutex<Vec<(Region, Days, Alone)>> = Mutex::new(Vec::new());

/// The map of this region, with the holes of its roads.
#[must_use]
pub fn land(region: Region) -> Land {
    land_after(region, Days::default())
}

/// The map of this region once the nights of a game have changed it. It shows the ground behind
/// its gates.
pub(super) fn land_after(region: Region, days: Days) -> Land {
    let (map, _) = alone(region, days);
    let next: Vec<_> = map.gates.iter().map(|gate| gate.to).collect();
    let next = work::on_all_cores(&next, |&to| alone(to, days));
    let others: Vec<_> = next.iter().map(|(map, _)| Arc::clone(map)).collect();
    let map = Map::clone(&map).beside(&others);
    let relief_of = |map: &Map| alone(map.region, map.days).1;
    let relief = relief_of(&map).and_behind(map.shown(), relief_of);
    (map, relief)
}

/// One map of this day, which is made once.
fn alone(region: Region, days: Days) -> Alone {
    // Before the first night, the seed of a game changes nothing.
    let days = if days.nights == 0 { Days::default() } else { days };
    let known = || ALONE.lock().unwrap_or_else(PoisonError::into_inner);
    let find = |all: &[(Region, Days, Alone)]| {
        let found = all.iter().find(|it| (it.0, it.1) == (region, days));
        found.map(|it| it.2.clone())
    };
    if let Some(land) = find(&known()) {
        return land;
    }
    let land = if days.nights > 0 {
        let map = Map::clone(&alone(region, Days::default()).0).after(days);
        let relief = street::relief_of(&map);
        (Arc::new(map), relief)
    } else if region == Region::LargeTown {
        (Arc::new(street::map()), street::relief())
    } else {
        let map = Map::of(region, street::SEED);
        let relief = street::relief_of(&map);
        (Arc::new(map), relief)
    };
    // Whoever builds the town asks for these, and may not have the time to wait.
    let _ = land.0.vehicles();
    let mut known = known();
    if find(&known).is_none() {
        if known.len() == KEPT {
            known.remove(0);
        }
        known.push((region, days, land.clone()));
    }
    land
}

/// Starts the game on this map in place of the large town.
pub fn start_on(app: &mut App, region: Region) {
    start_after(app, region, Days::default());
}

/// The same, after the nights of a game.
pub(crate) fn start_after(app: &mut App, region: Region, days: Days) {
    let (map, relief) = land_after(region, days);
    app.insert_resource(Town(map)).insert_resource(Shape(relief));
}

/// The map that someone who works on the game asked for, as in `BENSKIN_MAP=mountain-town`.
#[must_use]
pub fn asked_region() -> Option<Region> {
    let asked = std::env::var("BENSKIN_MAP").ok()?;
    let region = Region::from_key(&asked);
    if region.is_none() {
        let known = Region::ALL.map(Region::key);
        warn!("no map has the name {asked}: choose one of {known:?}");
    }
    region
}
