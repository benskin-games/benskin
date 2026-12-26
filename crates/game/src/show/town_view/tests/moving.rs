//! What moves stays on what it moves on: the wheels of cars on the road, and feet on floors.

use std::ops::Range;

use avian3d::prelude::Collider;
use benskin_sim::{
    cars::{DRIVES, lanes},
    floors::Floors,
    map::{Building, Lot},
};

use super::{standing::Seen, *};
use crate::{
    bumps, cars,
    cars_view::sprung,
    ground::{Shape, Town},
    standing,
    way_home::raised,
};

/// Where the lowest point of a tyre may be, from the road that the player sees, in metres. The road is
/// drawn with flat pieces, so a tyre is never exactly on it.
const TYRE: Range<f32> = -0.05..0.05;
/// Nearly every wheel is this close.
const MOST_TYRES: Range<f32> = -0.03..0.03;
/// Where a foot may be, from the floor that the player sees, in metres. It lifts before a step.
const FOOT: Range<f32> = -0.04..0.36;
/// From one measured place to the next, in metres.
const STEP: f32 = 0.7;
/// This far before a door, only its frame and its step are still to come, in metres.
const BEFORE: f32 = 0.15;
/// The size of the wheels of the cars that drive, in metres.
const RADIUS: f32 = 0.33;

#[test]
fn the_wheels_of_every_car_stay_on_the_road_while_it_drives() {
    let (shape, town) = (Shape::default(), Town::default());
    let mut ground = Seen::new();
    let (mut wrong, mut close, mut all) = (Vec::new(), 0, 0);
    for lane in lanes(&town.0) {
        let places = (-3000..3000i16).map(|it| f32::from(it) * STEP);
        for along in places.filter(|&it| lane.goes_on(it)) {
            let road = |at: (f32, f32)| cars::road(&shape, &town, at);
            let kind = DRIVES[(along / STEP).abs() as usize % DRIVES.len()];
            let car = standing::on_its_tyres(kind, lane.at(along), lane.ahead(along), road);
            for (aside, ahead) in kind.tyres() {
                let axle = Vec3::new(aside, RADIUS, ahead);
                let up = sprung(&car, axle, road);
                // How far the wheel would still have to move, on the ground that is drawn.
                let drawn = std::cell::RefCell::new(&mut ground);
                let left = standing::above_a_wheel(&car, axle, |(x, z)| {
                    let bump = bumps::above_the_road(&town.0.bumps, (x, z));
                    drawn.borrow_mut().height(x, z) + bump
                });
                all += 1;
                close += u32::from(MOST_TYRES.contains(&(up - left)));
                if !TYRE.contains(&(up - left)) {
                    wrong.push(format!("{kind:?} at {}: {:.3}", car.translation, up - left));
                }
            }
        }
    }
    assert!(wrong.is_empty(), "{} wheels: {:#?}", wrong.len(), &wrong[..wrong.len().min(20)]);
    assert!(all > 10_000 && close * 200 > all * 199, "{close} of {all} wheels");
}

/// The whole model of each look, as something that a ray hits.
fn solids() -> HashMap<Look, Collider> {
    let solid = |mesh: &Mesh| {
        let corners = mesh.attribute(Mesh::ATTRIBUTE_POSITION).unwrap().as_float3().unwrap();
        let corners = corners.iter().copied().map(Vec3::from).collect();
        let order: Vec<u32> = mesh.indices().unwrap().iter().map(|it| it as u32).collect();
        let triangles = (0..order.len() / 3).map(|at| [0, 1, 2].map(|it| order[3 * at + it]));
        Collider::trimesh(corners, triangles.collect())
    };
    let raised =
        MADE.looks.iter().filter(|(look, _)| !look.floor().is_empty() || !look.door().is_empty());
    raised.map(|(&look, details)| (look, solid(&details[0]))).collect()
}

/// How far a ray goes before it hits the model.
fn free(solid: &Collider, from: Vec3, way: Vec3, most: f32) -> f32 {
    solid.cast_ray(Vec3::ZERO, Quat::IDENTITY, from, way, most, false).map_or(most, |hit| hit.0)
}

