//! Tufts of grass, weeds and small stones beside the roads. They grow where the ground shows grass,
//! and only around the camera. A better quality grows more of them, and further away. From the medium
//! level up, thick turf stands between them close to the camera.

use std::collections::BTreeMap;

use benskin_sim::{
    grove::Groves,
    map::{Area, Map, STRIP},
    quality::Level,
    verge::Verge,
};
use bevy::{camera::visibility::VisibilityRange, light::NotShadowCaster, prelude::*};

use crate::{
    flora::{FloraPlugin, Leafy, Net, PlantPaint, Solid},
    ground::{self, Piece, Shape, Town},
    measured::measured,
    mirror::{Eye, not_mirrored},
    quality::QualityChoice,
    travel::{
        Journey, MakesAhead, MapStage, OfAMap, OnEachMap, Over, RidesOver, ThisMap, rides_over,
    },
    view::SeenGround,
    work::Work,
};

mod plants;

use plants::Plants;

/// The thickest wild grass, as `ground.wesl` knows it too. What is over it is a lawn.
const WILD: f32 = 0.8;
/// A square goes away this much further than where it appears, as a share of its side.
const LINGERS: f32 = 0.3;
/// It fades over this way of the camera, as a share of its side.
const FADES: f32 = 0.75;

/// The grass of the shader: wild grass in the lower part, and a lawn above it. Short grass covers the
/// ground under the high grass of the groves too, and thins out with it.
pub(crate) fn planted((verge, groves): (&Verge, &Groves), x: f32, z: f32) -> f32 {
    let tended = verge.tended(x, z);
    let wild = verge.grass(x, z);
    // The question about the high grass is slow.
    let wild = if tended < WILD && wild < 1.0 { wild.max(groves.high_grass(x, z)) } else { wild };
    (wild * WILD).max(tended)
}

/// How many plants a level can pay for.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Growth {
    /// Side of a square of plants that is one mesh, in metres.
    square: f32,
    /// How far from the camera they stand, in metres.
    reach: f32,
    /// From one place for a plant to the next, in metres.
    apart: f32,
    /// Pictures of a tuft, which lean out to different sides. Each has two triangles.
    pictures: u8,
    kind: Kind,
}

impl Growth {
    /// The plants of a square come and go little by little: a square that is there at once catches the
    /// eye. The camera sees the first of them when the square is as near as `reach`.
    fn fades(&self) -> VisibilityRange {
        let gone = self.reach + self.square / 2.0;
        VisibilityRange {
            start_margin: 0.0..0.0,
            end_margin: gone - FADES * self.square..gone,
            use_aabb: true,
        }
    }
}

/// What grows in a layer.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Kind {
    /// Only tufts of grass.
    Plain,
    /// Also stones, broad weeds and flowers.
    Rich,
    /// Thick grass close to the camera. It leans to all sides, so that it is as deep from above.
    Turf,
}

/// The layers of plants of a level.
fn layers(level: Level) -> Vec<Growth> {
    let plain =
        |reach, apart| vec![Growth { square: 40.0, reach, apart, pictures: 1, kind: Kind::Plain }];
    let rich = |(reach, apart), (near, dense)| {
        vec![
            Growth { square: 40.0, reach, apart, pictures: 2, kind: Kind::Rich },
            Growth { square: 10.0, reach: near, apart: dense, pictures: 2, kind: Kind::Turf },
        ]
    };
    match level {
        Level::Least => plain(18.0, 2.3),
        Level::Light => plain(22.0, 2.1),
        Level::Medium => rich((22.0, 1.1), (11.0, 0.33)),
        Level::Strong => rich((48.0, 0.95), (25.0, 0.31)),
        Level::Full => rich((65.0, 0.83), (33.0, 0.297)),
    }
}

/// A square of a layer: the number of the layer, its column and its row.
type Square = (usize, i32, i32);

/// Shows the plants beside the roads.
pub struct WeedsPlugin;

impl Plugin for WeedsPlugin {
    fn build(&self, app: &mut App) {
        if !app.is_plugin_added::<FloraPlugin>() {
            app.add_plugins(FloraPlugin);
        }
        app.init_resource::<Squares>()
            .makes_ahead::<Verges>()
            .on_each_map(MapStage::After, || prepare)
            .add_systems(RidesOver, keep)
            .add_systems(Update, (grow_and_go, show).chain().run_if(resource_exists::<Field>));
    }
}

/// What the plants need to know, and their material.
#[derive(Resource)]
struct Field {
    verge: Verge,
    solid: Solid,
    pieces: Vec<Piece>,
    material: Handle<Leafy>,
}

/// The squares around the camera, by their place in the country.
#[derive(Resource, Default)]
struct Squares {
    level: Option<Level>,
    here: BTreeMap<Square, Entity>,
}

/// One square of plants.
#[derive(Component)]
pub struct Weeds;

/// The mesh of a square, while another thread makes it.
#[derive(Component)]
struct Growing {
    mesh: Option<Work<Option<Mesh>>>,
    seen: VisibilityRange,
}

/// Every piece of ground that is not level.
fn pieces(map: &Map) -> Vec<Piece> {
    ground::stretches(map).into_iter().flat_map(|stretch| stretch.pieces).collect()
}

