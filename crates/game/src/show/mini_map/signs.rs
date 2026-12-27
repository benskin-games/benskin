//! The signs on the map: what they mean, where they are, and which ones have room.

use benskin_sim::{
    clutter::{self, Clutter},
    map::{BuildingKind, Map},
};
use bevy::prelude::*;

/// What a sign on the map stands for. A later one lies over an earlier one.
#[derive(Component, Debug, Clone, Copy, PartialEq)]
pub(super) enum Sign {
    /// A shop, a bar or a bank. It shows once the map is so large that this many metres, which are
    /// free around it, have room for it.
    Trade { kind: Trade, at: Vec2, free: f32 },
    /// The driver stopped here. The number tells the places apart.
    Visited(usize),
    /// Where he deposits money.
    Counter,
    /// A house that rents rooms for the night, by its number from the nearest.
    Room(usize),
    /// Where he lives.
    Home,
    /// Where he repairs the bike, by its number from the nearest.
    RepairShop(usize),
    /// Where someone washes bikes for money.
    Washer(Vec2),
    /// Where someone who waves wants to go, while a client is on the bike.
    Asked,
    /// Where the client with this number on the bike goes.
    Destination(usize),
    /// The point that the player picked.
    Picked,
    /// The bike of a driver on foot. A stolen one never shows.
    Bike,
    /// The driver himself.
    Driver,
}

/// Who trades there.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Trade {
    Shop,
    Bar,
    Bank,
}

impl Trade {
    fn of(kind: BuildingKind) -> Option<Self> {
        match kind {
            BuildingKind::Shop => Some(Self::Shop),
            BuildingKind::Bar => Some(Self::Bar),
            BuildingKind::Bank => Some(Self::Bank),
            _ => None,
        }
    }
}

impl Sign {
    /// The file of its icon. A drop of water has none.
    pub(super) fn icon(self) -> Option<&'static str> {
        Some(match self {
            Self::Washer(_) => return None,
            Self::Trade { kind: Trade::Shop, .. } => "icons/map-shop.png",
            Self::Trade { kind: Trade::Bar, .. } => "icons/map-bar.png",
            Self::Trade { kind: Trade::Bank, .. } => "icons/map-bank.png",
            Self::Visited(_) => "icons/map-visited.png",
            Self::Counter => "icons/map-counter.png",
            Self::Room(_) | Self::Home => "icons/map-home.png",
            Self::RepairShop(_) => "icons/map-repair-shop.png",
            Self::Asked | Self::Destination(_) => "icons/map-destination.png",
            Self::Picked => "icons/map-picked.png",
            Self::Bike => "icons/map-bike.png",
            Self::Driver => "icons/map-driver.png",
        })
    }

    /// Its colour on top of the icon. Someone who only asks is fainter than a client, and a room for
    /// one night is fainter than the home of the driver.
    pub(super) fn tint(self) -> Color {
        match self {
            Self::Asked | Self::Room(_) => Color::WHITE.with_alpha(0.55),
            _ => Color::WHITE,
        }
    }

    /// Its size beside the sign of the driver.
    pub(super) fn share(self) -> f32 {
        match self {
            Self::Trade { .. } | Self::Washer(_) => 0.6,
            Self::Visited(_) => 0.5,
            Self::Room(_) => 0.7,
            _ => 1.0,
        }
    }

    /// Whether it waits at the edge of the map when its place is farther away.
    pub(super) fn waits_at_the_edge(self) -> bool {
        matches!(
            self,
            Self::RepairShop(0) | Self::Asked | Self::Destination(_) | Self::Picked | Self::Bike
        )
    }
}

/// The places that he comes back to, and where the next client wants to go. The nearest repair shop lies
/// over the others.
pub(super) fn wanted(map: &Map) -> impl Iterator<Item = Sign> + use<> {
    let shops = (0..map.repair_shops().count()).rev().map(Sign::RepairShop);
    [Sign::Counter, Sign::Home].into_iter().chain(shops).chain([Sign::Asked])
}

/// The places where someone washes bikes.
pub(super) fn washers(map: &Map) -> Vec<(f32, f32)> {
    let kept = clutter::clutter(map).into_iter();
    kept.filter(|it| it.kind == Clutter::Wash).map(|it| it.area.middle()).collect()
}

/// The shops, the bars and the banks, each with the free room around it. The first ones are far
/// apart, and each next one is the farthest from all before it. So the signs with more room than
/// some distance never lie on each other, and no gap between them could take one more.
pub(super) fn trades(map: &Map) -> Vec<Sign> {
    let washers = washers(map);
    let mut left: Vec<(Trade, Vec2, f32)> = map
        .buildings()
        .iter()
        .filter_map(|building| {
            let at = Vec2::from(building.area.middle());
            let shops = map.kiosk.into_iter().chain(map.repair_shops());
            let counters = shops.chain(washers.iter().copied());
            let away = counters.map(|counter| at.distance(counter.into()));
            let free = away.fold(f32::INFINITY, f32::min);
            Some((Trade::of(building.kind)?, at, free))
        })
        .collect();
    let mut placed = Vec::with_capacity(left.len());
    while let Some(next) =
        (0..left.len()).max_by(|&one, &other| left[one].2.total_cmp(&left[other].2))
    {
        let (kind, at, free) = left.swap_remove(next);
        placed.push(Sign::Trade { kind, at, free });
        for (_, other, free) in &mut left {
            *free = free.min(at.distance(*other));
        }
    }
    placed
}

/// The place that a driver who stops at `at` visits: the nearest one, up to this many metres from
/// it.
pub(super) fn visited(places: &[Vec2], at: Vec2, up_to: f32) -> Option<Vec2> {
    places
        .iter()
        .copied()
        .filter(|place| place.distance(at) <= up_to)
        .min_by(|one, other| one.distance(at).total_cmp(&other.distance(at)))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn places() -> Vec<(Vec2, f32)> {
        let all = trades(&Map::first(1)).into_iter();
        all.filter_map(|sign| match sign {
            Sign::Trade { at, free, .. } => Some((at, free)),
            _ => None,
        })
        .collect()
    }

    #[test]
    fn the_signs_that_show_together_never_lie_on_each_other() {
        let all = places();
        assert!(all.len() > 50, "{}", all.len());
        for room in [15.0, 30.0, 80.0] {
            let shown: Vec<_> = all.iter().filter(|(_, free)| *free >= room).collect();
            assert!(!shown.is_empty(), "{room}");
            for (number, (one, _)) in shown.iter().enumerate() {
                for (other, _) in &shown[number + 1..] {
                    assert!(one.distance(*other) >= room, "{one} and {other} for {room} m");
                }
            }
        }
    }

    #[test]
    fn a_stop_visits_the_nearest_place_and_none_far_from_all() {
        let trades = [Vec2::new(10.0, 0.0), Vec2::new(14.0, 0.0)];
        assert_eq!(visited(&trades, Vec2::new(4.0, 0.0), 12.0), Some(trades[0]));
        assert_eq!(visited(&trades, Vec2::new(-4.0, 0.0), 12.0), None);
        assert_eq!(visited(&[], Vec2::ZERO, 12.0), None);
    }
}
