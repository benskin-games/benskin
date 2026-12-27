use benskin_sim::{
    grove,
    map::{Area, Map},
};

use super::{
    reach::{Ring, SOME, copies},
    *,
};
use crate::flora::{Copse, Span};

/// The most triangles that a camera sees anywhere, the smallest share of its distances that a level has
/// to make do with, and the most bytes that go to the graphics chip in one frame.
fn count(level: Level) -> (usize, f32, usize) {
    let map = Map::first(21);
    let Reach { trees, casts, bushes, .. } = reach(level);
    let soil = Soil {
        groves: Arc::new(grove::Groves::of(&map)),
        relief: Arc::new(Relief::of(&map)),
        pieces: Arc::default(),
        level,
        nursery: Arc::new(Nursery::of(
            level,
            trees.iter().chain(casts).chain(bushes).map(|it| it.1),
        )),
        net: Net::over(map.region),
    };
    let places = map
        .streets
        .iter()
        .step_by(if level < Level::Strong { 14 } else { 50 })
        .map(|it| Vec2::from(it.point(it.length() / 2.0, 0.0)));
    let green = [Vec2::new(-210.0, -400.0), Vec2::new(3.0, -400.0)];
    let mut worst = (0, 1.0_f32, 0);
    for at in places.chain(green) {
        let (copses, share, _) = soil.rings(at, None);
        let rings = || reach(level).rings.iter().zip(&copses);
        let seen = rings().map(|(ring, all)| cut::in_view(level, ring, all)).sum();
        let sent = rings().map(|(ring, all)| in_one_frame(ring, all)).max().unwrap();
        worst = (worst.0.max(seen), worst.1.min(share), worst.2.max(sent));
    }
    worst
}

/// The bytes of the largest meshes of a ring that go to the graphics chip together.
fn in_one_frame(ring: &Ring, copses: &[Copse]) -> usize {
    let mut sizes: Vec<usize> = copses.iter().map(Copse::bytes).collect();
    sizes.sort_unstable();
    let count = ring.cut.at_once(sizes.iter().rev().copied(), 1.0 / 60.0);
    sizes.iter().rev().take(count).sum()
}

#[test]
fn a_level_can_pay_for_its_groves_and_they_still_reach_far() {
    for level in [Level::Least, Level::Light, Level::Medium, Level::Strong, Level::Full] {
        let start = std::time::Instant::now();
        let (seen, share, sent) = count(level);
        println!("{level:?}: {seen} in view, share {share}, {sent} bytes, {:?}", start.elapsed());
        assert!(seen > 10_000 && seen <= reach(level).most, "{level:?}: {seen}");
        assert!(share > 0.6, "{level:?} shows only {share} of its distances");
        // Each MB makes the frame about 0.8 ms longer on a good graphics card.
        assert!(sent < 7 << 20, "{level:?} sends {sent} bytes in one frame");
    }
}

/// How far the camera can be from the middle of a ring, on both sides of it.
fn asides(ring: &Ring) -> [f32; 3] {
    [-ring.lead.margin, 0.0, ring.lead.margin]
}

#[test]
fn at_every_distance_the_copies_of_a_plant_show_all_of_it_until_it_fades_out() {
    for level in [Level::Least, Level::Light, Level::Medium, Level::Strong, Level::Full] {
        let Reach { trees, rings, .. } = reach(level);
        let last = trees.last().unwrap().0;
        for now in (0..900u16).map(f32::from) {
            // Each ring has a middle of its own. Wherever that is, the ring shows the same.
            let shown = rings.iter().map(|ring| {
                let shown = asides(ring).map(|aside| {
                    let away = (now + aside).max(0.0);
                    copies(trees, away, (1.0, ring)).map(|it| it.0.shown(now)).sum::<f32>()
                });
                assert!((shown[0] - shown[1]).abs() + (shown[2] - shown[1]).abs() < 1e-3);
                shown[1]
            });
            let shown: f32 = shown.sum();
            if now < last {
                assert!((shown - 1.0).abs() < 1e-3, "{level:?}: {shown} of it at {now} m");
            } else {
                assert!(shown <= 1.0, "{level:?}: {shown} of it at {now} m");
            }
        }
    }
}

#[test]
fn every_tree_that_is_near_enough_throws_a_shadow() {
    for level in [Level::Medium, Level::Strong, Level::Full] {
        let Reach { rings, casts, .. } = reach(level);
        let shadows = casts.last().unwrap().0;
        for now in (0..shadows as u16).map(f32::from) {
            let throws = |ring: &&'static Ring| {
                let mut asides = asides(ring).into_iter();
                asides.all(|it| copies(casts, (now + it).max(0.0), (1.0, ring)).next().is_some())
            };
            assert!(rings.iter().any(|ring| throws(&ring)), "{level:?}: none at {now} m");
        }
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
            copse.add(
                &plant,
                Vec3::new(plant.at.0, 0.0, plant.at.1),
                (Span::new(0.0, 9.0), SOME),
                &nursery,
            );
            let is_inside = |at: &Vec3| at.y < building.height && wall.contains(at.x, at.z);
            let inside = copse.corners().iter().filter(|at| is_inside(at)).count();
            if inside > 0 {
                through.push((plant, building.kind, inside));
            }
        }
    }
    assert!(through.is_empty(), "{} plants: {:?}", through.len(), &through[..through.len().min(9)]);
}
