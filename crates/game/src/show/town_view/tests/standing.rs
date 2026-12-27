//! Nothing of the town sinks into the ground, hangs in the air or goes through something else.

use std::collections::BTreeMap;

use avian3d::{collision::collider::contact_query::intersection_test, prelude::Collider};
use benskin_sim::{
    clutter,
    map::{BuildingKind, VehicleKind},
    water::Waters,
};

use super::*;
use crate::{
    ground::{Grid, Piece, stretches},
    lamps, standing,
};

/// The lowest and the highest place of a foot, from the ground that the player sees, in metres. The
/// ground has bumps that no table and no car can follow. Beside a wheel, nobody sees this much.
const FEET: std::ops::Range<f32> = -0.11..0.1;
/// The same for a house on a hill: the bottom of the blocks under it, 90 cm below its foot. They reach
/// the ground everywhere, and at most 1 m of the slope behind the house lies above its foot.
const BLOCKS: std::ops::Range<f32> = -1.9..0.1;
/// The same for the mast on the hill, whose wall goes around it.
const MAST: std::ops::Range<f32> = -0.25..0.1;
/// The same for a vehicle: none of its tyres is in the ground. On a hump, one of them hangs over it.
const TYRES: std::ops::Range<f32> = -0.06..0.15;
/// What is this close to the lowest point of a model touches the ground, in metres.
const FOOT: f32 = 0.04;
/// How far the wheels of a model may be from where the rule has them, in metres. A tyre has few
/// corners, and the lowest are not always right below its axle.
const WHEEL_OFF: f32 = 0.1;

/// Everything that stands on the map, and where.
fn things() -> Vec<(Look, Transform)> {
    let (map, shape) = (street::map(), Shape::default());
    let buildings = map.buildings().into_iter();
    let buildings =
        buildings.map(|it| (Look::of(it.kind, it.variant), standing::building(&it, &shape)));
    let objects = map.objects().into_iter();
    let objects = objects
        .map(|it| (Look::of_object(it.kind, Vec2::from(it.at)), standing::object(&it, &shape)));
    let vehicles = map.vehicles().into_iter();
    let vehicles = vehicles.map(|it| (Look::Vehicle(it.kind), standing::vehicle(&it, &shape)));
    let lamps = map.lamps().into_iter().map(|it| (Look::Lamp, lamps::place_of(&it, &shape)));
    let kept = clutter::clutter(&map).into_iter();
    let kept = kept.map(|it| (Look::Beside(it.kind), standing::kept(&it, &shape)));
    let all = buildings.chain(objects).chain(vehicles).chain(lamps).chain(kept);
    // Leaves reach over fences and roofs, and roots go into the earth.
    all.filter(|(look, _)| !look.is_plant()).collect()
}

fn corners(mesh: &Mesh) -> Vec<Vec3> {
    let corners = mesh.attribute(Mesh::ATTRIBUTE_POSITION).unwrap().as_float3().unwrap();
    corners.iter().copied().map(Vec3::from).collect()
}

/// The corners of a model that touch the ground.
fn feet(mesh: &Mesh) -> Vec<Vec3> {
    let mut corners = corners(mesh);
    let lowest = corners.iter().map(|it| it.y).fold(f32::MAX, f32::min);
    corners.retain(|it| it.y < lowest + FOOT);
    corners
}

/// The ground that the player sees and that the bike rides on.
pub(super) struct Seen {
    shape: Shape,
    waters: Waters,
    pieces: Vec<Piece>,
    grids: BTreeMap<usize, Grid>,
}

impl Seen {
    pub(super) fn new() -> Self {
        let pieces = stretches(&street::map()).into_iter().flat_map(|it| it.pieces).collect();
        let waters = street::map().waters;
        Self { shape: Shape::default(), waters, pieces, grids: BTreeMap::new() }
    }

    /// What carries this look here. A boat lies on the beach or floats.
    fn under(&mut self, look: Look, x: f32, z: f32) -> f32 {
        let bed = self.shape.0.bed(x, z);
        match look {
            Look::Beside(kind) if kind.is_boat() && bed < 0.0 => bed.max(standing::boats::AFLOAT),
            _ => self.height(x, z),
        }
    }

