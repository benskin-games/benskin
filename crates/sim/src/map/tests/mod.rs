use super::*;

mod beside;
mod hill;
mod lands;
mod newer;
mod quarters;
mod repair_shops;
mod rows;
mod streets;

fn map() -> Map {
    Map::first(21)
}

#[test]
fn the_same_seed_gives_the_same_map_and_another_seed_another_one() {
    assert_eq!(map().buildings(), map().buildings());
    assert_eq!(map().pits(&[]), map().pits(&[]));
    assert_ne!(Map::first(22).buildings(), map().buildings());
    assert_ne!(Map::first(22).pits(&[]), map().pits(&[]));
}
