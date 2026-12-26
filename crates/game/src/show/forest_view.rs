//! The forest around a village: its trees, and the high grass and bushes below them. Each square of
//! it is one mesh, with a copy of each plant for each step of detail that the camera may see from there.
//! The shader brings each copy in and out little by little.

use std::{collections::BTreeMap, sync::Arc};

use benskin_sim::{forest::Forest, map::Area, quality::Level, relief::Relief};
use bevy::{
    camera::visibility::VisibilityRange, light::NotShadowCaster, platform::collections::HashMap,
    prelude::*,
};

use crate::{
    flora::{Detail, FloraPlugin, Leafy, PlantPaint, Span, Stand, Thicket},
    ground::{self, Piece, Shape, Town},
    mirror::{Eye, not_mirrored},
    quality::{self, QualityChoice},
    travel::{MapStage, OnEachMap},
    view::SeenGround,
    work::Work,
};

mod afar;

use afar::Afar;

/// Side of a square, in metres.
const SQUARE: f32 = 20.0;
/// A square changes this much later on the way out than on the way in, in metres.
const LINGERS: f32 = 4.0;
/// How many meshes appear in one frame.
const IN_A_FRAME: usize = 3;

/// How far from the camera the squares have this much detail, in metres, from near to far. Behind
/// the last one, the trunks in front leave no gap.
fn details(level: Level) -> &'static [(f32, Detail)] {
    match level {
        Level::Least => &[(12.0, Detail::Some), (75.0, Detail::Far)],
        Level::Light => &[(18.0, Detail::Some), (90.0, Detail::Far)],
        Level::Medium => &[(12.0, Detail::Good), (40.0, Detail::Some), (110.0, Detail::Far)],
        Level::Strong => &[(26.0, Detail::Good), (70.0, Detail::Some), (150.0, Detail::Far)],
        Level::Full => &[
            (14.0, Detail::Best),
            (40.0, Detail::Good),
            (90.0, Detail::Some),
            (190.0, Detail::Far),
        ],
    }
}

/// Whether squares with this detail throw a shadow. The shadows of a level end before its trees turn into
/// pictures.
fn has_shadow(level: Level, detail: Detail) -> bool {
    level >= Level::Medium && detail != Detail::Far
}

/// Up to where the forest shows, in metres.
fn reach(level: Level) -> f32 {
    details(level).last().map_or(0.0, |it| it.0)
}

/// Each step of detail with the distances between which a plant shows it. From the last one on, nothing
/// of it shows.
fn steps(level: Level) -> impl Iterator<Item = (Span, Detail)> {
    let gone = Span::before(reach(level));
    let starts = std::iter::once(0.0).chain(details(level).iter().map(|it| it.0));
    starts.zip(details(level)).map(move |(from, &(until, detail))| {
        (Span::new(from, if until < reach(level) { until } else { gone }), detail)
    })
}

/// A square is right until the distances to it have changed by this much, in metres. Those far away
/// change their detail slowly.
fn stays_right(away: f32) -> f32 {
    4.0 + 0.1 * away
}

/// The steps that a plant this far away may show while its square is right. The next mesh comes a
/// little late.
fn steps_at(level: Level, away: f32) -> impl Iterator<Item = (Span, Detail)> {
    const LATE: f32 = 5.0;
    let margin = stays_right(away) + LATE;
    let last = details(level).last().map(|it| it.1);
    // Squares go as a whole at the end of the forest.
    steps(level).filter(move |(span, detail)| {
        span.may_show(if Some(*detail) == last { away.min(span.until()) } else { away }, margin)
    })
}

/// Whether some plants of a square may show more than one step when it is seen from here.
fn is_mixed(level: Level, area: &Area, from: Vec2) -> bool {
    let (near, far) = (area.distance(from.x, from.y), furthest(area, from));
    let mut all = steps_at(level, near).chain(steps_at(level, far)).map(|it| it.1);
    let first = all.next();
    all.any(|it| Some(it) != first)
}

/// The distance to the furthest corner of a square.
fn furthest(area: &Area, from: Vec2) -> f32 {
    corners(area).map(|it| it.distance(from)).into_iter().fold(0.0, f32::max)
}