    pub(super) fn height(&mut self, x: f32, z: f32) -> f32 {
        // No piece of the ground lies there: the player sees the road of the bridge.
        if let Some(bridge) = self.waters.bridge_at(x, z) {
            let (along, across) = bridge.locate(x, z);
            return self.shape.0.deck(bridge).height(along, across);
        }
        // The yards between the streets have no bumps.
        let Some(at) = self.pieces.iter().position(|it| it.area().contains(x, z)) else {
            return self.shape.0.lifted(x, z);
        };
        let piece = &self.pieces[at];
        let grid =
            self.grids.entry(at).or_insert_with(|| piece.grid(&self.shape.0.within(&piece.area())));
        let (x, z) = (x - piece.middle.0, z - piece.middle.1);
        let (wide, all) = (grid.columns as usize, &grid.corners);
        let column = all[..wide].partition_point(|it| it.x <= x).clamp(1, wide - 1) - 1;
        let rows = all.len() / wide;
        let row = (0..rows).filter(|row| all[row * wide].z <= z).count().clamp(1, rows - 1) - 1;
        let first = row * wide + column;
        let [here, aside, ahead, across] =
            [first, first + 1, first + wide, first + wide + 1].map(|it| all[it]);
        let (right, down) = ((x - here.x) / (aside.x - here.x), (z - here.z) / (ahead.z - here.z));
        if right + down < 1.0 {
            here.y + (aside.y - here.y) * right + (ahead.y - here.y) * down
        } else {
            across.y + (ahead.y - across.y) * (1.0 - right) + (aside.y - across.y) * (1.0 - down)
        }
    }
}

#[test]
fn everything_stands_on_the_ground_that_the_player_sees() {
    let mut ground = Seen::new();
    let mut touching: HashMap<Look, Vec<Vec3>> = HashMap::new();
    let mut wrong = Vec::new();
    for (look, place) in things() {
        let feet = touching.entry(look).or_insert_with(|| feet(&MADE.looks[&look][0]));
        let (mut low, mut high) = (f32::MAX, f32::MIN);
        for foot in feet {
            let foot = place * *foot;
            let above = foot.y - ground.under(look, foot.x, foot.z);
            (low, high) = (low.min(above), high.max(above));
        }
        let feet = match look {
            Look::Vehicle(_) => TYRES,
            Look::Building(BuildingKind::HillHouse, _) => BLOCKS,
            Look::Building(BuildingKind::HillMast, _) => MAST,
            _ => FEET,
        };
        if low < feet.start || high > feet.end {
            wrong.push(format!("{look:?} at {}: {low:.2} to {high:.2}", place.translation));
        }
    }
    assert!(wrong.is_empty(), "{} things: {wrong:#?}", wrong.len());
}

#[test]
fn nothing_goes_through_something_else() {
    let solids: HashMap<Look, (Collider, f32)> = MADE
        .looks
        .iter()
        .filter(|(look, _)| !look.is_plant())
        .map(|(&look, details)| {
            let corners = corners(&details[0]);
            let reach = corners.iter().map(|it| it.xz().length()).fold(0.0, f32::max);
            let order: Vec<u32> =
                details[0].indices().unwrap().iter().map(|it| it as u32).collect();
            let triangles = (0..order.len() / 3).map(|at| [0, 1, 2].map(|it| order[3 * at + it]));
            let solid = Collider::trimesh(corners, triangles.collect());
            (look, (solid, reach))
        })
        .collect();
    let widest = solids.values().map(|it| it.1).fold(0.0, f32::max);
    let mut things = things();
    things.sort_by(|one, other| one.1.translation.x.total_cmp(&other.1.translation.x));
    let is_wall = |look: Look| matches!(look, Look::Building(BuildingKind::YardWall, _));
    let mut wrong = Vec::new();
    for (at, &(look, place)) in things.iter().enumerate() {
        let (solid, reach) = &solids[&look];
        let near = things[at + 1..]
            .iter()
            .take_while(|it| it.1.translation.x - place.translation.x < reach + widest);
        for &(other, beside) in near {
            let (its_solid, its_reach) = &solids[&other];
            let apart = place.translation.xz().distance(beside.translation.xz());
            // The walls around one yard join.
            if apart > reach + its_reach || (is_wall(look) && is_wall(other)) {
                continue;
            }
            let (from, to) = (place.translation, beside.translation);
            if intersection_test(solid, from, place.rotation, its_solid, to, beside.rotation)
                .unwrap()
            {
                wrong.push(format!("{look:?} and {other:?} at {from}"));
            }
        }
    }
    assert!(wrong.is_empty(), "{} pairs: {wrong:#?}", wrong.len());
}

#[test]
fn the_rule_knows_where_the_wheels_of_each_model_are() {
    for kind in VehicleKind::ALL {
        let feet = feet(&MADE.looks[&Look::Vehicle(kind)][0]);
        let tyres = kind.tyres().map(Vec2::from);
        let nearest = |foot: Vec2| {
            let away = tyres.iter().map(|tyre| tyre.distance(foot));
            away.fold(f32::MAX, f32::min)
        };
        for tyre in tyres {
            let own: Vec<Vec2> = feet
                .iter()
                .map(|it| it.xz())
                .filter(|&foot| foot.distance(tyre) <= nearest(foot))
                .collect();
            let (low, high) = own
                .iter()
                .fold((Vec2::MAX, Vec2::MIN), |(low, high), &it| (low.min(it), high.max(it)));
            let off = low.midpoint(high) - tyre;
            assert!(off.abs().max_element() < WHEEL_OFF, "{kind:?}: {tyre} is off by {off}");
        }
    }
}
