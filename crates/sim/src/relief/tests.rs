use super::{patterns::RUT_OFFSET, *};
use crate::{
    map::{Life, Street},
    water::BridgeKind,
};

const DIP: Hole =
    Hole { x: 1.0, z: -40.0, half_width: 2.0, half_length: 3.0, depth: 0.12, holds_water: true };
const POTHOLE: Hole =
    Hole { x: -1.5, z: -70.0, half_width: 0.9, half_length: 0.8, depth: 0.06, holds_water: false };
const BUMP: SpeedBump = SpeedBump { kind: BumpKind::Built, at: (0.0, -20.0), ahead: (0.0, 1.0) };

fn street(seed: u32) -> Relief {
    Relief::uneven(seed, vec![BUMP]).with_holes(vec![DIP, POTHOLE])
}

/// Places on and beside the road, 30 cm apart.
fn places() -> impl Iterator<Item = (f32, f32)> {
    (-600..0i16).flat_map(|z| (-30..=30i16).map(move |x| (f32::from(x) * 0.3, f32::from(z) * 0.3)))
}

fn ground(relief: &Relief) -> Vec<(f32, Surface)> {
    places().map(|(x, z)| (relief.height(x, z), relief.surface(x, z))).collect()
}

#[test]
fn water_reaches_the_place_where_the_ground_has_its_level() {
    assert_eq!(DIP.reach(0.0), 1.0);
    assert_eq!(DIP.reach(DIP.depth), 0.0);
    assert_eq!(DIP.reach(2.0 * DIP.depth), 0.0);
    for below in [0.01, 0.04, 0.1] {
        let shore = DIP.x + DIP.half_width * DIP.reach(below);
        assert!((DIP.drop(shore, DIP.z) - below).abs() < 1e-5, "{below}");
    }
}

#[test]
fn the_same_seed_gives_the_same_ground() {
    assert_eq!(ground(&street(7)), ground(&street(7)));
}

#[test]
fn another_seed_gives_another_ground() {
    let (one, other) = (ground(&street(7)), ground(&street(8)));
    let same = one.iter().zip(&other).filter(|(one, other)| one == other).count();
    assert!(same < one.len() / 10, "{same} places of {} are the same", one.len());
}

#[test]
fn flat_ground_is_level_everywhere() {
    assert!(places().all(|(x, z)| Relief::flat().height(x, z) == 0.0));
}

#[test]
fn the_ground_goes_up_and_down_by_centimetres() {
    let relief = Relief::uneven(7, Vec::new());
    let heights = places().map(|(x, z)| relief.height(x, z));
    let (low, high) =
        heights.fold((0.0f32, 0.0f32), |(low, high), height| (low.min(height), high.max(height)));
    assert!(low < -0.05 && high > 0.05, "from {low} to {high}");
    assert!(low > -0.4 && high < 0.4, "from {low} to {high}");
}

#[test]
fn cars_left_a_rut_on_each_side_of_the_middle() {
    let relief = Relief::uneven(7, Vec::new());
    let mean = |x: f32| {
        let heights = (0..2_000i16).map(|z| relief.height(x, -f32::from(z)));
        heights.sum::<f32>() / 2_000.0
    };
    assert!(mean(-RUT_OFFSET) < mean(0.0) - 0.01);
    assert!(mean(RUT_OFFSET) < mean(0.0) - 0.01);
}

#[test]
fn the_ground_has_no_step() {
    let relief = street(7);
    let step = |(x, z): (f32, f32)| (relief.height(x, z - 0.01) - relief.height(x, z)).abs();
    let highest = places().map(step).fold(0.0, f32::max);
    assert!(highest < 0.01 * 0.4, "{highest} m over 1 cm");
}

#[test]
fn a_hole_is_as_deep_as_it_says() {
    for hole in [DIP, POTHOLE] {
        let relief = street(7);
        let depth = relief.rim(hole.x, hole.z) - relief.height(hole.x, hole.z);
        assert!((depth - hole.depth).abs() < 1e-5, "depth is {depth}");
    }
}

#[test]
fn the_rim_of_a_dip_is_level() {
    let relief = street(7);
    let centre = relief.rim(DIP.x, DIP.z);
    for (x, z) in places().filter(|&(x, z)| DIP.distance_squared(x, z) < 1.0) {
        assert!((relief.rim(x, z) - centre).abs() < 1e-5, "the rim slopes at {x}, {z}");
    }
}