fn corners(area: &Area) -> [Vec2; 4] {
    let ((left, top), (right, bottom)) = (area.low, area.high);
    [(left, top), (right, top), (left, bottom), (right, bottom)].map(Vec2::from)
}

/// Whether a square that grew for one place needs its next mesh at another one.
fn is_outdated(level: Level, area: &Area, grew: Vec2, now: Vec2) -> bool {
    let near = area.distance(now.x, now.y);
    let moved = if near < SQUARE {
        grew.distance(now)
    } else {
        let change = |it: Vec2| (it.distance(grew) - it.distance(now)).abs();
        corners(area).map(change).into_iter().fold(0.0, f32::max)
    };
    moved > stays_right(near) && (is_mixed(level, area, grew) || is_mixed(level, area, now))
}

/// Between which distances the picture of a tree shows.
fn portraits_show(level: Level) -> Span {
    let all = details(level);
    let from = all.len().checked_sub(2).map_or(0.0, |it| all[it].0);
    Span::new(from, Span::before(reach(level)))
}

/// The renderer leaves out pixels only of a thing that comes and goes. The forest never goes: the shader
/// decides it for each plant.
fn always_dithered() -> VisibilityRange {
    VisibilityRange { start_margin: 0.0..0.0, end_margin: 1e6..2e6, use_aabb: false }
}

/// From one place for grass or a bush to the next, in metres.
const UNDERGROWTH: f32 = SQUARE / 24.0;

/// Only one in so many places, in each direction, holds something. All of these hold something up close
/// too.
fn stride(detail: Detail) -> u16 {
    match detail {
        Detail::Best | Detail::Good => 1,
        Detail::Some => 2,
        Detail::Far => 4,
    }
}

/// From one place for a young tree to the next, in metres.
const SAPLINGS: f32 = 3.2;

/// Shows the forest.
pub struct ForestViewPlugin;

impl Plugin for ForestViewPlugin {
    fn build(&self, app: &mut App) {
        if !app.is_plugin_added::<FloraPlugin>() {
            app.add_plugins(FloraPlugin);
        }
        app.init_resource::<Squares>().on_each_map(MapStage::After, || prepare).add_systems(
            Update,
            (grow_and_go, show, afar::grow, afar::show).chain().run_if(resource_exists::<Wood>),
        );
    }
}

/// What a square needs to grow. A map without a forest has none.
#[derive(Resource)]
struct Wood {
    forest: Forest,
    pieces: Vec<Piece>,
    stand: Option<Arc<Stand>>,
}

/// The squares around the camera, by column and row.
#[derive(Resource, Default)]
struct Squares {
    level: Option<Level>,
    here: BTreeMap<(i32, i32), (Entity, Detail)>,
    /// Where the camera was when each of them last began to grow.
    grew: HashMap<Entity, Vec2>,
}

/// A square of the forest.
#[derive(Component)]
struct Trees;

/// The next mesh of a square, while another thread makes it. The old one stays until then.
#[derive(Component)]
struct Growing {
    work: Option<Work<Option<Mesh>>>,
    has_shadow: bool,
}

fn prepare(mut commands: Commands, town: Res<Town>, mut squares: ResMut<Squares>) {
    // The trees of the last map left with it. The new ones take their models again.
    *squares = Squares::default();
    commands.insert_resource(Afar::default());
    let Some(forest) = Forest::of(&town.0) else {
        commands.remove_resource::<Wood>();
        return;
    };
    let pieces = ground::stretches(&town.0).into_iter().flat_map(|it| it.pieces).collect();
    commands.insert_resource(Wood { forest, pieces, stand: None });
}

fn area_of((column, row): (i32, i32)) -> Area {
    let half = SQUARE / 2.0;
    Area::around((column as f32 * SQUARE, row as f32 * SQUARE), (half, half))
}

/// The detail of a square at this distance, or `None` where it does not show. It keeps the one it
/// has a little longer.
fn detail_at(level: Level, distance: f32, now: Option<Detail>) -> Option<Detail> {
    let fits = |by: f32| details(level).iter().find(|(until, _)| distance < until + by);
    let wanted = fits(0.0).map(|it| it.1);
    let lingers = fits(LINGERS).map(|it| it.1);
    if now.is_some() && lingers == now { now } else { wanted }
}

