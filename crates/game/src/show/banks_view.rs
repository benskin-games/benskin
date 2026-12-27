//! Shows the ground along the water, the water itself, the coast beyond the map, and the road on the
//! bridges.
//!
//! The banks lie in square parts of the map. Near the player, each shows the very pieces that the
//! bike rides on, and further away a level copy with few triangles. All level copies that show are one
//! mesh, because the graphics chip draws each mesh by itself. The light levels join the near ones too.

use std::collections::BTreeMap;

use benskin_sim::{map::Area, quality::Level};
use bevy::{camera::visibility::VisibilityRange, light::NotShadowCaster, prelude::*};

use crate::{
    ground::{Shape, Town},
    mirror::{Eye, not_mirrored},
    open_water::Rivers,
    quality::{self, QualityChoice},
    travel::{MakesAhead, MapStage, OfAMap, OnEachMap, ThisMap},
    view::Earth,
};

mod coast;
mod edge;
mod lake;
mod sheet;

use sheet::Sheet;

/// Side of a part, in metres. The smaller it is, the fewer triangles far away belong to a part that is
/// near, but on the high levels each part is a mesh of its own.
const PART: f32 = 80.0;
/// A copy shows for sure from this much further on, in metres: the camera moves on after this module
/// has looked. It leaves the joined mesh a little later, so that it does not come and go.
const FOR_SURE: f32 = 3.0;
const STAYS: f32 = 1.5;
/// Further than the camera sees, in metres.
const OUT_OF_SIGHT: f32 = 4_000.0;
/// The sea beyond the map shows once the camera is this near to it, in metres.
const SEA_SEEN: f32 = 900.0;

/// The ground and the water in one part of the map: near the player, or as they look from far.
#[derive(Component, Clone, Copy, PartialEq)]
struct Part {
    is_far: bool,
}

/// The look of the ground or of the water in one part, with its corners where they are on the map.
#[derive(Component)]
struct Look {
    mesh: Mesh,
    is_water: bool,
    is_far: bool,
}

/// All looks of the ground or of the water that show now, in one mesh.
#[derive(Component)]
struct Joined {
    these: Vec<Entity>,
    is_water: bool,
}

impl Part {
    /// Up to how far the pieces show that the bike rides on, and up to how far the copies do.
    fn ends(level: Level) -> (f32, f32) {
        // They reach to the middle of a part, so its near corner is up to 57 m closer.
        // A river is a thin line from there, and on the light levels the town ends sooner.
        if level.is_light() { (142.0, 420.0) } else { (212.0, OUT_OF_SIGHT) }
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
        app.makes_ahead::<Banks>().on_each_map(MapStage::After, || dress).add_systems(
            Update,
            (
                follow_the_level.run_if(resource_exists_and_changed::<QualityChoice>),
                join_what_is_far,
                hide_the_sea,
            ),
        );
    }
}

/// These squares in each part of the map with sides of this length, and the middle of that part.
fn parts(squares: &[Area], side: f32) -> Vec<(Vec2, Vec<Area>)> {
    let mut parts: BTreeMap<(i32, i32), Vec<Area>> = BTreeMap::new();
    for square in squares {
        let part = (Vec2::from(square.middle()) / side).floor().as_ivec2();
        parts.entry(part.into()).or_default().push(*square);
    }
    let middle = |(x, z): (i32, i32)| (IVec2::new(x, z).as_vec2() + 0.5) * side;
    parts.into_iter().map(|(part, squares)| (middle(part), squares)).collect()
}

/// Ground or water with its corners around a middle.
struct Made {
    middle: Vec2,
    part: Option<Part>,
    ground: Option<Mesh>,
    water: Option<Mesh>,
}

impl Made {
    fn new(sheets: (Sheet, Sheet), middle: Vec2, part: Option<Part>) -> Self {
        let (ground, water) = sheets;
        Self { middle, part, ground: ground.mesh(middle), water: water.mesh(middle) }
    }
}

/// Everything that this module shows of a map, and the sea beyond it.
struct Banks {
    parts: Vec<Made>,
    sea: Option<(Made, f32)>,
}

impl OfAMap for Banks {
    fn of(town: &Town, shape: &Shape) -> Self {
        let waters = &town.0.shown().waters;
        let [near, far] = [false, true].map(|is_far| Some(Part { is_far }));
        let around =
            |middle: Vec2, side: f32| Area::around(middle.into(), (side / 2.0, side / 2.0));
        let mut all = Vec::new();
        for (middle, squares) in parts(waters.squares(), PART) {
            let these = waters.within(&around(middle, PART + 40.0));
            all.push(Made::new(sheet::near(&shape.0, &these, &squares), middle, near));
            all.push(Made::new(sheet::far(&shape.0, waters, &these, &squares), middle, far));
        }
        for (middle, squares) in parts(&sheet::beyond_the_ground(town.0.shown()), PART) {
            all.push(Made::new(sheet::near(&shape.0, waters, &squares), middle, near));
            all.push(Made::new(sheet::far(&shape.0, waters, waters, &squares), middle, far));
        }
        let sea = coast::beyond_the_coast(&town.0)
            .map(|(ground, water, starts)| (Made::new((ground, water), Vec2::ZERO, None), starts));
        Self { parts: all, sea }
    }
}

