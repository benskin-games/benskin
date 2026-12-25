use benskin_sim::map::Map;

use super::{reach::SOME, *};

/// The most triangles that a camera sees anywhere, and the smallest share of its distances that a
/// level has to make do with.
fn count(level: Level) -> (usize, f32) {
    let map = Map::first(21);
    let groves = grove::Groves::of(&map);
    let relief = Relief::of(&map);
    let Reach { trees, bushes, .. } = reach(level);
    let nursery = Nursery::of(level, trees.iter().chain(bushes).map(|it| it.1));
    let places =
        map.streets.iter().step_by(14).map(|it| Vec2::from(it.point(it.length() / 2.0, 0.0)));
    let all = places.map(|at| {
        let (copses, share) = copses(&groves, &relief, &[], at, (level, &nursery));
        (in_view(level, &copses), share)
    });
    all.fold((0, 1.0), |most, it| (most.0.max(it.0), most.1.min(it.1)))
}

#[test]
fn a_level_can_pay_for_its_groves_and_they_still_reach_far() {
    for level in [Level::Least, Level::Light, Level::Medium, Level::Strong, Level::Full] {
        let start = std::time::Instant::now();
        let (seen, share) = count(level);
        println!("{level:?}: {seen} in view, share {share}, {:?}", start.elapsed());
        assert!(seen > 10_000 && seen <= reach(level).most, "{level:?}: {seen}");
        assert!(share > 0.7, "{level:?} shows only {share} of its distances");
    }
}

#[test]
fn no_leaf_of_a_grove_goes_through_a_wall() {
    let map = Map::first(21);
    let groves = grove::Groves::of(&map);
    let nursery = Nursery::of(Level::Medium, [SOME].into_iter());
    let mut through = Vec::new();
    for building in map.buildings().iter() {
        let (x, z) = building.area.middle();
        let area = Area::around((x, z), (18.0, 18.0));
        let wall = building.area.grown(-0.1);
        for plant in groves.trees(&area).into_iter().chain(groves.low_plants(&area)) {
            let mut copse = Copse::default();
            copse.add(&plant, Vec3::new(plant.at.0, 0.0, plant.at.1), SOME, &nursery);
            let is_inside = |at: &Vec3| at.y < building.height && wall.contains(at.x, at.z);
            let inside = copse.corners().iter().filter(|at| is_inside(at)).count();
            if inside > 0 {
                through.push((plant, building.kind, inside));
            }
        }
    }
    assert!(through.is_empty(), "{} plants: {:?}", through.len(), &through[..through.len().min(9)]);
}
