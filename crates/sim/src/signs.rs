//! The painted signs of the people who sell something, the arrow to the market, and the stones that
//! count the way along the road out.

use crate::map::{Building, BuildingKind, Life, Object, ObjectKind, Street};

/// What a painted sign says.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Sign {
    /// Somebody cuts and braids hair.
    Hair,
    /// Somebody sews clothes.
    Tailor,
    /// Somebody takes photos.
    Photos,
    /// Somebody repairs tyres.
    Tyres,
    /// What a kitchen cooks today.
    Menu,
    /// Somebody sells a house.
    ForSale,
    /// The way to the market.
    Market,
    /// A stone that counts the way.
    Milestone,
}

/// Who rents a room beside the street, one after the other.
const TRADES: [Sign; 3] = [Sign::Hair, Sign::Tailor, Sign::Photos];
/// From the side wall of a building to its sign, and from its front back to the sign, in metres. So
/// no sign takes the ground of a police check: see [`ROOM`](crate::spots::ROOM).
const FROM_THE_SIDE: f32 = 0.8;
const BACK: f32 = 0.7;
/// From the start of a market street to its arrow, and between two stones, in metres.
const ARROW: f32 = 9.0;
const STONES: f32 = 60.0;
/// From the middle of a street to an arrow or a stone, in metres.
const ASIDE: f32 = 8.4;
/// How much a sign turns from the drivers, who come along the street, to the other side of it.
const TURNED: f32 = 0.6;

impl Sign {
    /// Every sign.
    pub const ALL: [Self; 8] = [
        Self::Hair,
        Self::Tailor,
        Self::Photos,
        Self::Tyres,
        Self::Menu,
        Self::ForSale,
        Self::Market,
        Self::Milestone,
    ];

    /// Half the width and half the depth of what stops a bike, and its height.
    pub(crate) fn trunk(self) -> (f32, f32, f32) {
        match self {
            Self::Hair | Self::Tailor | Self::Market => (0.65, 0.05, 1.9),
            Self::Photos | Self::Tyres | Self::ForSale => (0.05, 0.05, 1.7),
            Self::Menu => (0.28, 0.2, 1.0),
            Self::Milestone => (0.2, 0.2, 0.55),
        }
    }
}

/// The places where a sign may stand for a building, or beside a street: the first free one is taken.
pub(crate) fn wanted(streets: &[Street], buildings: &[Building]) -> Vec<Vec<Object>> {
    let of = |kind| buildings.iter().filter(move |it| it.kind == kind);
    let trades = of(BuildingKind::Rooms).zip(TRADES.into_iter().cycle());
    let tyres = of(BuildingKind::Scrapyard).map(|it| (it, Sign::Tyres));
    // The other kitchens cook outside: see `yards`.
    let menus = of(BuildingKind::Kitchen).skip(1).step_by(2).map(|it| (it, Sign::Menu));
    let sold = of(BuildingKind::Unfinished).step_by(2).map(|it| (it, Sign::ForSale));
    let sellers = trades.chain(tyres).chain(menus).chain(sold);
    sellers
        .map(|(building, sign)| at_the_corners(building, sign))
        .chain(streets.iter().flat_map(beside).map(|it| vec![it]))
        .collect()
}

/// At both corners of the front of this building, turned towards the drivers on its side.
fn at_the_corners(building: &Building, sign: Sign) -> Vec<Object> {
    let ((x, z), (ahead_x, ahead_z)) = (building.area.middle(), building.towards);
    let (width, depth, _) = building.kind.size();
    let (aside, ahead) = (width / 2.0 + FROM_THE_SIDE, depth / 2.0 - BACK);
    let turned = (ahead_z + TURNED * ahead_x, -ahead_x + TURNED * ahead_z);
    let long = turned.0.hypot(turned.1);
    let towards = (turned.0 / long, turned.1 / long);
    let at =
        |along: f32| (x + ahead_x * ahead + ahead_z * along, z + ahead_z * ahead - ahead_x * along);
    [aside, -aside]
        .map(|along| Object { kind: ObjectKind::Sign(sign), at: at(along), towards })
        .to_vec()
}

/// The arrow where a market street begins, and the stones of the road out. They stand on the right
/// of those who come from its start.
fn beside(street: &Street) -> Vec<Object> {
    let towards = (-street.ahead().0, -street.ahead().1);
    let stand = |sign, along| {
        let at = street.place(1.0, along, ASIDE);
        Object { kind: ObjectKind::Sign(sign), at, towards }
    };
    match street.life {
        Life::Trade => vec![stand(Sign::Market, ARROW)],
        Life::OpenRoad => {
            let count = (street.length() / STONES) as u16;
            (1..=count).map(|it| stand(Sign::Milestone, STONES * f32::from(it))).collect()
        }
        _ => Vec::new(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{map::Map, spots::ROOM};

    #[test]
    fn many_signs_stand_beside_the_streets_and_leave_the_checks_their_ground() {
        let map = Map::first(21);
        let objects = map.objects();
        let signs: Vec<_> =
            objects.iter().filter(|it| matches!(it.kind, ObjectKind::Sign(_))).collect();
        assert!(signs.len() >= 20, "{} signs", signs.len());
        for sign in signs {
            for street in &map.streets {
                let place = street.locate(sign.at.0, sign.at.1);
                let is_aside = place.beyond > 0.0 || place.across.abs() >= ROOM;
                assert!(is_aside, "{sign:?} beside {street:?}");
            }
        }
    }
}