/// Starts the squares that the camera comes close to, and removes the ones that it leaves.
fn grow_and_go(
    mut commands: Commands,
    mut wood: ResMut<Wood>,
    shape: Res<Shape>,
    choice: Option<Res<QualityChoice>>,
    camera: Single<&Transform, Eye>,
    growing: Query<(), With<Growing>>,
    mut squares: ResMut<Squares>,
) {
    let level = quality::now(choice);
    if squares.level.replace(level) != Some(level) {
        squares.grew.clear();
        for (entity, _) in std::mem::take(&mut squares.here).into_values() {
            commands.entity(entity).despawn();
        }
        wood.stand = Some(Arc::new(Stand::grown(details(level).iter().map(|it| it.1))));
    }
    let Some(stand) = wood.stand.clone() else { return };
    let at = camera.translation.xz();
    let Vec2 { x, y: z } = at;
    let Squares { here, grew, .. } = &mut *squares;
    here.retain(|&square, &mut (entity, detail)| {
        let distance = area_of(square).distance(x, z);
        let stays = detail_at(level, distance, Some(detail)).is_some();
        if !stays {
            grew.remove(&entity);
            commands.entity(entity).despawn();
        }
        stays
    });
    let around = (reach(level) / SQUARE).ceil() as i32 + 1;
    let (column, row) = ((x / SQUARE).round() as i32, (z / SQUARE).round() as i32);
    let near = (-around..=around)
        .flat_map(|dx| (-around..=around).map(move |dz| (column + dx, row + dz)))
        .map(|square| (area_of(square).distance(x, z), square));
    // The nearest ones grow first.
    let mut near: Vec<_> = near.collect();
    near.sort_by(|one, other| one.0.total_cmp(&other.0));
    for (distance, square) in near {
        let (area, old) = (area_of(square), here.get(&square).copied());
        let Some(detail) = detail_at(level, distance, old.map(|it| it.1)) else { continue };
        // One that still grows comes first, or a fast bike would never see any.
        let is_right = |entity: Entity| {
            grew.get(&entity).is_none_or(|grew| !is_outdated(level, &area, *grew, at))
        };
        if old.is_some_and(|it| growing.contains(it.0) || it.1 == detail && is_right(it.0)) {
            continue;
        }
        let (forest, stand) = (wood.forest.clone(), Arc::clone(&stand));
        let near = wood.pieces.iter().filter(|piece| piece.area().overlaps(&area));
        let pieces: Vec<Piece> = near.copied().collect();
        let relief = shape.0.within(&area.grown(SQUARE));
        let work = Work::start(move || {
            grown(&forest, &relief, &pieces, (square, area), &stand, (level, at)).mesh()
        });
        let growing = Growing { work: Some(work), has_shadow: has_shadow(level, detail) };
        let entity = if let Some((entity, _)) = old {
            commands.entity(entity).insert(growing);
            entity
        } else {
            let (x, z) = area.middle();
            let place = Transform::from_xyz(x, 0.0, z);
            commands.spawn((Name::new("Forest"), Trees, growing, place, Visibility::default())).id()
        };
        here.insert(square, (entity, detail));
        grew.insert(entity, at);
    }
}

