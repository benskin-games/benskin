//! Stones that lie on the earth around the camera: gravel, broken rock and shells. Each kind of earth
//! has its own colours, sizes and number of them. Only the level for a computer with a graphics card
//! shows them. `ground_stones.wesl` paints those that are too small to stand out.

use std::{collections::BTreeMap, f32::consts::TAU};

use benskin_sim::{
    map::{Area, Map, STRIP},
    quality::Level,
    relief::Relief,
    soil::{Soil, Soils},
    verge::Verge,
};
use bevy::{camera::visibility::VisibilityRange, light::NotShadowCaster, prelude::*};

use crate::{
    flora::{FloraPlugin, Leafy, Net, PlantPaint, Solid},
    ground::{self, Piece, Shape, Town},
    measured::measured,
    mirror::{Eye, not_mirrored},
    quality::QualityChoice,
    travel::{Journey, MapStage, OnEachMap, Over, RidesOver, rides_over},
    view::SeenGround,
    work::Work,
};

mod heap;

use heap::Heap;

/// Side of a square of stones that is one mesh, in metres.
const SQUARE: f32 = 13.0;
/// How far from the camera they lie, in metres. Further away, a stone is thinner than two pixels.
const REACH: f32 = 30.0;
/// A square goes away this much further than where it appears, in metres.
const LINGERS: f32 = 4.0;

/// A square: its column and its row.
type Square = (i32, i32);

/// Shows the stones on the earth.
pub struct PebblesPlugin;

impl Plugin for PebblesPlugin {
    fn build(&self, app: &mut App) {
        if !app.is_plugin_added::<FloraPlugin>() {
            app.add_plugins(FloraPlugin);
        }
        app.init_resource::<Squares>()
            .on_each_map(MapStage::After, || prepare)
            .add_systems(RidesOver, keep)
            .add_systems(Update, (lay_and_lift, show).chain().run_if(resource_exists::<Field>));
    }
}

/// What the stones need to know, and their material.
#[derive(Resource)]
struct Field {
    earth: Earth,
    pieces: Vec<Piece>,
    material: Handle<Leafy>,
}

/// Where stones may lie, and which ones.
#[derive(Clone)]
struct Earth {
    verge: Verge,
    solid: Solid,
    soils: Soils,
    ground: Vec<Area>,
}

impl Earth {
    fn of(map: &Map, solid: Solid) -> Self {
        let (verge, soils) = (Verge::of(map), map.soils());
        Self { verge, solid, soils, ground: map.ground.clone() }
    }

    fn within(&self, area: &Area) -> Self {
        let (verge, solid) = (self.verge.within(area), self.solid.within(area));
        Self { verge, solid, soils: self.soils.clone(), ground: self.ground.clone() }
    }
}

/// The squares around the camera, by their place in the country.
#[derive(Resource, Default)]
struct Squares(BTreeMap<Square, Entity>);

/// The mesh of a square, while another thread makes it.
#[derive(Component)]
struct Laying(Option<Work<Option<Mesh>>>);

fn prepare(
    mut commands: Commands,
    town: Res<Town>,
    (mut squares, journey): (ResMut<Squares>, Option<Res<Journey>>),
    (solid, paint): (Res<Solid>, Res<PlantPaint>),
) {
    if !rides_over(journey) {
        // Those of the last map left with it.
        squares.0.clear();
    }
    let map = town.0.shown();
    let earth = Earth::of(map, solid.clone());
    let pieces = ground::stretches(map).into_iter().flat_map(|it| it.pieces).collect();
    commands.insert_resource(Field { earth, pieces, material: paint.leaves.clone() });
}

/// The stones around a rider who comes over a gate stay: the same ones lie on both maps.
fn keep(over: Res<Over>, squares: Res<Squares>) {
    squares.0.values().for_each(|&it| over.keep(it));
}

/// The part of the country that a square covers.
fn area_of((column, row): Square) -> Area {
    let half = SQUARE / 2.0;
    Area::around((column as f32 * SQUARE, row as f32 * SQUARE), (half, half))
}

