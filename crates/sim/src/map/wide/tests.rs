use super::*;
use crate::{
    country::Seam,
    grass::Grass,
    map::{ObjectKind, Street},
    power::{Cable, Network},
    region::Region,
    relief::Relief,
};

/// Both maps of a gate show the same things up to here from it, in metres.
const SAME: f32 = 300.0;

fn away((x, z): Place, (to_x, to_z): Place) -> f32 {
    (x - to_x).hypot(z - to_z)
}

/// Two maps that a road joins, each with the ground behind its gate.
fn both(one: Region, other: Region) -> [Map; 2] {
    let [one, other] = [one, other].map(|region| Arc::new(Map::of(region, 21)));
    let wide = |map: &Arc<Map>, there: &Arc<Map>| {
        Map::clone(map).beside(std::slice::from_ref(there)).shown().clone()
    };
    [wide(&one, &other), wide(&other, &one)]
}

/// The two maps of every gate.
fn pairs() -> Vec<[Map; 2]> {
    let maps = Region::ALL.map(|region| Map::of(region, 21));
    let gates = maps.iter().flat_map(|map| map.gates.iter().map(|gate| (map.region, gate.to)));
    let once = gates.filter(|(one, other)| Seam::between(*one, *other).narrow == *one);
    once.map(|(one, other)| both(one, other)).collect()
}

/// Things near the gate, on the metres of the first map.
fn near<T: Shown>(maps: &[Map; 2], all: impl Fn(&Map) -> Vec<T>) -> [Vec<Place>; 2] {
    let [one, other] = maps;
    let gate = *one.alone().gate_to(other.region).unwrap();
    let there = other.region.laid().seen_from(one.region.laid());
    let near = |things: Vec<Place>| {
        let mut near: Vec<_> = things.into_iter().filter(|at| away(*at, gate.at) < SAME).collect();
        near.sort_by(|one, other| one.partial_cmp(other).unwrap());
        near
    };
    [
        near(all(one).iter().map(Shown::place).collect()),
        near(all(other).iter().map(|it| there.out(it.place())).collect()),
    ]
}

fn assert_same(both: [Vec<Place>; 2]) {
    assert!(!both[0].is_empty());
    assert_same_or_none(both);
}

fn assert_same_or_none([one, other]: [Vec<Place>; 2]) {
    let alone = |these: &[Place], those: &[Place]| {
        let is_alone = |at: &&Place| those.iter().all(|it| away(*it, **at) > 0.05);
        these.iter().filter(is_alone).copied().collect::<Vec<_>>()
    };
    let nothing = Vec::new();
    assert_eq!((alone(&one, &other), alone(&other, &one)), (nothing.clone(), nothing));
}

#[test]
fn the_same_houses_trees_poles_and_wires_are_on_both_maps_of_a_gate() {
    for maps in pairs() {
        assert_same_things(&maps);
    }
}

fn assert_same_things(maps: &[Map; 2]) {
    println!("{:?} and {:?}", maps[0].region, maps[1].region);
    assert_same(near(maps, Map::buildings));
    assert_same(near(maps, Map::objects));
    assert_same_or_none(near(maps, Map::vehicles));
    let [one, other] = maps;
    let gate = one.alone().gate_to(other.region).unwrap();
    let there = other.region.laid().seen_from(one.region.laid());
    let wires = |map: &Map| {
        let network = Network::of(map);
        let middle = |cable: &Cable| {
            let [from, to] = network.ends(cable);
            ((from[0] + to[0]) / 2.0, (from[2] + to[2]) / 2.0)
        };
        network.cables.iter().map(middle).collect::<Vec<_>>()
    };
    let is_near = |at: &Place| away(*at, gate.at) < SAME;
    let near_the_gate: Vec<_> = wires(one).into_iter().filter(is_near).collect();
    let those = wires(other).into_iter().map(|at| there.out(at)).filter(is_near);
    assert_eq!(
        near_the_gate.is_empty(),
        !maps[0].objects().iter().any(|it| { it.kind == ObjectKind::PowerPole && is_near(&it.at) })
    );
    assert_same_or_none([near_the_gate, those.collect()]);
    let trees = |map: &Map, middle: Place| {
        let area = Area::around(middle, (SAME, SAME));
        Grass::of(map).groves().trees(&area).into_iter().map(|it| it.at).collect::<Vec<_>>()
    };
    let here = |at: &Place| away(*at, gate.at) < SAME;
    let one: Vec<_> = trees(one, gate.at).into_iter().filter(here).collect();
    let other = trees(other, there.back(gate.at)).into_iter().map(|at| there.out(at));
    assert_same([one, other.filter(here).collect()]);
}

#[test]
fn the_ground_is_the_same_on_both_maps_of_a_gate() {
    for [one, other] in pairs() {
        println!("{:?} and {:?}", one.region, other.region);
        assert_same_ground(&one, &other);
    }
}

