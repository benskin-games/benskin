use benskin_sim::map::Map;

use super::*;

/// The triangles around a place, and the ones that a camera sees in the direction with most of them.
fn count(level: Level) -> (usize, usize) {
    let map = Map::first(21);
    let groves = grove::Groves::of(&map);
    let relief = Relief::of(&map);
    let Reach { trees, bushes, parts, .. } = reach(level);
    let nursery = Nursery::of(level, trees.iter().chain(bushes).map(|it| it.1));
    let places =
        map.streets.iter().step_by(14).map(|it| Vec2::from(it.point(it.length() / 2.0, 0.0)));
    let all = places.map(|at| {
        let copses = copses(&groves, &relief, &[], at, (level, &nursery));
        let each: Vec<usize> = copses.iter().map(Copse::triangles).collect();
        // Half of the parts are in view at most: a third of a turn, and the parts that it cuts.
        let half = usize::from(parts).div_ceil(2) + 1;
        let far = &each[1..];
        let seen = (0..far.len())
            .map(|first| (0..half.min(far.len())).map(|it| far[(first + it) % far.len()]).sum())
            .fold(0, usize::max);
        (each.iter().sum(), each[0] + seen)
    });
    all.fold((0, 0), |most, it| (most.0.max(it.0), most.1.max(it.1)))
}

#[test]
fn a_level_can_pay_for_its_groves() {
    let mut over = Vec::new();
    for (level, limit) in [
        (Level::Least, 17_000),
        (Level::Light, 22_000),
        (Level::Medium, 75_000),
        (Level::Strong, 240_000),
        (Level::Full, 600_000),
    ] {
        let start = std::time::Instant::now();
        let (all, seen) = count(level);
        println!("{level:?}: {all} around, {seen} in view, {:?}", start.elapsed());
        if seen >= limit {
            over.push((level, seen, limit));
        }
    }
    assert!(over.is_empty(), "{over:?}");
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
