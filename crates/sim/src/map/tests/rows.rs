//! How close houses stand, and where traders put their goods.

use super::*;
use crate::region::RegionKind;

#[test]
fn houses_fill_most_of_the_two_sides_of_a_lived_in_street() {
    for region in Region::ALL.into_iter().filter(|it| it.kind() == RegionKind::Town) {
        let map = Map::of(region, 21);
        let buildings = map.buildings();
        for (life, least) in
            [(Life::Homes, 0.65), (Life::OldHomes, 0.65), (Life::Trade, 0.6), (Life::Crafts, 0.65)]
        {
            let (mut built, mut free) = (0, 0);
            for street in map.streets.iter().filter(|it| it.life == life) {
                let near = |it: &&Building| it.area.overlaps(street.area(20.0));
                let near: Vec<_> = buildings.iter().filter(near).collect();
                for step in 0..(street.length() as u16) {
                    for side in [-1.0, 1.0] {
                        let at = |across| street.place(side, f32::from(step), across);
                        let (x, z) = at(street.setback() + 1.5);
                        let others = map.streets.iter().filter(|it| *it != street);
                        // What a builder put at one spot, such as the roof of a market, keeps
                        // houses away.
                        let keeps_away = |it: &&Building| {
                            !it.kind.has_neighbours()
                                && it.kind != BuildingKind::Goods
                                && it.area.distance(x, z) < 8.0
                        };
                        let is_a_lot = map.is_in_a_zone(x, z)
                            && !near.iter().any(keeps_away)
                            && !others.map(|it| it.area(it.setback())).any(|it| it.contains(x, z));
                        if is_a_lot && near.iter().any(|it| it.area.contains(x, z)) {
                            built += 1;
                        } else if is_a_lot {
                            free += 1;
                        }
                    }
                }
            }
            let share = built as f32 / (built + free).max(1) as f32;
            assert!(built + free == 0 || share > least, "{region:?}, {life:?}: {share}");
        }
    }
}

#[test]
fn no_way_between_two_houses_is_just_too_narrow_for_a_bike() {
    let map = map();
    let buildings: Vec<_> = map.buildings();
    // The builder of a quarter chose the places of the others.
    let is_in_a_row = |it: &Building| {
        use BuildingKind::{
            BalconyHouse, Bank, Bar, Butcher, Embroiderer, House, Kitchen, LaneHouse, PassageHouse,
            Rooms, Shop, SoyaGrill, Tailor, TallBuilding, TwoStorey, Villa,
        };
        let kinds = [
            Bank,
            Bar,
            House,
            Kitchen,
            Rooms,
            Shop,
            TallBuilding,
            TwoStorey,
            Villa,
            BalconyHouse,
            Butcher,
            Embroiderer,
            LaneHouse,
            PassageHouse,
            SoyaGrill,
            Tailor,
        ];
        kinds.contains(&it.kind)
    };
    let houses: Vec<_> = buildings.into_iter().filter(is_in_a_row).collect();
    let mut close = 0;
    for (at, house) in houses.iter().enumerate() {
        // Neither a wall that they share nor a passage: a bike would get caught there.
        let catches = |other: &&Building| {
            let is_close = house.area.grown(0.7).overlaps(other.area)
                || other.area.grown(0.7).overlaps(house.area);
            close += usize::from(is_close);
            let reach = PASSAGE - 0.1;
            !is_close
                && house.area.grown(reach).overlaps(other.area)
                && other.area.grown(reach).overlaps(house.area)
        };
        let caught: Vec<_> = houses[at + 1..].iter().filter(catches).collect();
        assert!(caught.is_empty(), "{house:?} and {caught:?}");
    }
    assert!(close > 100, "{close} pairs of houses stand against each other");
}

#[test]
fn traders_make_only_their_own_streets_narrow() {
    let map = map();
    let goods: Vec<_> = map.buildings();
    let goods: Vec<_> = goods.iter().filter(|it| it.kind == BuildingKind::Goods).collect();
    assert!(goods.len() > 10, "{}", goods.len());
    let reaches =
        |street: &&Street| goods.iter().any(|it| street.area(HALF_WIDTH).overlaps(it.area));
    let lanes: Vec<_> = map.streets.iter().filter(|it| it.life == Life::Crafts).collect();
    let narrow = lanes.iter().copied().filter(reaches).count();
    assert!(narrow > 0 && narrow < lanes.len(), "{narrow} of {} lanes of craftsmen", lanes.len());
    for street in &map.streets {
        let road = street.area(HALF_WIDTH);
        if street.life == Life::Trade && street.length() > 60.0 {
            assert!(goods.iter().any(|it| road.overlaps(it.area)), "{street:?}");
        } else if !matches!(street.life, Life::Trade | Life::Crafts) {
            // Some craftsmen put goods on the road, and others do not.
            // Goods at a corner may reach into the next street, but never stand on it.
            let stands = |it: &&Building| road.contains(it.area.middle().0, it.area.middle().1);
            assert!(!goods.iter().any(stands), "{street:?}");
        }
    }
}
