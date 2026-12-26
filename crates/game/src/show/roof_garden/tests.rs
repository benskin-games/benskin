use super::*;

const HALF: i32 = 13;

/// A flat roof of 8 by 8 metres, 3 m high.
fn roof(at: Vec2) -> Roof {
    let places = (-HALF..=HALF).flat_map(|x| (-HALF..=HALF).map(move |z| (x, z)));
    let tops = places
        .map(|(x, z)| Top { at: Vec3::new(x as f32 * 0.3, 3.0, z as f32 * 0.3), normal: Vec3::Y });
    Roof { tops: tops.collect(), place: GlobalTransform::from_xyz(at.x, 0.0, at.y) }
}

/// The triangles on each of many roofs across a town.
fn on_each_roof(detail: Detail) -> Vec<usize> {
    let nursery = RoofNursery::of(detail);
    let at = |number: i32| Vec2::new((number % 20) as f32, (number / 20) as f32) * 23.0 - 230.0;
    (0..400).map(|it| grown(&[roof(at(it))], Vec2::ZERO, 90.0, &nursery).triangles()).collect()
}

#[test]
fn plants_grow_on_some_roofs_and_cost_little() {
    let fine = on_each_roof(Detail::Good).iter().sum::<usize>() / 400;
    assert!(fine < 2_500, "{fine} triangles on each roof, up close");
    let each = on_each_roof(Detail::Some);
    let bare = each.iter().filter(|it| **it == 0).count();
    let mean = each.iter().sum::<usize>() / each.len();
    let most = each.iter().max().unwrap();
    println!("{bare} of {} are bare, {mean} triangles on each, {most} on one", each.len());
    assert!((160..340).contains(&bare), "{bare} roofs are bare");
    assert!((150..1_200).contains(&mean), "{mean} triangles on each roof");
    assert!(*most < 9_000, "{most} triangles on one roof");
}

#[test]
fn the_same_roof_always_has_the_same_plants() {
    let nursery = RoofNursery::of(Detail::Some);
    let roofs: Vec<Roof> = (0..20).map(|it| roof(Vec2::new(it as f32 * 9.0, 40.0))).collect();
    let once = grown(&roofs, Vec2::ZERO, 90.0, &nursery).triangles();
    assert!(once > 0);
    assert_eq!(once, grown(&roofs, Vec2::ZERO, 90.0, &nursery).triangles());
}

#[test]
fn a_square_is_near_when_the_camera_stands_in_it() {
    assert_eq!(away(IVec2::ZERO, Vec2::splat(3.0)), 0.0);
    assert_eq!(away(IVec2::ZERO, Vec2::new(-10.0, 5.0)), 10.0);
}
