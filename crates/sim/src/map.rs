//! The map: places, and the streets inside and between them.
//!
//! Everything that needs to know where a street goes reads this list: the ground, the houses, and
//! later the mini-map, the fares and the choice of a destination. `x` goes to the right of a rider
//! who leaves the first place, and `z` goes back. Lengths are in metres.

use fastrand::Rng;

use crate::{
    hazard::Source,
    layout,
    region::{Gate, Region},
    runaway::Bounds,
    shortcut::{self, Shortcut},
    soil::{Soil, Soils},
};

mod area;
mod beside;
mod building;
mod bump;
mod lamp;
mod landmark;
mod life;
mod object;
mod street;
mod ways;

pub use area::{Area, Lot};
pub use building::{Building, BuildingKind};
pub use bump::{BumpKind, Pit, SpeedBump};
pub use lamp::{LAMP_SPACING, StreetLamp};
pub use life::Life;
pub use object::{Object, ObjectKind, Vehicle, VehicleKind};
use street::{ON_IT, SETBACK, apart};
pub use street::{OnStreet, Street};

/// The quality of a street that nobody looked after since long ago: patches of asphalt and ruts.
pub const WORN: f32 = 0.4;
/// Half the width of a street that cars use, without its sides.
pub const HALF_WIDTH: f32 = 4.0;
/// Over how many metres the quality goes from that of one street to that of the next.
pub const QUALITY_CHANGES_OVER: f32 = 40.0;
/// Free ground between two houses.
pub(crate) const PASSAGE: f32 = 2.5;
/// From the middle of the main street, and of the smaller ones, to a vehicle that stands beside it.
/// Lamps, poles and houses keep their place, and the asphalt stays free.
pub(crate) const PARKED: (f32, f32) = (9.0, 5.25);
/// Where a driver deposits money in the large town. It is off the road on purpose: a deposit costs a detour.
pub const KIOSK: (f32, f32) = (16.0, -137.0);
/// Where a driver repairs the bike in the large town: after the worst potholes, and off the road like the kiosk.
pub const WORKSHOP: (f32, f32) = (-16.0, -240.0);
/// Free ground around each of the two, on each side of its middle: up to the road, and so that a
/// bike can turn.
pub(crate) const AROUND_A_STOP: (f32, f32) = (8.0, 5.0);
/// A runner stays this close to the middle of the main street, in metres.
const RUNS_BESIDE: f32 = 12.0;
/// How close to the end of a street a runner goes, in metres.
const RUNS_UP_TO: f32 = 10.0;

/// What kind of place it is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum PlaceKind {
    /// The middle of the map: the repair shop and the counter.
    Crossroads,
    /// Where uniformed men may stop riders, on a road between two neighbourhoods.
    PoliceCheck,
    /// The market, in the south.
    Market,
    /// Where the buses from other towns stop.
    BusStation,
    /// Villas along smooth streets.
    HousingEstate,
    /// Low wet ground, with houses on posts.
    Lowland,
    /// Many small houses close to each other, on a hill.
    Hill,
    /// Lecture halls between lawns.
    University,
    /// Large buildings of the state, along avenues.
    Ministries,
    /// Warehouses and a brewery.
    Factories,
    /// Where the matches are.
    Stadium,
    /// Banana and cocoa.
    Plantation,
    /// Houses beside the lake.
    FishingVillage,
    /// Some traders in the middle of a quarter.
    SmallMarket,
    /// Where people sell pigs, goats and zebus.
    CattleMarket,
    /// Where the road to the other towns leaves the map.
    Toll,
}

/// A place that has a name on the map.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Place {
    /// What it is.
    pub kind: PlaceKind,
    /// Its middle.
    pub at: (f32, f32),
}

/// How the streets of a neighbourhood lie.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Layout {
    /// Nobody planned it: lanes that bend, and some that end between the houses.
    Winding,
    /// Straight roads that somebody planned, with crooked lanes between them.
    Mixed,
    /// A new quarter: straight streets, all across each other.
    Grid,
}

/// A neighbourhood.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Zone {
    /// Its ground.
    pub area: Area,
    /// How its streets lie.
    pub layout: Layout,
    /// The earth it stands on.
    pub soil: Soil,
}