/// The way of someone from the street to the door, in the space of the model, with its front at `+z`.
/// It ends at the door itself.
fn way_in(look: Look, solid: &Collider) -> Vec<Vec3> {
    let front = look.size().z / 2.0;
    let mut corners = vec![(look.door()[0].0, -1.0)];
    corners.extend(look.door());
    let mut way = Vec::new();
    // Above its highest floor, a stair does not stop the ray.
    let up = look.floor().iter().map(|it| it.up).fold(0.0, f32::max);
    for leg in corners.windows(2) {
        let [from, to] = [leg[0], leg[1]].map(|(aside, deep)| Vec3::new(aside, 0.0, front - deep));
        let (ahead, long) = (Dir3::new(to - from).unwrap(), from.distance(to));
        let chest = free(solid, from + Vec3::Y * (up + 1.3), *ahead, long);
        way.extend(
            (0..1000u16)
                .map(|it| f32::from(it) * 0.05)
                .take_while(|it| *it < chest - BEFORE)
                .map(|it| from + ahead * it),
        );
        if chest < long {
            return way;
        }
    }
    way
}

/// The floors of one building that stands on level ground, with its front at `+z`.
fn floors_of(look: Look) -> Floors {
    let mut floors = Floors::default();
    if let Look::Building(kind, variant) = look {
        let (width, depth, height) = kind.size();
        let area = Lot::around((0.0, 0.0), (width / 2.0, depth / 2.0), (1.0, 0.0));
        let building = Building { kind, area, height, towards: (0.0, 1.0), variant };
        floors.add(&building, 0.0, look.floor());
    }
    floors
}

#[test]
fn people_walk_on_the_veranda_and_not_in_it() {
    let (shape, town) = (Shape::default(), Town::default());
    let (solids, floors) = (solids(), raised(&town, &shape).0);
    let mut ways = HashMap::new();
    let mut wrong = Vec::new();
    for building in town.0.buildings() {
        let look = Look::of(building.kind, building.variant);
        let Some(solid) = solids.get(&look).filter(|_| !look.door().is_empty()) else { continue };
        let house = standing::building(&building, &shape);
        for &at in &*ways.entry(look).or_insert_with(|| way_in(look, solid)) {
            let place = house * at;
            let foot = floors.height((place.x, place.z), shape.0.height(place.x, place.z));
            let above = at.with_y(foot - house.translation.y + 1.0);
            let floor = above.y - free(solid, above, Vec3::NEG_Y, 3.0);
            // Beside its floor, the model leaves the ground free.
            let floor = (house.translation.y + floor).max(shape.0.height(place.x, place.z));
            if !FOOT.contains(&(foot - floor)) {
                wrong.push(format!("{look:?} at {at}: {:.2}", foot - floor));
            }
        }
    }
    assert!(ways.len() > 15, "{} kinds of doors", ways.len());
    assert!(wrong.is_empty(), "{} places: {:#?}", wrong.len(), &wrong[..wrong.len().min(20)]);
}

#[test]
fn nothing_stands_in_front_of_a_door() {
    for (look, solid) in solids().into_iter().filter(|it| !it.0.door().is_empty()) {
        let (way, floors) = (way_in(look, &solid), floors_of(look));
        for pair in way.windows(2) {
            let ahead = pair[1] - pair[0];
            let up = floors.height((pair[0].x, pair[0].z), 0.0);
            let up = up.max(floors.height((pair[1].x, pair[1].z), 0.0));
            for shin in [0.15, 0.4] {
                let from = pair[0] + Vec3::Y * (up + shin);
                let long = ahead.length();
                assert!(free(&solid, from, ahead / long, long) >= long, "{look:?} at {}", pair[0]);
            }
        }
    }
}

#[test]
fn each_floor_is_where_the_model_has_it() {
    for (look, solid) in solids() {
        for slab in look.floor() {
            let (left, right) = slab.sides;
            let (back, front) = slab.ends;
            let inner =
                [(left + 0.1, front - 0.05), (right - 0.1, front - 0.05), (left + 0.1, back + 0.1)];
            for (x, z) in inner {
                let from = Vec3::new(x, slab.up + 0.04, z);
                let gap = free(&solid, from, Vec3::NEG_Y, 1.0);
                assert!((0.02..0.06).contains(&gap), "{look:?} {slab:?} at {x}, {z}: {gap}");
            }
        }
    }
}

/// Other towns have buildings that the first map has not.
#[test]
fn people_walk_on_the_floor_of_every_building_with_a_door() {
    for (look, solid) in solids().into_iter().filter(|it| !it.0.door().is_empty()) {
        let floors = floors_of(look);
        for at in way_in(look, &solid) {
            let foot = floors.height((at.x, at.z), 0.0);
            let floor = foot + 1.0 - free(&solid, at.with_y(foot + 1.0), Vec3::NEG_Y, 3.0);
            assert!(FOOT.contains(&(foot - floor.max(0.0))), "{look:?} at {at}: {foot}, {floor}");
        }
    }
}
