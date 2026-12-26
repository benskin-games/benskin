use super::*;
use crate::street;

/// The stones of every square that a camera at this place has around it.
fn around(x: f32, z: f32) -> Vec<Heap> {
    let (map, relief) = (street::map(), street::relief());
    let earth = Earth::of(&map, Solid::of(&map));
    let net = Net::over(map.region);
    let (x, z) = net.out(Vec2::new(x, z)).into();
    squares_around(x, z).map(|square| heap_of(&relief, &[], &earth, (net, square))).collect()
}

#[test]
fn the_stones_stay_inside_their_budget() {
    for (x, z) in [(18.0, 10.0), (-330.0, 34.0), (60.0, 10.0)] {
        let triangles: usize = around(x, z).iter().map(|heap| heap.triangles.len()).sum();
        println!("({x}, {z}): {triangles} triangles of stones all around");
        assert!((5_000..=150_000).contains(&triangles), "({x}, {z}): {triangles}");
        assert_eq!(triangles % heap::OF_A_STONE, 0);
    }
}

#[test]
fn a_square_always_has_the_same_stones() {
    let count = || around(18.0, 10.0).iter().map(|heap| heap.triangles.len()).collect::<Vec<_>>();
    assert_eq!(count(), count());
}
