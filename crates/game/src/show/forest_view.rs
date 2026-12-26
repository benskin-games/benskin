//! The forest around a village: its trees, and the high grass and bushes below them. Each square of
//! it is one mesh. A square gets fewer leaves the further away it is.

use std::{collections::BTreeMap, sync::Arc};

use benskin_sim::{
    forest::{Forest, Tree},
    map::Area,
    quality::Level,
    relief::Relief,
};
use bevy::{light::NotShadowCaster, prelude::*};

use crate::{
    flora::{Detail, FloraPlugin, Leafy, Net, PlantPaint, Stand, Thicket, holds},
    ground::{self, Piece, Shape, Town},
    mirror::{Eye, not_mirrored},
    quality::{self, QualityChoice},
    travel::{Journey, MapStage, OnEachMap, Over, RidesOver, rides_over},
    view::SeenGround,
    work::Work,
};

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
        Level::Least => &[(8.0, Detail::Some), (75.0, Detail::Far)],
        Level::Light => &[(16.0, Detail::Some), (90.0, Detail::Far)],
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

/// How far around the camera the squares throw a shadow, in metres.
fn shadows(level: Level) -> f32 {
    match level {
        Level::Least | Level::Light => 0.0,
        Level::Medium => 30.0,
        Level::Strong => 50.0,
        Level::Full => 70.0,
    }
}

/// From one place for grass or a bush to the next, in metres.
fn apart(detail: Detail) -> f32 {
    match detail {
        Detail::Best => 0.62,
        Detail::Good => 0.8,
        Detail::Some => 1.5,
        Detail::Far => 3.2,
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
        app.init_resource::<Squares>()
            .on_each_map(MapStage::After, || prepare)
            .add_systems(RidesOver, keep)
            .add_systems(Update, (grow_and_go, show).chain().run_if(resource_exists::<Wood>));
    }
}

/// What a square needs to grow. A map without a forest has none.
#[derive(Resource)]
struct Wood {
    forest: Forest,
    pieces: Vec<Piece>,
    stands: Vec<(Detail, Arc<Stand>)>,
}

/// The squares around the camera, by column and row in the country.
#[derive(Resource, Default)]
struct Squares {
    level: Option<Level>,
    here: BTreeMap<(i32, i32), (Entity, Detail)>,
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

fn prepare(
    mut commands: Commands,
    town: Res<Town>,
    journey: Option<Res<Journey>>,
    (mut squares, wood): (ResMut<Squares>, Option<Res<Wood>>),
) {
    let stays = rides_over(journey);
    if !stays {
        // The trees of the last map left with it. The new ones take their models again.
        *squares = Squares::default();
    }
    let Some(forest) = Forest::of(town.0.shown()) else {
        for (entity, _) in std::mem::take(&mut *squares).here.into_values() {
            commands.entity(entity).try_despawn();
        }
        commands.remove_resource::<Wood>();
        return;
    };
    let pieces = ground::stretches(town.0.shown()).into_iter().flat_map(|it| it.pieces).collect();
    let stands = wood.filter(|_| stays).map(|it| it.stands.clone());
    if stands.is_none() {
        // The next frame grows them for its level.
        squares.level = None;
    }
    commands.insert_resource(Wood { forest, pieces, stands: stands.unwrap_or_default() });
}

/// The forest around a rider who comes over a gate stays: the same one grows on both maps.
fn keep(over: Res<Over>, squares: Res<Squares>) {
    squares.here.values().for_each(|it| over.keep(it.0));
}

/// The part of the country that a square covers.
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
    (shape, town): (Res<Shape>, Res<Town>),
    choice: Option<Res<QualityChoice>>,
    camera: Single<&Transform, Eye>,
    mut squares: ResMut<Squares>,
) {
    let level = quality::now(choice);
    if squares.level.replace(level) != Some(level) {
        for (entity, _) in std::mem::take(&mut squares.here).into_values() {
            commands.entity(entity).despawn();
        }
        let stand = |&(_, detail): &(f32, Detail)| (detail, Arc::new(Stand::grown(detail)));
        wood.stands = details(level).iter().map(stand).collect();
    }
    let net = Net::over(town.0.region);
    let (x, z) = net.out(camera.translation.xz()).into();
    squares.here.retain(|&square, &mut (entity, detail)| {
        let distance = area_of(square).distance(x, z);
        let stays = detail_at(level, distance, Some(detail)).is_some();
        if !stays {
            commands.entity(entity).despawn();
        }
        stays
    });
    let reach = details(level).last().map_or(0.0, |it| it.0);
    let around = (reach / SQUARE).ceil() as i32 + 1;
    let (column, row) = ((x / SQUARE).round() as i32, (z / SQUARE).round() as i32);
    let near = (-around..=around)
        .flat_map(|dx| (-around..=around).map(move |dz| (column + dx, row + dz)))
        .map(|square| (area_of(square).distance(x, z), square));
    // The nearest ones grow first.
    let mut near: Vec<_> = near.collect();
    near.sort_by(|one, other| one.0.total_cmp(&other.0));
    for (distance, square) in near {
        let (area, old) = (area_of(square), squares.here.get(&square).copied());
        let Some(detail) = detail_at(level, distance, old.map(|it| it.1)) else { continue };
        if old.is_some_and(|it| it.1 == detail) {
            continue;
        }
        let Some((_, stand)) = wood.stands.iter().find(|it| it.0 == detail) else { continue };
        let (forest, stand) = (wood.forest.clone(), Arc::clone(stand));
        let part = net.part(&area);
        let near = wood.pieces.iter().filter(|piece| piece.area().overlaps(&part));
        let pieces: Vec<Piece> = near.copied().collect();
        let relief = shape.0.within(&part.grown(SQUARE));
        let work = Work::start(move || {
            grown(&forest, &relief, &pieces, (net, square), &stand, detail).mesh()
        });
        let growing = Growing { work: Some(work), has_shadow: distance < shadows(level) };
        let entity = if let Some((entity, _)) = old {
            commands.entity(entity).insert(growing);
            entity
        } else {
            let place = net.place(area.middle().into());
            commands.spawn((Name::new("Forest"), Trees, growing, place, Visibility::default())).id()
        };
        squares.here.insert(square, (entity, detail));
    }
}