/// The squares that are near enough to `(x, z)` to show.
fn squares_around(x: f32, z: f32) -> impl Iterator<Item = Square> {
    let around = (REACH / SQUARE).ceil() as i32 + 1;
    let (column, row) = ((x / SQUARE).round() as i32, (z / SQUARE).round() as i32);
    (-around..=around)
        .flat_map(move |dx| (-around..=around).map(move |dz| (column + dx, row + dz)))
        .filter(move |&square| area_of(square).distance(x, z) < REACH)
}

/// The stones of a square come little by little, before anybody could see one of them appear.
fn fades() -> VisibilityRange {
    let gone = REACH + SQUARE / 2.0;
    VisibilityRange {
        start_margin: 0.0..0.0,
        end_margin: gone - 0.7 * SQUARE..gone,
        use_aabb: true,
    }
}

/// The stones of a square.
fn heap_of(relief: &Relief, pieces: &[Piece], earth: &Earth, (net, square): (Net, Square)) -> Heap {
    let area = net.part(&area_of(square));
    let seen = SeenGround::within(relief, pieces, &area);
    let mut heap = Heap::default();
    heap.lay(relief, &seen, earth, (net, square));
    heap
}

/// Starts the squares that the camera comes close to, and removes the ones that it leaves.
fn lay_and_lift(
    mut commands: Commands,
    (field, shape, town): (Res<Field>, Res<Shape>, Res<Town>),
    choice: Option<Res<QualityChoice>>,
    camera: Single<&Transform, Eye>,
    mut squares: ResMut<Squares>,
) {
    let has_stones = choice.is_some_and(|choice| choice.level() == Level::Full);
    let net = Net::over(town.0.region);
    let (x, z) = net.out(camera.translation.xz()).into();
    squares.0.retain(|&square, &mut entity| {
        let stays = has_stones && area_of(square).distance(x, z) < REACH + LINGERS;
        if !stays {
            commands.entity(entity).despawn();
        }
        stays
    });
    if !has_stones {
        return;
    }
    for square in squares_around(x, z) {
        let is_known = squares.0.contains_key(&square);
        let middle = Vec2::from(area_of(square).middle());
        let area = net.part(&area_of(square));
        if is_known || !town.0.shown().ground.iter().any(|ground| ground.overlaps(&area)) {
            continue;
        }
        let near = field.pieces.iter().filter(|piece| piece.area().overlaps(&area));
        let pieces: Vec<Piece> = near.copied().collect();
        // A piece of the main street reaches far out of the square.
        let relief = shape.0.within(&area.grown(2.0 * STRIP));
        let earth = field.earth.within(&area);
        let work = Work::start(move || {
            heap_of(&relief, &pieces, &earth, (net, square)).mesh().map(measured)
        });
        let entity = commands
            .spawn((
                Name::new("Stones"),
                Laying(Some(work)),
                net.place(middle),
                Visibility::default(),
            ))
            .id();
        squares.0.insert(square, entity);
    }
}

/// Shows the squares whose mesh is ready, a few in each frame.
fn show(
    mut commands: Commands,
    field: Res<Field>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut squares: Query<(Entity, &mut Laying)>,
) {
    const IN_A_FRAME: usize = 2;
    let is_ready = |laying: &Laying| laying.0.as_ref().is_some_and(Work::is_ready);
    let ready = squares.iter_mut().filter(|(_, laying)| is_ready(laying));
    for (entity, mut laying) in ready.take(IN_A_FRAME) {
        let Some(work) = laying.0.take() else { continue };
        let mut square = commands.entity(entity);
        square.remove::<Laying>();
        if let Some(mesh) = work.finish() {
            let look = (Mesh3d(meshes.add(mesh)), MeshMaterial3d(field.material.clone()));
            square.insert((look, fades(), NotShadowCaster, not_mirrored()));
        }
    }
}

#[cfg(test)]
mod tests;