fn dress(
    mut commands: Commands,
    map: ThisMap,
    mut meshes: ResMut<Assets<Mesh>>,
    (earth, rivers): (Res<Earth>, Res<Rivers>),
    choice: Option<Res<QualityChoice>>,
) {
    let Banks { parts, sea } = map.part();
    let level = quality::now(choice);
    let mut show = |Made { middle, part, ground, water }| {
        let place = Transform::from_xyz(middle.x, 0.0, middle.y);
        let mut parent = commands.spawn((Name::new("Banks"), place, Visibility::default()));
        for (mesh, is_water) in [(ground, false), (water, true)] {
            let Some(mesh) = mesh else { continue };
            let look = part.map(|Part { is_far }| {
                let mesh = mesh.clone().translated_by(place.translation);
                Look { mesh, is_water, is_far }
            });
            parent.with_children(|parent| {
                let mesh = Mesh3d(meshes.add(mesh));
                let mut shown = parent.spawn((BesideWater, mesh, NotShadowCaster, not_mirrored()));
                if is_water {
                    shown.insert(MeshMaterial3d(rivers.0.clone()));
                } else {
                    shown.insert(MeshMaterial3d(earth.0.clone()));
                }
                if let Some(part) = part {
                    shown.insert((part, part.range(level)));
                }
                if let Some(look) = look {
                    shown.insert((look, Visibility::default()));
                }
            });
        }
        parent.id()
    };
    for part in parts {
        show(part);
    }
    if let Some((sea, starts)) = sea {
        let sea = show(sea);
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

/// Shows one mesh of the ground and one of the water for all far copies that the camera would see, and
/// on the light levels for the near ones too. They have few triangles, so a new mesh takes no time.
fn join_what_is_far(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    (earth, rivers, choice): (Res<Earth>, Res<Rivers>, Option<Res<QualityChoice>>),
    eye: Query<&Transform, Eye>,
    mut copies: Query<(Entity, &Look, &GlobalTransform, &mut Visibility)>,
    shown: Query<(Entity, &Joined)>,
) {
    let Ok(eye) = eye.single() else { return };
    let level = quality::now(choice);
    let (near, last) = Part::ends(level);
    for is_water in [false, true] {
        let old = shown.iter().find(|(_, it)| it.is_water == is_water);
        let before = old.map_or(&[][..], |(_, it)| &it.these);
        let shows = |copy: Entity, is_far: bool, at: &GlobalTransform| {
            let away = eye.translation.distance(at.translation());
            let for_sure = if before.contains(&copy) { FOR_SURE - STAYS } else { FOR_SURE };
            if is_far {
                away > near + for_sure && away < last
            } else {
                level.is_light() && away < near - for_sure
            }
        };
        let these = copies.iter().filter(|(copy, look, at, _)| {
            look.is_water == is_water && shows(*copy, look.is_far, at)
        });
        let these: Vec<Entity> = these.map(|(copy, ..)| copy).collect();
        if these == before {
            continue;
        }
        if let Some((old, _)) = old {
            commands.entity(old).despawn();
        }
        let joined = these.iter().filter_map(|&it| Some(copies.get(it).ok()?.1.mesh.clone()));
        let joined = joined.reduce(|mut all, mesh| {
            // All of them have the same attributes, so this cannot fail.
            let _ = all.merge(&mesh);
            all
        });
        for (copy, look, _, mut visibility) in &mut copies {
            if look.is_water == is_water {
                let is_alone = !these.contains(&copy);
                let shows = if is_alone { Visibility::Inherited } else { Visibility::Hidden };
                visibility.set_if_neq(shows);
            }
        }
        let Some(joined) = joined else { continue };
        let look = (Mesh3d(meshes.add(joined)), BesideWater, NotShadowCaster, not_mirrored());
        let mut shown =
            commands.spawn((Name::new("Banks from far"), Joined { these, is_water }, look));
        if is_water {
            shown.insert(MeshMaterial3d(rivers.0.clone()));
        } else {
            shown.insert(MeshMaterial3d(earth.0.clone()));
        }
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

#[cfg(test)]
mod tests {
    use benskin_sim::quality::{Platform, Quality};
    use bevy::ecs::system::RunSystemOnce;

    use super::*;

    #[test]
    fn each_copy_shows_once_wherever_the_player_is() {
        let mut world = World::new();
        world.init_resource::<Assets<Mesh>>();
        world.insert_resource(Earth(Handle::default()));
        world.insert_resource(Rivers(Handle::default()));
        world.insert_resource(QualityChoice { tier: Quality::Low, platform: Platform::Phone });
        let camera = world.spawn((Camera3d::default(), Transform::default())).id();
        let kinds = [(false, false), (false, true), (true, false), (true, true)];
        for (part, (is_far, is_water)) in (0..8i16).flat_map(|part| kinds.map(|it| (part, it))) {
            let place = GlobalTransform::from_xyz(f32::from(part) * PART, 0.0, 0.0);
            let look = Look { mesh: Mesh::from(Cuboid::from_length(1.0)), is_water, is_far };
            world.spawn((look, Part { is_far }, place, Visibility::default()));
        }
        for x in (-500..1_300i16).step_by(7).map(f32::from) {
            world.entity_mut(camera).insert(Transform::from_xyz(x, 4.0, 0.0));
            world.run_system_once(join_what_is_far).unwrap();
            let eye = Vec3::new(x, 4.0, 0.0);
            let mut copies = world.query::<(Entity, &Part, &GlobalTransform, &Visibility)>();
            let mut joined = world.query::<&Joined>();
            let joined: Vec<Entity> =
                joined.iter(&world).flat_map(|it| it.these.iter().copied()).collect();
            for (copy, part, place, visibility) in copies.iter(&world) {
                let range = part.range(Level::Light);
                let is_seen = range.is_visible_at_all(eye.distance(place.translation()));
                let alone = usize::from(is_seen && *visibility != Visibility::Hidden);
                let together = joined.iter().filter(|it| **it == copy).count();
                assert_eq!(alone + together, usize::from(is_seen), "from {x}");
            }
        }
    }
}