/// The verges of a map, and its pieces.
struct Verges(Verge, Vec<Piece>);

impl OfAMap for Verges {
    fn of(town: &Town, _: &Shape) -> Self {
        Self(Verge::of(town.0.shown()), pieces(town.0.shown()))
    }
}

fn prepare(
    mut commands: Commands,
    map: ThisMap,
    (mut squares, journey): (ResMut<Squares>, Option<Res<Journey>>),
    (solid, paint): (Res<Solid>, Res<PlantPaint>),
) {
    if !rides_over(journey) {
        // Those of the last map left with it.
        squares.here.clear();
    }
    let Verges(verge, pieces) = map.part();
    commands.insert_resource(Field {
        verge,
        solid: solid.clone(),
        pieces,
        material: paint.leaves.clone(),
    });
}

/// The plants around a rider who comes over a gate stay: the same ones grow on both maps.
fn keep(over: Res<Over>, squares: Res<Squares>) {
    squares.here.values().for_each(|&it| over.keep(it));
}

/// The part of the country that a square covers.
fn area_of(growth: Growth, (_, column, row): Square) -> Area {
    let (side, half) = (growth.square, growth.square / 2.0);
    Area::around((column as f32 * side, row as f32 * side), (half, half))
}

/// The squares of a layer that are at most this far from a place, and some around them.
fn squares_around(
    layer: usize,
    growth: Growth,
    (x, z): (f32, f32),
) -> impl Iterator<Item = Square> {
    let around = (growth.reach / growth.square).ceil() as i32 + 1;
    let (column, row) = ((x / growth.square).round() as i32, (z / growth.square).round() as i32);
    (-around..=around)
        .flat_map(move |dx| (-around..=around).map(move |dz| (layer, column + dx, row + dz)))
}

/// Starts the squares that the camera comes close to, and removes the ones that it leaves.
fn grow_and_go(
    mut commands: Commands,
    (field, shape, town): (Res<Field>, Res<Shape>, Res<Town>),
    choice: Option<Res<QualityChoice>>,
    camera: Single<&Transform, Eye>,
    mut squares: ResMut<Squares>,
) {
    let level = choice.map_or(Level::Least, |choice| choice.level());
    let layers = layers(level);
    let net = Net::over(town.0.region);
    let (x, z) = net.out(camera.translation.xz()).into();
    let is_new_level = squares.level.replace(level) != Some(level);
    squares.here.retain(|&square, &mut entity| {
        let stays = !is_new_level && {
            let growth = layers[square.0];
            let until = growth.reach + LINGERS * growth.square;
            area_of(growth, square).distance(x, z) < until
        };
        if !stays {
            commands.entity(entity).despawn();
        }
        stays
    });
    for (layer, &growth) in layers.iter().enumerate() {
        for square in squares_around(layer, growth, (x, z)) {
            let area = area_of(growth, square);
            let is_near = area.distance(x, z) < growth.reach;
            if !is_near || squares.here.contains_key(&square) {
                continue;
            }
            let middle = Vec2::from(area.middle());
            let area = net.part(&area);
            if !town.0.shown().ground.iter().any(|ground| ground.overlaps(&area)) {
                continue;
            }
            let (verge, solid) = (field.verge.within(&area), field.solid.within(&area));
            let near = field.pieces.iter().filter(|piece| piece.area().overlaps(&area));
            let pieces: Vec<Piece> = near.copied().collect();
            // A piece of the main street reaches far out of the square.
            let relief = shape.0.within(&area.grown(2.0 * STRIP));
            let ground = town.0.shown().ground.clone();
            let work = Work::start(move || {
                let seen = SeenGround::within(&relief, &pieces, &area);
                let mut plants = Plants::default();
                plants.grow(&relief, &seen, (&verge, &solid), &ground, (net, square), growth);
                plants.mesh().map(measured)
            });
            let entity = commands
                .spawn((
                    Name::new("Weeds"),
                    Weeds,
                    Growing { mesh: Some(work), seen: growth.fades() },
                    net.place(middle),
                    Visibility::default(),
                ))
                .id();
            squares.here.insert(square, entity);
        }
    }
}

/// Shows the squares whose mesh is ready, a few in each frame.
fn show(
    mut commands: Commands,
    field: Res<Field>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut squares: Query<(Entity, &mut Growing)>,
) {
    const IN_A_FRAME: usize = 3;
    let is_ready = |growing: &Growing| growing.mesh.as_ref().is_some_and(Work::is_ready);
    let ready = squares.iter_mut().filter(|(_, growing)| is_ready(growing));
    for (entity, mut growing) in ready.take(IN_A_FRAME) {
        let Some(work) = growing.mesh.take() else { continue };
        let seen = growing.seen.clone();
        let mut square = commands.entity(entity);
        square.remove::<Growing>();
        if let Some(mesh) = work.finish() {
            let material = MeshMaterial3d(field.material.clone());
            square.insert((
                Mesh3d(meshes.add(mesh)),
                material,
                seen,
                NotShadowCaster,
                not_mirrored(),
            ));
        }
    }
}

#[cfg(test)]
mod tests;