/// Everything that grows on a square, around its middle, on the metres of the country.
fn grown(
    forest: &Forest,
    relief: &Relief,
    pieces: &[Piece],
    (net, (column, row)): (Net, (i32, i32)),
    stand: &Stand,
    detail: Detail,
) -> Thicket {
    let area = area_of((column, row));
    let on_map = net.part(&area);
    let seen = SeenGround::within(relief, pieces, &on_map);
    let middle = Vec2::from(area.middle());
    let foot = |at: Vec2| {
        let (away, on_map) = (at - middle, net.back(at));
        Vec3::new(away.x, seen.height(on_map.x, on_map.y), away.y)
    };
    let mut thicket = Thicket::default();
    for tree in forest.trees(&on_map) {
        let at = net.out(tree.at.into());
        if holds(&area, at) {
            thicket.tree(&Tree { turn: net.turned(tree.turn), ..tree }, foot(at), stand);
        }
    }
    let part = forest.within(&on_map);
    let undergrowth = |at: Vec2| {
        let at = net.back(at);
        (part.undergrowth(at.x, at.y), part.light(at.x, at.y))
    };
    let seed = u64::from(column.cast_unsigned()) << 32 | u64::from(row.cast_unsigned());
    let mut rng = fastrand::Rng::with_seed(seed ^ 0x6a55);
    let step = apart(detail);
    let count = (SQUARE / step) as u16;
    for place in 0..count * count {
        let x = area.low.0 + (f32::from(place % count) + rng.f32()) * step;
        let z = area.low.1 + (f32::from(place / count) + rng.f32()) * step;
        let at = Vec2::new(x, z);
        let (thick, light) = undergrowth(at);
        // In the shade, less grows.
        if rng.f32() < thick * (0.45 + 0.55 * light) {
            thicket.undergrowth(foot(at), (thick, light), detail, &mut rng);
        }
    }
    let count = (SQUARE / SAPLINGS) as u16;
    for place in 0..count * count {
        let mut rng = fastrand::Rng::with_seed(seed ^ u64::from(place) << 48 ^ 0x5a91);
        rng.u64(..);
        let along = |step: u16, share: f32| (f32::from(step) + share) * SQUARE / f32::from(count);
        let x = area.low.0 + along(place % count, rng.f32());
        let z = area.low.1 + along(place / count, rng.f32());
        let at = Vec2::new(x, z);
        let (thick, light) = undergrowth(at);
        if rng.f32() < thick * (1.0 - light) {
            thicket.sapling(foot(at), detail, &mut rng);
        }
    }
    thicket
}

/// Shows the squares whose mesh is ready, a few in each frame.
fn show(
    mut commands: Commands,
    paint: Res<PlantPaint>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut squares: Query<(Entity, &mut Growing)>,
) {
    let is_ready = |growing: &Growing| growing.work.as_ref().is_some_and(Work::is_ready);
    let ready = squares.iter_mut().filter(|(_, growing)| is_ready(growing));
    for (entity, mut growing) in ready.take(IN_A_FRAME) {
        let Some(work) = growing.work.take() else { continue };
        let has_shadow = growing.has_shadow;
        let mut square = commands.entity(entity);
        square.remove::<(Growing, Mesh3d, NotShadowCaster)>();
        let Some(mesh) = work.finish() else { continue };
        let material: MeshMaterial3d<Leafy> = MeshMaterial3d(paint.leaves.clone());
        square.insert((Mesh3d(meshes.add(mesh)), material, not_mirrored()));
        if !has_shadow {
            square.insert(NotShadowCaster);
        }
    }
}

#[cfg(test)]
mod tests;