/// The whole map.
#[derive(Debug, Clone, PartialEq)]
pub struct Map {
    /// Which one of the maps of the game it is.
    pub region: Region,
    /// The same seed always gives the same map.
    pub seed: u32,
    /// The neighbourhoods. Each has its own kind of streets.
    pub zones: Vec<Zone>,
    /// The ground that a rider can reach: the neighbourhoods, then the two sides of the main
    /// street. Two of these areas may overlap.
    pub ground: Vec<Area>,
    /// The places with a name.
    pub places: Vec<Place>,
    /// Every street. The main ones come first.
    pub streets: Vec<Street>,
    /// How many of them belong to the first three neighbourhoods. What stands beside those was there
    /// before the others: no newer street moves it.
    pub first_streets: usize,
    /// How many belong to the first seven. What stands beside each later one has random numbers of its
    /// own, so that a change in one quarter moves no house of another.
    pub older_streets: usize,
    /// The crossroads with street lamps on two corners.
    pub lit: Vec<(f32, f32)>,
    /// The speed bumps: before crossings, beside homes, and where a fast road meets a place.
    pub bumps: Vec<SpeedBump>,
    /// The ways between two streets that are not streets, through yards and a veranda.
    pub shortcuts: Vec<Shortcut>,
    /// Where a road goes on to another map.
    pub gates: Vec<Gate>,
    /// Where a driver deposits money, if anywhere. It looks towards the lowest `x`.
    pub kiosk: Option<(f32, f32)>,
    /// Where a driver repairs the bike, if anywhere. It looks towards the highest `x`.
    pub workshop: Option<(f32, f32)>,
}

/// Half the width of the ground on the two sides of the main street and of the road out.
pub const STRIP: f32 = 30.0;

impl Map {
    /// The map of this region. The same seed always gives the same one.
    #[must_use]
    pub fn of(region: Region, seed: u32) -> Self {
        layout::regions::map(region, seed).unwrap_or_else(|| Self::first(seed))
    }

    /// The kiosk and the workshop, where the map has them: the ground around both stays free.
    pub(crate) fn counters(&self) -> impl Iterator<Item = (f32, f32)> + Clone + use<> {
        self.kiosk.into_iter().chain(self.workshop)
    }

    /// The whole large town: the crossroads neighbourhood, the others around it, and the roads between
    /// them.
    #[must_use]
    pub fn first(seed: u32) -> Self {
        let laid = |x, z, is_across| SpeedBump { kind: BumpKind::Laid, at: (x, z), is_across };
        let zones = layout::zones(seed);
        let mut ground: Vec<Area> = zones.iter().map(|zone| zone.area).collect();
        ground.push(Area { low: (-STRIP, -860.0), high: (STRIP, 300.0) });
        ground.extend(layout::open_land());
        let (streets, [first_streets, older_streets]) = layout::streets(seed);
        let mut places = vec![
            Place { kind: PlaceKind::Crossroads, at: (0.0, -150.0) },
            Place { kind: PlaceKind::PoliceCheck, at: (0.0, -470.0) },
        ];
        places.extend(layout::places(seed));
        let mut map = Self {
            region: Region::LargeTown,
            seed,
            zones,
            ground,
            places,
            streets,
            first_streets,
            older_streets,
            lit: vec![
                (0.0, -150.0),
                (0.0, 90.0),
                (120.0, -150.0),
                (320.0, -30.0),
                (320.0, 90.0),
                (0.0, 430.0),
                (0.0, -1010.0),
            ],
            bumps: vec![
                // The people of the main street built two, before the traders' lane and the axis.
                SpeedBump::built(-60.0),
                SpeedBump::built(-130.0),
                // The two ends of the good road out.
                SpeedBump::built(-345.0),
                SpeedBump::built(-595.0),
                // The heavy axis, before each crossing.
                laid(-100.0, -150.0, true),
                laid(-22.0, -150.0, true),
                laid(22.0, -150.0, true),
                laid(100.0, -150.0, true),
                // The street of houses.
                laid(120.0, 30.0, false),
                laid(120.0, -45.0, false),
                // The estate, where the good road goes through it.
                laid(760.0, -430.0, false),
                laid(760.0, -590.0, false),
            ],
            shortcuts: Vec::new(),
            gates: vec![layout::gate()],
            kiosk: Some(KIOSK),
            workshop: Some(WORKSHOP),
        };
        // They go where the houses leave room.
        map.shortcuts = shortcut::places::find(&map);
        map
    }

