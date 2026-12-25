//! Draws the groves and the high grass around the camera. Each draw costs a phone much more than the triangles in it, so
//! all trees around are a few large meshes, and each tree in them has the detail that its distance
//! needs. Another thread makes the next ones while the camera moves.

use std::{f32::consts::TAU, sync::Arc};

use benskin_sim::{grove, map::Area, quality::Level, relief::Relief};
use bevy::{light::NotShadowCaster, prelude::*};

use crate::{
    flora::{Copse, Detail, FloraPlugin, Leafy, Nursery, PlantPaint, Seen},
    ground::{self, Piece, Shape, Town},
    mirror::{Eye, not_mirrored},
    play::groves::Groves,
    quality::{self, QualityChoice},
    travel::{MapStage, OnEachMap},
    view::SeenGround,
    work::Work,
};

/// The camera moves this far before the next trees come, in metres.
const STEP: f32 = 14.0;
/// Up to here, a tree stands on the ground as the camera sees it. Further away, nobody sees the
/// difference to its exact shape.
const EXACT_GROUND: f32 = 45.0;
/// Side of a square of ground whose trees are asked for together, in metres.
const SQUARE: f32 = 50.0;

/// What a level can pay for.
#[derive(Debug, Clone)]
struct Reach {
    /// How far from the camera the trees have this much detail, in metres, from near to far.
    trees: &'static [(f32, Seen)],
    /// The same for the bushes below them.
    bushes: &'static [(f32, Seen)],
    /// The same for the high grass between the houses.
    grass: &'static [Blades],
    /// Up to here, the plants throw a shadow.
    shadows: f32,
    /// How many meshes share the plants further away. The ones behind the camera cost nothing.
    parts: u8,
}

/// How far from the camera the high grass is this thick, in metres, how many places of the net lie
/// from one tuft to the next, and how many flat pictures each tuft has.
type Blades = (f32, i32, u8);

/// From one place of the net of high grass to the next, in metres.
const TUFT_EVERY: f32 = 0.7;
/// The highest grass, in metres: a rider sees over it, and a child does not.
const HIGHEST_GRASS: f32 = 1.5;
/// Lower than this share of it, it does not show.
const LOWEST_GRASS: f32 = 0.15;

const BEST: Seen = Some(Detail::Best);
const GOOD: Seen = Some(Detail::Good);
const SOME: Seen = Some(Detail::Some);
const FAR: Seen = Some(Detail::Far);

fn reach(level: Level) -> Reach {
    match level {
        Level::Least => Reach {
            trees: &[(12.0, SOME), (32.0, FAR), (150.0, None)],
            bushes: &[(12.0, FAR), (40.0, None)],
            grass: &[(18.0, 2, 1), (45.0, 4, 1)],
            shadows: 0.0,
            parts: 1,
        },
        Level::Light => Reach {
            trees: &[(13.0, SOME), (35.0, FAR), (175.0, None)],
            bushes: &[(14.0, FAR), (45.0, None)],
            grass: &[(20.0, 2, 1), (55.0, 4, 1)],
            shadows: 0.0,
            parts: 1,
        },
        Level::Medium => Reach {
            trees: &[(11.0, GOOD), (32.0, SOME), (75.0, FAR), (320.0, None)],
            bushes: &[(10.0, GOOD), (24.0, SOME), (45.0, FAR), (90.0, None)],
            grass: &[(22.0, 1, 2), (50.0, 2, 1), (110.0, 4, 1)],
            shadows: 40.0,
            parts: 6,
        },
        Level::Strong => Reach {
            trees: &[(20.0, GOOD), (55.0, SOME), (130.0, FAR), (450.0, None)],
            bushes: &[(18.0, GOOD), (45.0, SOME), (90.0, FAR), (180.0, None)],
            grass: &[(35.0, 1, 2), (80.0, 2, 1), (180.0, 4, 1)],
            shadows: 70.0,
            parts: 6,
        },
        Level::Full => Reach {
            trees: &[(12.0, BEST), (36.0, GOOD), (90.0, SOME), (220.0, FAR), (800.0, None)],
            bushes: &[(10.0, BEST), (28.0, GOOD), (70.0, SOME), (140.0, FAR), (280.0, None)],
            grass: &[(45.0, 1, 2), (100.0, 2, 1), (280.0, 4, 1)],
            shadows: 160.0,
            parts: 8,
        },
    }
}

/// How much of a plant shows at this distance, if anything does.
fn seen_at(steps: &[(f32, Seen)], distance: f32) -> Option<Seen> {
    steps.iter().find(|(until, _)| distance < *until).map(|it| it.1)
}

fn end(steps: &[(f32, Seen)]) -> f32 {
    steps.last().map_or(0.0, |it| it.0)
}

/// Draws the groves.
pub struct GrovesViewPlugin;