#[test]
fn the_ground_is_level_around_a_speed_bump() {
    let relief = street(7);
    let near = places().filter(|(_, z)| (z - BUMP.at.1).abs() < LEVEL_AROUND_A_BUMP.0);
    assert!(near.into_iter().all(|(x, z)| relief.height(x, z) == 0.0));
}

/// Or a bump of asphalt would stand on bare earth.
#[test]
fn asphalt_lies_around_a_bump_that_was_built() {
    let relief = street(7);
    for (x, z) in places().filter(|(x, z)| x.abs() < 4.3 && (z - BUMP.at.1).abs() < 2.4) {
        assert_eq!(relief.surface(x, z), Surface::Asphalt, "at {x}, {z}");
        assert!(relief.cover(x, z).asphalt > 0.0, "at {x}, {z}");
    }
}

#[test]
fn wet_earth_is_in_the_holes_and_nowhere_else() {
    let relief = street(7);
    for (x, z) in places() {
        let in_a_hole = [DIP, POTHOLE].iter().any(|hole| hole.distance_squared(x, z) < 1.0);
        assert_eq!(relief.surface(x, z) == Surface::WetEarth, in_a_hole, "at {x}, {z}");
    }
}

#[test]
fn dust_red_earth_and_asphalt_each_cover_part_of_the_road() {
    let relief = street(7);
    let road: Vec<_> = places().filter(|(x, _)| x.abs() < 4.0).collect();
    for (surface, least) in
        [(Surface::Dust, 0.2), (Surface::RedEarth, 0.2), (Surface::Asphalt, 0.03)]
    {
        let covered = road.iter().filter(|&&(x, z)| relief.surface(x, z) == surface).count();
        let share = covered as f32 / road.len() as f32;
        assert!((least..0.7).contains(&share), "{surface:?} covers {share}");
    }
}

/// The picture draws the edges from `cover`, and the dust of the wheels comes from `surface`.
#[test]
fn the_cover_changes_where_the_surface_does() {
    let relief = Relief::of(&map());
    let (mut places, mut wrong) = (0, 0);
    for step in 0..120_000u32 {
        let (x, z) = ((step % 380) as f32 - 189.7, (step / 380) as f32 * 3.1 - 700.0);
        let cover = relief.cover(x, z);
        let surface = match (cover.asphalt > 0.0, cover.dust > 0.0) {
            (true, _) if cover.paving > 0.0 => Surface::Paving,
            (true, _) => Surface::Asphalt,
            (false, true) => Surface::Dust,
            (false, false) => Surface::RedEarth,
        };
        places += 1;
        wrong += u32::from(surface != relief.surface(x, z));
    }
    // Where a road fades out next to another one, the two rules differ by some centimetres.
    assert!(wrong * 500 < places, "{wrong} of {places} places differ");
}

/// The longest street of the map like this.
fn longest(map: &Map, is_it: impl Fn(&Street) -> bool) -> Street {
    let streets = map.streets.iter().copied().filter(is_it);
    streets.max_by(|one, other| one.length().total_cmp(&other.length())).unwrap()
}

#[test]
fn good_roads_look_cared_for_except_where_they_meet() {
    let map = map();
    let relief = Relief::of(&map);
    let kept = |(x, z): (f32, f32)| relief.cover(x, z).kept;
    let middle = |street: Street| kept(street.point(street.length() / 2.0, 0.0));
    assert_eq!(middle(longest(&map, |it| it.life == Life::Axis)), 1.0, "the heavy axis");
    assert_eq!(middle(longest(&map, |it| it.quality > 0.9)), 1.0, "a road out");
    assert_eq!(kept((0.0, -150.0)), 0.0, "a crossing");
    assert_eq!(kept((0.0, 40.0)), 0.0, "a worn street");
    assert_eq!(middle(longest(&map, |it| it.quality < 0.15)), 0.0, "bare earth");
}

#[test]
fn paving_stones_cover_their_street_and_end_at_a_better_road() {
    let map = map();
    let relief = Relief::of(&map);
    let paved = longest(&map, |it| it.paving);
    let surface = |(x, z): (f32, f32)| relief.surface(x, z);
    for step in 2..=8_u8 {
        for across in [-3.5, 0.0, 3.5] {
            let at = paved.point(paved.length() * f32::from(step) / 10.0, across);
            assert_eq!(surface(at), Surface::Paving, "at {at:?}");
        }
    }
    let axis = longest(&map, |it| it.life == Life::Axis);
    assert_eq!(surface(axis.point(axis.length() / 2.0, 0.0)), Surface::Asphalt);
    let beside = surface(paved.point(paved.length() / 2.0, 6.5));
    assert!(!matches!(beside, Surface::Paving | Surface::Asphalt), "{beside:?} beside it");
}