    /// Where each kind of earth lies. Outside the neighbourhoods, the nearest one goes on.
    #[must_use]
    pub fn soils(&self) -> Soils {
        Soils::new(self.zones.iter().map(|zone| (zone.area, zone.soil)))
    }

    /// The large power lines, each from its source to its end. The first ones start at the power
    /// station. Only the large town has any.
    #[must_use]
    pub fn power_lines(&self) -> &'static [&'static [(f32, f32)]] {
        if self.region == Region::LargeTown { layout::power_lines() } else { &[] }
    }

    /// The two ends of the main street along `z`, the lowest one first. It always lies at `x` 0.
    #[must_use]
    pub fn main_street(&self) -> Option<(f32, f32)> {
        let main = self.streets.iter().filter(|street| street.main);
        main.map(|it| (it.from.1.min(it.to.1), it.from.1.max(it.to.1)))
            .reduce(|one, other| (one.0.min(other.0), one.1.max(other.1)))
    }

    /// Every place where people sell goods or animals. A client with a load can wait there.
    pub fn markets(&self) -> impl Iterator<Item = &Place> {
        use PlaceKind::{CattleMarket, Market, SmallMarket};
        self.places.iter().filter(|it| matches!(it.kind, Market | SmallMarket | CattleMarket))
    }

    /// Whether `x`, `z` is on ground that a rider can reach.
    #[must_use]
    pub fn has_ground(&self, x: f32, z: f32) -> bool {
        self.ground.iter().any(|area| area.contains(x, z))
    }

    /// The state of the road at `x`, `z`. It changes over some metres from one street to the
    /// next, without a step. Away from every street, the ground is as worn as an old street.
    #[must_use]
    pub fn quality(&self, x: f32, z: f32) -> f32 {
        quality(&self.streets, x, z)
    }

    /// Whether `x`, `z` is in a neighbourhood, and not only beside the road out of it.
    #[must_use]
    pub fn is_in_a_zone(&self, x: f32, z: f32) -> bool {
        self.zones.iter().any(|zone| zone.area.contains(x, z))
    }

    /// The border of the ground, as straight lines from one corner to the next.
    #[must_use]
    pub fn outline(&self) -> Vec<((f32, f32), (f32, f32))> {
        let mut lines = Vec::new();
        for area in &self.ground {
            let ((left, back), (right, front)) = (area.low, area.high);
            // Each side, with a point just outside it.
            for (x, outside) in [(left, left - 0.01), (right, right + 0.01)] {
                let hidden = self.hidden(back, front, |other| {
                    (other.low.0 < outside && outside < other.high.0)
                        .then_some((other.low.1, other.high.1))
                });
                lines.extend(hidden.into_iter().map(|(from, to)| ((x, from), (x, to))));
            }
            for (z, outside) in [(back, back - 0.01), (front, front + 0.01)] {
                let hidden = self.hidden(left, right, |other| {
                    (other.low.1 < outside && outside < other.high.1)
                        .then_some((other.low.0, other.high.0))
                });
                lines.extend(hidden.into_iter().map(|(from, to)| ((from, z), (to, z))));
            }
        }
        lines
    }

    /// Where someone who runs away at `x`, `z` can go: along the nearest street, between the
    /// houses.
    #[must_use]
    pub fn open_street(&self, x: f32, z: f32) -> Bounds {
        let far = |street: &Street| {
            let place = street.locate(x, z);
            let far = place.across.abs().max(place.beyond);
            // Where a lane leaves the main street, a runner stays on the main street.
            if street.main && far < RUNS_BESIDE { 0.0 } else { far }
        };
        let nearest = self.streets.iter().min_by(|one, other| far(one).total_cmp(&far(other)));
        let Some(nearest) = nearest else {
            let half = (f32::MAX, f32::MAX);
            return Bounds { middle: (x, z), half, ahead: (1.0, 0.0) };
        };
        // The main streets follow each other.
        let mut same: Vec<&Street> = vec![nearest];
        if nearest.main {
            same.extend(self.streets.iter().filter(|street| street.main));
        }
        // They turn back before the end of a street, but not where a lane bends.
        let end = |end: (f32, f32), side: f32| {
            let goes_on = |it: &&Street| it.lane == nearest.lane && it.arms(end) == 1;
            let bends = self.streets.iter().filter(goes_on).count() > 1;
            nearest.locate(end.0, end.1).along + if bends { 0.0 } else { side * RUNS_UP_TO }
        };
        let ends = || same.iter().flat_map(|street| [street.from, street.to]);
        let first = ends().map(|it| end(it, 1.0)).fold(f32::MAX, f32::min);
        let last = ends().map(|it| end(it, -1.0)).fold(f32::MIN, f32::max);
        let half_width = if nearest.main { RUNS_BESIDE } else { SETBACK };
        Bounds {
            middle: nearest.point(f32::midpoint(first, last), 0.0),
            half: ((last - first) / 2.0, half_width),
            ahead: nearest.ahead,
        }
    }

    /// The holes of every street but those of `skipped` areas: more of them on a worse road.
    #[must_use]
    pub fn pits(&self, skipped: &[Area]) -> Vec<Pit> {
        let mut rng = Rng::with_seed(u64::from(self.seed) ^ 0x9175);
        let crossings = self.crossings();
        let mut pits = Vec::new();
        for street in &self.streets {
            let steps = (street.length() / 12.0) as u16;
            // A rare hole even on the best road.
            let chance = 0.03 + 0.5 * (1.0 - street.quality).powi(2);
            for step in 1..steps {
                let along = street.length() * f32::from(step) / f32::from(steps);
                let dug = rng.f32() < chance;
                // Rain fills many holes that are dry on other days.
                let water = match rng.f32() / (1.0 - street.quality) {
                    ..0.15 => Some(Source::Lasting),
                    0.15..0.75 => Some(Source::Rain),
                    _ => None,
                };
                let across = 1.8 * (2.0 * rng.f32() - 1.0);
                let at = street.point(along, across);
                let near = |other: &(f32, f32)| (other.0 - at.0).hypot(other.1 - at.1) < 12.0;
                let free = !crossings.iter().any(near)
                    && skipped.iter().all(|area| !area.contains(at.0, at.1));
                if dug && free {
                    pits.push(Pit { at, water });
                }
            }
        }
        pits
    }
}