impl Plugin for GrovesViewPlugin {
    fn build(&self, app: &mut App) {
        if !app.is_plugin_added::<FloraPlugin>() {
            app.add_plugins(FloraPlugin);
        }
        app.init_resource::<Around>()
            .on_each_map(MapStage::After, || prepare)
            .add_systems(Update, (grow, show).chain().run_if(resource_exists::<Field>));
    }
}

/// The pieces of ground that are not level, and the shape of all ground.
#[derive(Resource)]
struct Field(Arc<Vec<Piece>>, Arc<Relief>);

/// Some of the plants around the camera, as one mesh.
struct Part {
    mesh: Mesh,
    has_shadow: bool,
}

/// The plants around the camera.
#[derive(Resource, Default)]
struct Around {
    /// The level they grew for, and the middle of the ones that show or grow now.
    level: Option<Level>,
    middle: Option<Vec2>,
    nursery: Option<Arc<Nursery>>,
    growing: Option<Work<Vec<Part>>>,
    /// Parts that still have to go to the graphics chip, and those that wait for them there.
    ready: Vec<Part>,
    waiting: Vec<Entity>,
    here: Vec<Entity>,
}

/// A part of the groves.
#[derive(Component)]
pub(crate) struct Trees;

fn prepare(mut commands: Commands, town: Res<Town>, shape: Res<Shape>, mut around: ResMut<Around>) {
    // The plants of the last map left with it. The shapes that they grew from stay.
    let (level, nursery) = (around.level, around.nursery.take());
    *around = Around { level, nursery, ..default() };
    let pieces = ground::stretches(&town.0).into_iter().flat_map(|it| it.pieces).collect();
    commands.insert_resource(Field(Arc::new(pieces), Arc::new(shape.0.clone())));
}

/// Starts the next trees when the camera has moved.
fn grow(
    (field, mut groves): (Res<Field>, ResMut<Groves>),
    choice: Option<Res<QualityChoice>>,
    camera: Single<&Transform, Eye>,
    mut around: ResMut<Around>,
) {
    if around.growing.is_some() || !around.ready.is_empty() || !around.waiting.is_empty() {
        return;
    }
    let level = quality::now(choice);
    let at = camera.translation.xz();
    let is_new_level = around.level != Some(level);
    if !is_new_level && around.middle.is_some_and(|it| it.distance(at) < STEP) {
        return;
    }
    if is_new_level {
        around.nursery = None;
    }
    around.level = Some(level);
    around.middle = Some(at);
    let (groves, pieces, nursery) = (groves.get().clone(), field.0.clone(), around.nursery.clone());
    let relief = field.1.clone();
    let grown_before = nursery.is_some();
    let nursery = nursery.unwrap_or_else(|| {
        let Reach { trees, bushes, .. } = reach(level);
        Arc::new(Nursery::of(level, trees.iter().chain(bushes).map(|it| it.1)))
    });
    if !grown_before {
        around.nursery = Some(nursery.clone());
    }
    around.growing =
        Some(Work::start(move || grown(&groves, &relief, &pieces, at, (level, &nursery))));
}

/// The squares that lie at most this far from a place.
fn squares(at: Vec2, reach: f32) -> impl Iterator<Item = Area> {
    let around = (reach / SQUARE).ceil() as i32 + 1;
    let (column, row) = ((at.x / SQUARE).round() as i32, (at.y / SQUARE).round() as i32);
    (-around..=around)
        .flat_map(move |dx| (-around..=around).map(move |dz| (column + dx, row + dz)))
        .map(|(column, row)| {
            let half = SQUARE / 2.0;
            Area::around((column as f32 * SQUARE, row as f32 * SQUARE), (half, half))
        })
        .filter(move |area| area.distance(at.x, at.y) < reach)
}

/// A place for high grass.
struct Tuft {
    at: Vec2,
    /// How many times as wide as a single tuft it is, to hide the ground up to the next one.
    wide: f32,
    pictures: u8,
    /// Its own number: the tuft looks the same from every distance.
    seed: u64,
}

/// The places for high grass in this part of the map. Further away there are fewer, and each of them
/// is also a place up close.
fn tufts(area: &Area, at: Vec2, steps: &'static [Blades]) -> impl Iterator<Item = Tuft> {
    let places =
        |low: f32, high: f32| (low / TUFT_EVERY).ceil() as i32..(high / TUFT_EVERY).ceil() as i32;
    let (columns, rows) = (places(area.low.0, area.high.0), places(area.low.1, area.high.1));
    rows.flat_map(move |row| columns.clone().map(move |column| (column, row))).filter_map(
        move |(column, row)| {
            let place = Vec2::new(column as f32, row as f32) * TUFT_EVERY;
            let away = place.distance(at);
            let &(_, stride, pictures) = steps.iter().find(|it| away < it.0)?;
            if column % stride != 0 || row % stride != 0 {
                return None;
            }
            let seed = u64::from(column.cast_unsigned()) << 32 | u64::from(row.cast_unsigned());
            let mut rng = fastrand::Rng::with_seed(seed ^ 0x6a55);
            rng.u64(..);
            let aside = Vec2::new(rng.f32() - 0.5, rng.f32() - 0.5) * TUFT_EVERY;
            Some(Tuft {
                at: place + aside,
                wide: (stride as f32).sqrt(),
                pictures,
                seed: rng.u64(..),
            })
        },
    )
}