#[test]
fn wet_earth_ends_around_the_rim_of_a_hole() {
    let relief = street(7);
    let along = |share: f32| relief.wet_earth(DIP.x, DIP.z + share * DIP.half_length);
    assert_eq!(along(0.0), 1.0);
    assert!((along(1.0) - 0.5).abs() < 1e-5);
    assert_eq!(along(1.6), 0.0);
}

#[test]
fn leaving_a_hole_climbs_and_entering_it_descends() {
    let relief = Relief::flat().with_holes(vec![DIP]);
    let beside = DIP.z - 1.5;
    assert!(relief.climb(DIP.x, beside, (0.0, -1.0), 1.3) > 0.02);
    assert!(relief.climb(DIP.x, beside, (0.0, 1.0), 1.3) < -0.02);
}

fn map() -> Map {
    Map::first(21)
}

/// The street of the older rides did not change when the map came.
#[test]
fn the_worn_main_street_is_the_endless_worn_street() {
    let world = Map { bumps: vec![BUMP], ..map() };
    let (map, street) = (Relief::of(&world), Relief::uneven(21, vec![BUMP]));
    for step in 0..4_700i16 {
        let (x, z) = (f32::from(step % 21) * 0.5 - 5.0, 205.0 - f32::from(step) * 0.1);
        let far = (map.height(x, z) - street.height(x, z)).abs();
        assert!(far < 0.001, "{far} m at {x}, {z}");
        assert_eq!(map.surface(x, z), street.surface(x, z), "at {x}, {z}");
    }
}

#[test]
fn a_part_of_the_ground_is_like_the_whole() {
    let whole = Relief::of(&map()).with_holes(vec![DIP, POTHOLE]);
    for middle in [(0.0, -50.0), (0.0, -150.0), (120.0, 90.0), (60.0, 10.0), (0.0, -620.0)] {
        let area = Area::around(middle, (30.0, 10.0));
        let part = whole.within(&area);
        for step in 0..600i16 {
            let x = area.low.0 + f32::from(step % 25) * 2.5;
            let z = area.low.1 + f32::from(step / 25) * 0.8;
            assert_eq!(part.height(x, z), whole.height(x, z), "at {x}, {z}");
            assert_eq!(part.surface(x, z), whole.surface(x, z), "at {x}, {z}");
            assert_eq!(part.cover(x, z), whole.cover(x, z), "at {x}, {z}");
        }
    }
}

const HILL: Hill = Hill { middle: (60.0, -60.0), radius: 165.0, height: 12.0 };

#[test]
fn a_hill_lifts_the_street_with_its_bumps_and_holes() {
    let level = Relief::of(&map()).with_holes(vec![POTHOLE]);
    let hilly = level.clone().on_hills(vec![HILL]);
    let part = hilly.within(&Area::around((0.0, -50.0), (30.0, 10.0)));
    for step in 0..600i16 {
        let (x, z) = (f32::from(step % 25) * 2.4 - 30.0, f32::from(step / 25) * 0.8 - 60.0);
        let lifted = hilly.height(x, z) - level.height(x, z);
        assert!((lifted - HILL.lifts(x, z)).abs() < 1e-4 && lifted > 4.0, "{lifted} m at {x}, {z}");
        assert_eq!(part.height(x, z), hilly.height(x, z), "at {x}, {z}");
        assert_eq!(hilly.surface(x, z), level.surface(x, z), "at {x}, {z}");
    }
}

#[test]
fn a_hill_climbs_towards_its_top_and_falls_on_the_way_back() {
    let relief = Relief::flat().on_hills(vec![HILL]);
    let half_way = HILL.middle.0 - HILL.radius / 2.0;
    let steep = |towards| relief.steep(half_way, HILL.middle.1, (towards, 0.0));
    assert!((steep(1.0) - HILL.steepest()).abs() < 1e-3, "{}", steep(1.0));
    assert!((steep(1.0) + steep(-1.0)).abs() < 1e-6);
    assert!(HILL.steepest() < Hill::STEEPEST);
}

