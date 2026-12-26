use benskin_sim::{map::Map, region::Region};
use bevy::ecs::system::RunSystemOnce;

use super::*;

/// The most triangles of the forest all around a camera, on the lowest level. A phone sees about
/// a third of them at once.
const MOST_TRIANGLES: usize = 60_000;

fn all_around(level: Level, at: (f32, f32)) -> usize {
    let map = Map::of(Region::ForestVillage, 21);
    let net = Net::over(map.region);
    let (x, z) = net.out(at.into()).into();
    let forest = Forest::of(&map).expect("the village stands in a forest");
    let relief = Relief::of(&map);
    let stands: Vec<_> = details(level).iter().map(|it| (it.1, Stand::grown(it.1))).collect();
    let (column, row) = ((x / SQUARE).round() as i32, (z / SQUARE).round() as i32);
    let squares = (-10..=10).flat_map(|dx| (-10..=10).map(move |dz| (column + dx, row + dz)));
    let counts = squares.filter_map(|square| {
        let area = area_of(square);
        let detail = detail_at(level, area.distance(x, z), None)?;
        let stand = &stands.iter().find(|it| it.0 == detail)?.1;
        let near = relief.within(&net.part(&area).grown(SQUARE));
        Some(grown(&forest, &near, &[], (net, square), stand, detail).triangles())
    });
    counts.sum()
}

#[test]
fn a_phone_can_pay_for_the_forest() {
    let most = [(0.0, -200.0), (240.0, 440.0), (0.0, 0.0)].map(|at| {
        let count = all_around(Level::Least, at);
        println!("{count} triangles around {at:?}");
        count
    });
    assert!(most.into_iter().all(|it| it < MOST_TRIANGLES), "{most:?}");
}

#[test]
fn a_square_keeps_its_detail_a_little_longer() {
    let (until, near) = details(Level::Medium)[0];
    let far = details(Level::Medium)[1].1;
    assert_eq!(detail_at(Level::Medium, until + 1.0, Some(near)), Some(near));
    assert_eq!(detail_at(Level::Medium, until + 1.0, None), Some(far));
    assert_eq!(detail_at(Level::Medium, until + LINGERS + 1.0, Some(near)), Some(far));
    assert_eq!(detail_at(Level::Medium, 1_000.0, Some(far)), None);
}

#[test]
fn the_forest_leaves_with_its_map() {
    let mut world = World::new();
    world.init_resource::<Squares>();
    world.insert_resource(Town(Map::of(Region::ForestVillage, 21)));
    world.run_system_once(prepare).unwrap();
    assert!(world.contains_resource::<Wood>());

    let gone = world.spawn_empty().id();
    world.resource_mut::<Squares>().here.insert((0, 0), (gone, Detail::Far));
    world.insert_resource(Town(Map::of(Region::FirstRoad, 21)));
    world.run_system_once(prepare).unwrap();
    assert!(!world.contains_resource::<Wood>() && world.resource::<Squares>().here.is_empty());
}