/// All plants around a place, seen from its middle. The first part holds those with a shadow.
fn grown(
    groves: &grove::Groves,
    relief: &Relief,
    pieces: &[Piece],
    at: Vec2,
    (level, nursery): (Level, &Nursery),
) -> Vec<Part> {
    copses(groves, relief, pieces, at, (level, nursery))
        .into_iter()
        .enumerate()
        .filter_map(|(number, copse)| Some(Part { mesh: copse.mesh()?, has_shadow: number == 0 }))
        .collect()
}

fn copses(
    groves: &grove::Groves,
    relief: &Relief,
    pieces: &[Piece],
    at: Vec2,
    (level, nursery): (Level, &Nursery),
) -> Vec<Copse> {
    let reach = reach(level);
    let mut copses: Vec<Copse> = Vec::new();
    copses.resize_with(1 + usize::from(reach.parts), Copse::default);
    for area in squares(at, end(reach.trees)) {
        let away = area.distance(at.x, at.y);
        let exact = (away < EXACT_GROUND).then(|| {
            let near: Vec<Piece> =
                pieces.iter().filter(|it| it.area().overlaps(&area)).copied().collect();
            SeenGround::within(&relief.within(&area.grown(SQUARE)), &near, &area)
        });
        let ground = relief.within(&area).smooth();
        // Where something stands, seen from the middle.
        let foot = |away: Vec2| {
            let (x, z) = (at + away).into();
            let height = exact.as_ref().map_or_else(|| ground.lifted(x, z), |it| it.height(x, z));
            Vec3::new(away.x, height, away.y)
        };
        let part_of = |away: Vec2| {
            if away.length() < reach.shadows {
                return 0;
            }
            let turn = away.to_angle() / TAU + 0.5;
            1 + (turn * f32::from(reach.parts)) as usize % usize::from(reach.parts)
        };
        if away < reach.grass.last().map_or(0.0, |it| it.0) {
            let part = groves.within(&area);
            for tuft in tufts(&area, at, reach.grass) {
                let share = part.high_grass(tuft.at.x, tuft.at.y);
                if share > LOWEST_GRASS {
                    let away = tuft.at - at;
                    let high = share * HIGHEST_GRASS;
                    copses[part_of(away)].grass(
                        foot(away),
                        high,
                        (tuft.wide, tuft.pictures),
                        tuft.seed,
                    );
                }
            }
        }
        let mut plant = |plants: Vec<grove::Plant>, steps: &[(f32, Seen)]| {
            for plant in plants {
                let away = Vec2::from(plant.at) - at;
                let Some(seen) = seen_at(steps, away.length()) else { continue };
                copses[part_of(away)].add(&plant, foot(away), seen, nursery);
            }
        };
        plant(groves.trees(&area), reach.trees);
        if away < end(reach.bushes) {
            plant(groves.low_plants(&area), reach.bushes);
        }
    }
    copses
}

/// Hands one mesh in each frame to the graphics chip. Once all are there, they take the place of the
/// ones before.
fn show(
    mut commands: Commands,
    paint: Res<PlantPaint>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut around: ResMut<Around>,
) {
    let around = &mut *around;
    if let Some(work) = around.growing.take() {
        if !work.is_ready() {
            around.growing = Some(work);
            return;
        }
        around.ready = work.finish();
        if around.ready.is_empty() {
            around.here.drain(..).for_each(|it| commands.entity(it).despawn());
        }
        return;
    }
    if let (Some(part), Some(middle)) = (around.ready.pop(), around.middle) {
        let material: MeshMaterial3d<Leafy> = MeshMaterial3d(paint.0.clone());
        let mut trees = commands.spawn((
            Name::new("Groves"),
            Trees,
            Mesh3d(meshes.add(part.mesh)),
            material,
            Transform::from_xyz(middle.x, 0.0, middle.y),
            Visibility::Hidden,
            not_mirrored(),
        ));
        if !part.has_shadow {
            trees.insert(NotShadowCaster);
        }
        around.waiting.push(trees.id());
    } else if !around.waiting.is_empty() {
        for entity in &around.waiting {
            commands.entity(*entity).insert(Visibility::Inherited);
        }
        let before = std::mem::replace(&mut around.here, std::mem::take(&mut around.waiting));
        before.into_iter().for_each(|it| commands.entity(it).despawn());
    }
}

#[cfg(test)]
mod tests;