/// How far a wheel goes up and down along a street, for each metre.
fn shakes(relief: &Relief, street: &Street) -> f32 {
    let height = |step: u16| {
        let (x, z) = street.point(12.0 + f32::from(step) * 0.5, 1.0);
        relief.height(x, z)
    };
    let steps = ((street.length() - 24.0) * 2.0) as u16;
    let ways = (0..steps).map(|step| (height(step + 1) - height(step)).abs());
    ways.sum::<f32>() / f32::from(steps) * 2.0
}

#[test]
fn a_bad_street_shakes_more_than_a_good_one_and_has_no_asphalt() {
    let map = map();
    let relief = Relief::of(&map);
    let good = longest(&map, |it| it.life == Life::Axis);
    let bad = longest(&map, |it| it.quality < 0.15);
    let (smooth, rough) = (shakes(&relief, &good), shakes(&relief, &bad));
    assert!(rough > 1.8 * smooth, "{rough} and {smooth} m for each metre");
    let asphalt = |street: Street| {
        let places = (12..(street.length() - 12.0) as u16).map(f32::from);
        let on = places.map(|along| street.point(along, 0.0));
        let all = on.map(|(x, z)| u32::from(relief.surface(x, z) == Surface::Asphalt));
        all.sum::<u32>() as f32 / (street.length() - 24.0)
    };
    assert!(asphalt(good) > 0.8, "{} of the good street has asphalt", asphalt(good));
    assert_eq!(asphalt(bad), 0.0);
}

#[test]
fn the_ground_of_the_map_has_no_step() {
    let map = map();
    let relief = Relief::of(&map);
    for step in 0..60_000u32 {
        let (x, z) = ((step % 379) as f32 - 189.3, (step / 379) as f32 * 2.51 - 199.0);
        if map.waters.is_near(x, z, 1.0) {
            // A bank is steeper than any street.
            continue;
        }
        for (dx, dz) in [(0.01, 0.0), (0.0, 0.01)] {
            let rise = (relief.height(x + dx, z + dz) - relief.height(x, z)).abs();
            assert!(rise < 0.01 * 0.55, "{rise} m over 1 cm at {x}, {z}");
        }
    }
}

#[test]
fn yards_are_level() {
    let relief = Relief::of(&map());
    for (x, z) in [(34.0, 167.0), (191.0, -41.0), (124.0, 27.0), (57.0, 201.0), (94.0, 24.0)] {
        assert_eq!(relief.height(x, z), 0.0, "at {x}, {z}");
    }
}

#[test]
fn a_part_is_like_the_whole_at_both_ends_of_every_street() {
    let map = map();
    let whole = Relief::of(&map);
    for street in &map.streets {
        for (x, z) in [street.from, street.to] {
            let part = whole.within(&Area::around((x, z), (15.0, 15.0)));
            for step in 0..100_u8 {
                let away = (f32::from(step % 10), f32::from(step / 10));
                let (x, z) = (x + 3.0 * away.0 - 13.5, z + 3.0 * away.1 - 13.5);
                assert_eq!(part.height(x, z), whole.height(x, z), "{x} {z}");
            }
        }
    }
}

#[test]
fn the_road_on_a_bridge_ends_at_its_rails_and_not_beside_them() {
    let map = Map::first(21);
    let relief = Relief::of(&map);
    let paved = map.waters.bridges.iter().filter(|it| it.kind == BridgeKind::Paving);
    let mut seen = 0;
    for bridge in paved {
        let cover = |across: f32| {
            let (x, z) = bridge.point(0.0, across);
            relief.cover(x, z)
        };
        let edge = bridge.half_width;
        assert_eq!(cover(0.0).paving, 1.0);
        assert!(cover(edge - 0.2).paving > 0.0);
        // The picture draws the edge where both are 0, so nothing of the road is on the bank.
        let beside = cover(edge + 0.6);
        assert!(beside.paving < 0.0 && beside.asphalt < 0.0, "{beside:?}");
        // Little by little: a jump makes a black line around the stones.
        for step in 0..48 {
            let [one, next] = [step, step + 1].map(|it| cover(f32::from(it as i16) * 0.1));
            assert!((one.asphalt - next.asphalt).abs() < 0.2, "{one:?} beside {next:?}");
        }
        seen += 1;
    }
    assert!(seen > 0);
}