fn assert_same_ground(one: &Map, other: &Map) {
    let relief = |map: &Map| Relief::of(map.alone()).and_behind(map, Relief::of);
    let grounds = [relief(one), relief(other)];
    let grass = [Grass::of(one), Grass::of(other)];
    let gate = one.alone().gate_to(other.region).unwrap();
    let there = other.region.laid().seen_from(one.region.laid());
    let soils = [one.soils(), other.soils()];
    let (in_x, in_z) = gate.inwards;
    let mut before: Option<f32> = None;
    for along in -200..200_i16 {
        for across in [-25.0, -3.0, 0.0, 2.0, 12.0] {
            let along = f32::from(along);
            let place = |along: f32| {
                let (x, z) = gate.at;
                (x + in_x * along - in_z * across, z + in_z * along + in_x * across)
            };
            let ((x, z), (to_x, to_z)) = (place(along), there.back(place(along)));
            assert!(one.has_ground(x, z), "no ground at {along}, {across}");
            assert!(other.has_ground(to_x, to_z), "no ground at {along}, {across} there");
            let heights = [
                one.region.zero() + grounds[0].height(x, z),
                other.region.zero() + grounds[1].height(to_x, to_z),
            ];
            assert!((heights[0] - heights[1]).abs() < 0.005, "{heights:?} at {along}, {across}");
            let thick = [grass[0].thickness(x, z), grass[1].thickness(to_x, to_z)];
            assert!((thick[0] - thick[1]).abs() < 0.02, "{thick:?} at {along}, {across}");
            let rain = [soils[0].drinks(x, z), soils[1].drinks(to_x, to_z)];
            assert!((rain[0] - rain[1]).abs() < 0.01, "{rain:?} at {along}, {across}");
            if across == 0.0 && along.abs() < 100.0 {
                // No step where the maps meet.
                let step = before.map_or(0.0, |before| (heights[0] - before).abs());
                assert!(step < 0.2, "a step of {step} m at {along}");
                before = Some(heights[0]);
            }
        }
    }
}

/// The water around each gate, with its bridges and the ground under it.
#[test]
fn a_river_goes_on_behind_a_gate() {
    const STEP: u16 = 4;
    let mut wet = Vec::new();
    for [one, other] in pairs() {
        let gate = one.alone().gate_to(other.region).unwrap().at;
        let there = other.region.laid().seen_from(one.region.laid());
        let (mut both, mut border) = (0, 0);
        for number in 0..150 * 150_u16 {
            let step = |number: u16| f32::from(number * STEP) - SAME;
            let (x, z) = (gate.0 + step(number / 150), gate.1 + step(number % 150));
            let (to_x, to_z) = there.back((x, z));
            let depths = [one.waters.depth(x, z), other.waters.depth(to_x, to_z)];
            assert!((depths[0] - depths[1]).abs() < 0.3, "{depths:?} m at {x}, {z}");
            both += u32::from(depths[0] > 0.1);
            let is_there = one.joins().any(|(join, _)| join.over_there((x, z)).is_some());
            border += u32::from(depths[0] > 0.1 && is_there);
        }
        if both > 0 {
            wet.push((one.region, other.region, border > 0 && border < both));
        }
    }
    // The great river crosses two borders. The mountain town and the one at the end of the second road
    // have others.
    use Region::{FirstRoad, ForestVillage, LargeTown, MarketTown, MountainTown, SecondRoad};
    let crosses = [
        (LargeTown, FirstRoad, true),
        (FirstRoad, MountainTown, false),
        (FirstRoad, ForestVillage, true),
        (MountainTown, SecondRoad, false),
        (SecondRoad, MarketTown, false),
    ];
    assert_eq!(wet, crosses);
}

#[test]
fn a_map_that_shows_the_next_one_stays_the_same_map() {
    let own = Map::of(Region::MountainTown, 21);
    let map = own.clone().beside(&[Arc::new(Map::of(Region::FirstRoad, 21))]);
    assert_eq!(map, own);
    assert_ne!(*map.shown(), own);
    assert_eq!(*map.shown().alone(), own);
    assert_eq!(map.buildings(), own.buildings());
    assert!(map.shown().buildings().len() > own.buildings().len());
    // Nothing but the first few hundred metres.
    let gate = own.gate_to(Region::FirstRoad).unwrap();
    let far = map.shown().ground.iter().map(|it| away(it.middle(), gate.at));
    assert!(far.skip(own.ground.len()).all(|away| away < SEES + SQUARE));
    let behind = map.shown().gate_to(Region::FirstRoad).unwrap();
    assert!((away(behind.at, gate.at) - SEES).abs() < 30.0, "the road ends at {:?}", behind.at);
}

#[test]
fn every_map_knows_the_earth_of_all_the_ground_that_shows() {
    let maps = Region::ALL.map(|region| Arc::new(Map::of(region, 21)));
    for map in &maps {
        let wide = Map::clone(map).beside(&maps);
        let soils = wide.shown().soils();
        for (x, z) in wide.shown().ground.iter().flat_map(Area::squares).map(|it| it.middle()) {
            let known: f32 = soils.shares(x, z).iter().sum();
            assert!((known - 1.0).abs() < 0.001, "{:?} at {x}, {z}: {known}", map.region);
        }
    }
}

/// A town can lie beside its own gate, and even past it. The next map must not take that ground.
#[test]
fn every_street_stays_on_the_ground_of_its_own_map() {
    let maps = Region::ALL.map(|region| Arc::new(Map::of(region, 21)));
    let mut lost = Vec::new();
    for map in &maps {
        let wide = Map::clone(map).beside(&maps);
        let taken = |street: &&Street| {
            let steps = (street.length() / 5.0) as u16;
            (0..=steps).map(|step| street.point(f32::from(step) * 5.0, 0.0)).any(|at| {
                // The road itself ends at its gate.
                map.gates.iter().all(|gate| away(at, gate.at) > 20.0) && !wide.shown().is_own(at)
            })
        };
        let count = map.streets.iter().filter(taken).count();
        if count > 0 {
            let houses = map.buildings();
            let gone = houses.iter().filter(|it| !wide.shown().is_own(it.area.middle())).count();
            lost.push((map.region, count, gone));
        }
    }
    assert_eq!(lost, [], "streets, and houses, that the next map takes");
}