/// Everything that grows on a square, around its middle, for a camera about here.
fn grown(
    forest: &Forest,
    relief: &Relief,
    pieces: &[Piece],
    ((column, row), area): ((i32, i32), Area),
    stand: &Stand,
    (level, camera): (Level, Vec2),
) -> Thicket {
    let seen = SeenGround::within(relief, pieces, &area);
    let (middle_x, middle_z) = area.middle();
    let foot = |x: f32, z: f32| Vec3::new(x - middle_x, seen.height(x, z), z - middle_z);
    let steps_from = |x: f32, z: f32| steps_at(level, camera.distance(Vec2::new(x, z)));
    let mut thicket = Thicket::default();
    for tree in forest.trees(&area) {
        for step in steps_from(tree.at.0, tree.at.1) {
            thicket.tree(&tree, foot(tree.at.0, tree.at.1), stand, step);
        }
    }
    let part = forest.within(&area);
    let seed = u64::from(column.cast_unsigned()) << 32 | u64::from(row.cast_unsigned());
    // What grows at a place is the same in every step of detail.
    let of_place = |place: u16, kind: u64| {
        let mut rng = fastrand::Rng::with_seed(seed ^ (u64::from(place) << 48) ^ kind);
        rng.u64(..);
        rng
    };
    let count = (SQUARE / UNDERGROWTH).round() as u16;
    let nearest = steps_at(level, area.distance(camera.x, camera.y));
    let nearest = nearest.map(|it| stride(it.1)).min().unwrap_or(1);
    let is_one_of = |place: u16, stride: u16| {
        (place % count).is_multiple_of(stride) && (place / count).is_multiple_of(stride)
    };
    for place in (0..count * count).filter(|it| is_one_of(*it, nearest)) {
        let mut rng = of_place(place, 0x6a55);
        let x = area.low.0 + (f32::from(place % count) + rng.f32()) * UNDERGROWTH;
        let z = area.low.1 + (f32::from(place / count) + rng.f32()) * UNDERGROWTH;
        let (thick, light) = (part.undergrowth(x, z), part.light(x, z));
        // In the shade, less grows.
        if rng.f32() < thick * (0.45 + 0.55 * light) {
            for step in steps_from(x, z).filter(|it| is_one_of(place, stride(it.1))) {
                thicket.undergrowth(foot(x, z), (thick, light), step, &mut rng.clone());
            }
        }
    }
    let count = (SQUARE / SAPLINGS) as u16;
    for place in 0..count * count {
        let mut rng = of_place(place, 0x5a91);
        let along = |step: u16, share: f32| (f32::from(step) + share) * SQUARE / f32::from(count);
        let x = area.low.0 + along(place % count, rng.f32());
        let z = area.low.1 + along(place / count, rng.f32());
        if rng.f32() < part.undergrowth(x, z) * (1.0 - part.light(x, z)) {
            for step in steps_from(x, z) {
                thicket.sapling(foot(x, z), step, &mut rng.clone());
            }
        }
    }
    thicket
}

/// Shows the squares whose mesh is ready, a few in each frame, from the nearest on. Where frames take
/// longer, more go in each, or the plants would come after the bike.
fn show(
    mut commands: Commands,
    time: Res<Time<Real>>,
    paint: Res<PlantPaint>,
    camera: Single<&Transform, Eye>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut squares: Query<(Entity, &Transform, &mut Growing), Without<Camera3d>>,
) {
    let count = IN_A_FRAME as f32 * (time.delta_secs() * 60.0).clamp(1.0, 3.0);
    let is_ready = |growing: &Growing| growing.work.as_ref().is_some_and(Work::is_ready);
    let ready = squares.iter_mut().filter(|(_, _, growing)| is_ready(growing));
    let away = |place: &Transform| place.translation.xz().distance(camera.translation.xz());
    let mut ready: Vec<_> = ready.map(|(it, place, growing)| (away(place), it, growing)).collect();
    ready.sort_by(|one, other| one.0.total_cmp(&other.0));
    for (_, entity, mut growing) in ready.into_iter().take(count as usize) {
        let Some(work) = growing.work.take() else { continue };
        let has_shadow = growing.has_shadow;
        let mut square = commands.entity(entity);
        square.remove::<(Growing, NotShadowCaster)>();
        let Some(mesh) = work.finish() else {
            square.remove::<Mesh3d>();
            continue;
        };
        // The next mesh takes the place of the last one. The engine would count a square whose mesh went
        // and came back as one more square.
        let material: MeshMaterial3d<Leafy> = MeshMaterial3d(paint.leaves.clone());
        square.insert((Mesh3d(meshes.add(mesh)), material, always_dithered(), not_mirrored()));
        if !has_shadow {
            square.insert(NotShadowCaster);
        }
    }
}

#[cfg(test)]
mod tests;