/// The quality of the road at `x`, `z` with these streets, the main ones first.
pub(crate) fn quality(streets: &[Street], x: f32, z: f32) -> f32 {
    let mut quality = WORN;
    let mut main_road: f32 = 0.0;
    for street in streets.iter().filter(|street| street.main) {
        let place = street.locate(x, z);
        let near = 1.0 - smooth(HALF_WIDTH + 1.0, HALF_WIDTH + 8.0, place.across.abs());
        // Two main streets that follow each other share the metres where one becomes the other.
        let half = QUALITY_CHANGES_OVER / 2.0;
        let inside = place.along.min(street.length() - place.along).max(0.0);
        let here = smooth(-half, half, inside - place.beyond);
        quality += (street.quality - WORN) * near * here;
        // Another street may go on from the end of the last one.
        main_road = main_road.max(near * (1.0 - smooth(0.0, half, place.beyond)));
    }
    for street in streets.iter().filter(|street| !street.main) {
        let place = street.locate(x, z);
        let near = 1.0 - smooth(HALF_WIDTH, HALF_WIDTH + 4.0, place.across.abs().max(place.beyond));
        quality += (street.quality - quality) * near * (1.0 - main_road);
    }
    quality
}

/// Whether the whole lot is on this ground.
fn holds(ground: &Area, lot: &Lot) -> bool {
    lot.corners().iter().all(|&(x, z)| ground.contains(x, z))
}

/// 0 up to `from`, 1 after `to`, and a smooth slope in between.
pub(crate) fn smooth(from: f32, to: f32, value: f32) -> f32 {
    let share = ((value - from) / (to - from)).clamp(0.0, 1.0);
    share * share * share * (share * (share * 6.0 - 15.0) + 10.0)
}

#[cfg(test)]
mod tests;
