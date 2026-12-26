//! Shows the ground along the water, the water itself, the coast beyond the map, and the road on the
//! bridges.
//!
//! The banks lie in square parts of the map. Near the player, each shows the very pieces that the
//! bike rides on, and further away a level copy with few triangles. A whole group of parts that is
//! far away is one mesh, because the graphics chip draws each mesh by itself.

use std::collections::BTreeMap;

use benskin_sim::{map::Area, quality::Level, water::Waters};
use bevy::{camera::visibility::VisibilityRange, light::NotShadowCaster, prelude::*};

use crate::{
    ground::Town,
    mirror::{Eye, not_mirrored},
    open_water::Rivers,
    quality::{self, QualityChoice},
    travel::{MapStage, OnEachMap},
    view::Earth,
};

mod sheet;

use sheet::Sheet;

/// Side of a part, in metres.
const PART: f32 = 120.0;
/// So many parts, along each side, are one mesh from far.
const GROUP: f32 = 5.0;
/// Further than the camera sees, in metres.
const OUT_OF_SIGHT: f32 = 4_000.0;
/// The sea beyond the map shows once the camera is this near to it, in metres.
const SEA_SEEN: f32 = 900.0;

/// The ground and the water in one part of the map: near the player, or as they look from far.
#[derive(Component, Clone, Copy, PartialEq)]
struct Part {
    is_far: bool,
}

/// The far copy of one part or of its whole group, and the ground of this group. Only one of the two
/// shows at a time.
#[derive(Component, Clone, Copy)]
struct Far {
    group: Area,
    is_joined: bool,
}

impl Part {
    /// Up to how far the pieces show that the bike rides on, and up to how far the copies do.
    fn ends(level: Level) -> (f32, f32) {
        // A river is a thin line from there, and on the light levels the town ends sooner.
        if level.is_light() { (170.0, 420.0) } else { (240.0, OUT_OF_SIGHT) }
    }

    /// From how far the middle of the part shows like this, and up to how far.
    fn range(self, level: Level) -> VisibilityRange {
        let (near, last) = Self::ends(level);
        let (from, until) = if self.is_far { (near, last) } else { (0.0, near) };
        VisibilityRange::abrupt(from, until)
    }
}

/// A mesh of the ground or of the water that this module shows.
#[derive(Component)]
pub(crate) struct BesideWater;

/// The coast and the sea where the map has no ground, and where the sea starts along `z`.
#[derive(Component)]
struct OpenSea(f32);

/// Shows the rivers and the sea.
pub(crate) struct BanksViewPlugin;

impl Plugin for BanksViewPlugin {
    fn build(&self, app: &mut App) {
        app.on_each_map(MapStage::After, || dress).add_systems(
            Update,
            (
                follow_the_level.run_if(resource_exists_and_changed::<QualityChoice>),
                join_what_is_far,
                (hide_the_sea, hide_what_is_upstream),
            ),
        );
    }
}

/// The rivers just beyond the map, and the ground that they are in.
#[derive(Component)]
struct Upstream(Area);

/// The squares of the water in each part of the map with sides of this length, and the middle of that
/// part.
fn parts(waters: &Waters, side: f32) -> Vec<(Vec2, Vec<Area>)> {
    let mut parts: BTreeMap<(i32, i32), Vec<Area>> = BTreeMap::new();
    for square in waters.squares() {
        let part = (Vec2::from(square.middle()) / side).floor().as_ivec2();
        parts.entry(part.into()).or_default().push(*square);
    }
    let middle = |(x, z): (i32, i32)| (IVec2::new(x, z).as_vec2() + 0.5) * side;
    parts.into_iter().map(|(part, squares)| (middle(part), squares)).collect()
}

fn dress(
    mut commands: Commands,
    town: Res<Town>,
    mut meshes: ResMut<Assets<Mesh>>,
    (earth, rivers): (Res<Earth>, Res<Rivers>),
    choice: Option<Res<QualityChoice>>,
) {
    let waters = &town.0.waters;
    let level = quality::now(choice);
    let mut show =
        |ground: Sheet, water: Sheet, middle: Vec2, part: Option<Part>, far: Option<Far>| {
            let place = Transform::from_xyz(middle.x, 0.0, middle.y);
            let mut parent = commands.spawn((Name::new("Banks"), place, Visibility::default()));
            for (sheet, is_water) in [(ground, false), (water, true)] {
                let Some(mesh) = sheet.mesh(middle) else { continue };
                parent.with_children(|parent| {
                    let mesh = Mesh3d(meshes.add(mesh));
                    let mut shown =
                        parent.spawn((BesideWater, mesh, NotShadowCaster, not_mirrored()));
                    if is_water {
                        shown.insert(MeshMaterial3d(rivers.0.clone()));
                    } else {
                        shown.insert(MeshMaterial3d(earth.0.clone()));
                    }
                    if let Some(part) = part {
                        shown.insert((part, part.range(level)));
                    }
                    if let Some(far) = far {
                        let shows = if far.is_joined { Visibility::Hidden } else { default() };
                        shown.insert((far, shows));
                    }
                });
            }
            parent.id()
        };
    let around = |middle: Vec2, side: f32| Area::around(middle.into(), (side / 2.0, side / 2.0));
    let group_side = GROUP * PART;
    for (middle, squares) in parts(waters, PART) {
        let near = waters.within(&around(middle, PART + 40.0));
        let (ground, water) = sheet::near(&near, &squares);
        show(ground, water, middle, Some(Part { is_far: false }), None);
        let (ground, water) = sheet::far(&near, &squares);
        let group = around(((middle / group_side).floor() + 0.5) * group_side, group_side);
        let far = Far { group, is_joined: false };
        show(ground, water, middle, Some(Part { is_far: true }), Some(far));
    }
    for (middle, squares) in parts(waters, group_side) {
        let near = waters.within(&around(middle, group_side + 40.0));
        let (ground, water) = sheet::far(&near, &squares);
        let far = Far { group: around(middle, group_side), is_joined: true };
        show(ground, water, middle, None, Some(far));
    }
    let rivers = sheet::upstream(&town.0)
        .map(|(ground, water, area)| (show(ground, water, Vec2::ZERO, None, None), area));
    let sea = sheet::beyond_the_coast(&town.0)
        .map(|(ground, water, starts)| (show(ground, water, Vec2::ZERO, None, None), starts));
    if let Some((rivers, area)) = rivers {
        commands.entity(rivers).insert(Upstream(area));
    }
    if let Some((sea, starts)) = sea {
        commands.entity(sea).insert(OpenSea(starts));
    }
}

fn follow_the_level(
    choice: Option<Res<QualityChoice>>,
    mut parts: Query<(&Part, &mut VisibilityRange)>,
) {
    let level = quality::now(choice);
    for (part, mut shown) in &mut parts {
        *shown = part.range(level);
    }
}

/// Shows a group of parts as one mesh once the player is so far from all of it that each part would
/// show its far copy.
fn join_what_is_far(
    choice: Option<Res<QualityChoice>>,
    eye: Query<&Transform, Eye>,
    mut copies: Query<(&Far, &mut Visibility)>,
) {
    let Ok(eye) = eye.single() else { return };
    let (near, last) = Part::ends(quality::now(choice));
    for (far, mut shown) in &mut copies {
        let distance = far.group.distance(eye.translation.x, eye.translation.z);
        let shows = far.is_joined == (distance > near) && distance < last;
        shown.set_if_neq(if shows { Visibility::Inherited } else { Visibility::Hidden });
    }
}

/// In the north of the town, haze and houses hide the sea, so nobody pays for its pixels.
fn hide_the_sea(eye: Query<&Transform, Eye>, mut sea: Query<(&OpenSea, &mut Visibility)>) {
    let Ok(eye) = eye.single() else { return };
    for (sea, mut shown) in &mut sea {
        let is_near = sea.0 - eye.translation.z < SEA_SEEN;
        shown.set_if_neq(if is_near { Visibility::Inherited } else { Visibility::Hidden });
    }
}

/// The rivers beyond the map show no further than the ones on it.
fn hide_what_is_upstream(
    choice: Option<Res<QualityChoice>>,
    eye: Query<&Transform, Eye>,
    mut rivers: Query<(&Upstream, &mut Visibility)>,
) {
    let Ok(eye) = eye.single() else { return };
    let (_, last) = Part::ends(quality::now(choice));
    for (rivers, mut shown) in &mut rivers {
        let is_near = rivers.0.distance(eye.translation.x, eye.translation.z) < last;
        shown.set_if_neq(if is_near { Visibility::Inherited } else { Visibility::Hidden });
    }
}
