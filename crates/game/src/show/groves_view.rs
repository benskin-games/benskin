//! Draws the groves and the high grass around the camera. Each draw costs a phone much more than the
//! triangles in it, so all trees around are a few large meshes, and each tree in them has the detail
//! that its distance needs. Another thread makes the next ones while the camera moves. On the best
//! levels they are rings around the camera: what is far away changes slowly, so it comes again less
//! often than what is near.

use std::sync::Arc;

use benskin_sim::{quality::Level, relief::Relief};
use bevy::{camera::visibility::VisibilityRange, light::NotShadowCaster, prelude::*};

use crate::{
    flora::{Crowded, FloraPlugin, Net, Nursery, PlantPaint},
    ground::{self, Piece, Shape, Town},
    mirror::{Eye, not_mirrored},
    play::groves::Groves,
    quality::{self, QualityChoice},
    travel::{
        Journey, MakesAhead, MapStage, OfAMap, OnEachMap, Over, RidesOver, ThisMap, rides_over,
    },
    work::{self, Work},
};

mod cut;
mod grown;
mod middle;
mod reach;

use grown::{Grown, Kind, Part, Soil};
use reach::{Reach, reach};

/// Draws the groves.
pub struct GrovesViewPlugin;

impl Plugin for GrovesViewPlugin {
    fn build(&self, app: &mut App) {
        if !app.is_plugin_added::<FloraPlugin>() {
            app.add_plugins(FloraPlugin);
        }
        app.init_resource::<Around>()
            .makes_ahead::<Field>()
            .on_each_map(MapStage::After, || prepare)
            .add_systems(RidesOver, keep)
            .add_systems(Update, (grow, show).chain().run_if(resource_exists::<Field>));
    }
}

/// The pieces of ground that are not level, and the shape of all ground.
#[derive(Resource)]
struct Field(Arc<Vec<Piece>>, Arc<Relief>);

/// The plants around the camera. All places in it are places of the country.
#[derive(Resource, Default)]
pub struct Around {
    /// The level they grew for.
    level: Option<Level>,
    nursery: Option<Arc<Nursery>>,
    /// The share of its distances that the last ring reaches, and the one for the next plants of it.
    share: Option<f32>,
    next: Option<f32>,
    /// Where the camera was in the last frame.
    camera: Vec2,
    /// From the nearest to the furthest.
    rings: Vec<Shown>,
    /// The plants of another level, until all rings of this one show.
    old: Vec<Entity>,
}

/// The plants of one ring.
#[derive(Default)]
struct Shown {
    /// The middle of the last ones that began to grow, and the share of their distances.
    middle: Option<Vec2>,
    share: Option<f32>,
    /// The middle of the ones that show.
    shown: Option<Vec2>,
    growing: Option<Work<Grown>>,
    /// Parts that still have to go to the graphics chip, and those that wait for them there.
    ready: Vec<Part>,
    waiting: Vec<Entity>,
    here: Vec<Entity>,
}

impl Shown {
    fn is_busy(&self) -> bool {
        self.growing.is_some() || !self.ready.is_empty() || !self.waiting.is_empty()
    }
}

impl Around {
    /// Whether the first plants of this map show.
    #[must_use]
    pub fn is_there(&self) -> bool {
        !self.rings.is_empty() && self.rings.iter().all(|it| it.shown.is_some())
    }

    /// Begins with nothing but the plants of another level, which stay until the new ones are there.
    fn start_again(&mut self, level: Level) {
        let before = std::mem::take(&mut self.rings);
        self.old.extend(before.into_iter().flat_map(|it| it.here.into_iter().chain(it.waiting)));
        (self.nursery, self.share, self.next, self.level) = (None, None, None, Some(level));
        self.rings.resize_with(reach(level).rings.len(), Shown::default);
    }
}

/// A part of the groves.
#[derive(Component)]
pub(crate) struct Trees;

impl OfAMap for Field {
    fn of(town: &Town, shape: &Shape) -> Self {
        let pieces =
            ground::stretches(town.0.shown()).into_iter().flat_map(|it| it.pieces).collect();
        Self(Arc::new(pieces), Arc::new(shape.0.clone()))
    }
}

fn prepare(
    mut commands: Commands,
    map: ThisMap,
    mut around: ResMut<Around>,
    journey: Option<Res<Journey>>,
) {
    commands.insert_resource(map.part::<Field>());
    if rides_over(journey) {
        return;
    }
    // The plants of the last map left with it. The shapes that they grew from stay.
    let (level, nursery) = (around.level, around.nursery.take());
    let mut rings = Vec::new();
    rings.resize_with(around.rings.len(), Shown::default);
    *around = Around { level, nursery, rings, ..default() };
}

/// The plants around a rider who comes over a gate stay: the same ones grow on both maps.
fn keep(over: Res<Over>, around: Res<Around>) {
    let rings = around.rings.iter().flat_map(|it| it.waiting.iter().chain(&it.here));
    rings.chain(&around.old).for_each(|&it| over.keep(it));
}

/// Starts the next plants of each ring when the camera has moved.
fn grow(
    (field, town, mut groves): (Res<Field>, Res<Town>, ResMut<Groves>),
    choice: Option<Res<QualityChoice>>,
    (time, camera): (Res<Time>, Single<&Transform, Eye>),
    mut around: ResMut<Around>,
) {
    let around = &mut *around;
    let net = Net::over(town.0.region);
    let at = net.out(camera.translation.xz());
    let before = std::mem::replace(&mut around.camera, at);
    let velocity = (at - before) / time.delta_secs().max(1e-3);
    let level = quality::now(choice);
    if around.level != Some(level) {
        around.start_again(level);
    }
    let Reach { rings, trees, casts, bushes, .. } = reach(level);
    let mut growing = around.rings.iter().filter(|it| it.growing.is_some()).count();
    // The last ring finds the share for all of them.
    for (number, ring) in rings.iter().enumerate().rev() {
        let (share, shown) = (around.share, &mut around.rings[number]);
        let is_last = number + 1 == rings.len();
        if shown.is_busy() || (share.is_none() && !is_last) || (growing >= work::spare_threads() && std::env::var("BENSKIN_OLD_GROVES").is_err()) {
            continue;
        }
        // Two rings meet only where both have the same share.
        let is_wrong = !is_last && shown.share != share;
        let Some(middle) = middle::next(ring.lead, at, velocity, (shown.middle, is_wrong)) else {
            continue;
        };
        let share = if is_last { around.next } else { share };
        (shown.middle, shown.share) = (Some(middle), share);
        let nursery = around.nursery.get_or_insert_with(|| {
            Arc::new(Nursery::of(level, trees.iter().chain(casts).chain(bushes).map(|it| it.1)))
        });
        let soil = Soil {
            groves: groves.get().clone(),
            relief: field.1.clone(),
            pieces: field.0.clone(),
            level,
            nursery: nursery.clone(),
            net,
        };
        // It takes up to half a second. On the few shared threads, the town would wait behind it.
        let old = std::env::var("BENSKIN_OLD_GROVES").is_ok();
        let make = move || soil.grow(middle, number, share);
        shown.growing = Some(if old { Work::start(make) } else { Work::aside(make) });
        growing += 1;
    }
}

/// The renderer leaves out pixels only of a thing that comes and goes. This one never goes: the shader
/// decides it for each plant.
fn dithered() -> VisibilityRange {
    VisibilityRange { start_margin: 0.0..0.0, end_margin: 1e6..2e6, use_aabb: false }
}

/// Hands one mesh in each frame to the graphics chip, those of the nearest ring first. Once all of a
/// ring are there, they take the place of the ones before.
fn show(
    mut commands: Commands,
    (paint, time, town): (Res<PlantPaint>, Res<Time>, Res<Town>),
    mut meshes: ResMut<Assets<Mesh>>,
    mut around: ResMut<Around>,
) {
    let around = &mut *around;
    let Some(level) = around.level else { return };
    let (last, mut has_time) = (around.rings.len() - 1, true);
    for (number, (shown, ring)) in around.rings.iter_mut().zip(reach(level).rings).enumerate() {
        if let Some(work) = shown.growing.take() {
            if !work.is_ready() {
                shown.growing = Some(work);
                continue;
            }
            let Grown { parts, share, next } = work.finish();
            shown.ready = parts;
            if number == last {
                (around.share, around.next) = (Some(share), Some(next));
            }
            if shown.ready.is_empty() {
                shown.shown = shown.middle;
                shown.here.drain(..).for_each(|it| commands.entity(it).despawn());
            }
        } else if let Some(middle) = shown.middle.filter(|_| !shown.ready.is_empty()) {
            if !has_time {
                continue;
            }
            has_time = false;
            let left = {
                let sizes = shown.ready.iter().rev().map(|it| it.bytes);
                shown.ready.len().saturating_sub(ring.cut.at_once(sizes, time.delta_secs()))
            };
            for part in shown.ready.drain(left..) {
                let mut trees = commands.spawn((
                    Name::new("Groves"),
                    Trees,
                    Mesh3d(meshes.add(part.mesh)),
                    Net::over(town.0.region).place(middle),
                    Visibility::Hidden,
                    not_mirrored(),
                    dithered(),
                ));
                match part.kind {
                    Kind::Portraits => trees.insert(MeshMaterial3d(paint.portraits.clone())),
                    _ => trees.insert((MeshMaterial3d(paint.leaves.clone()), Crowded::default())),
                };
                if part.kind != Kind::Casters {
                    trees.insert(NotShadowCaster);
                }
                shown.waiting.push(trees.id());
            }
        } else if !shown.waiting.is_empty() {
            // They may be made for a place that the camera has not reached yet.
            let away = |it: Option<Vec2>| it.map_or(f32::MAX, |it| it.distance(around.camera));
            if away(shown.middle) > away(shown.shown) {
                // The camera went another way: these are for nobody.
                if away(shown.shown) > ring.lead.starts() {
                    shown.waiting.drain(..).for_each(|it| commands.entity(it).despawn());
                    shown.middle = shown.shown;
                }
                continue;
            }
            shown.shown = shown.middle;
            for entity in &shown.waiting {
                commands.entity(*entity).insert(Visibility::Inherited);
            }
            let before = std::mem::replace(&mut shown.here, std::mem::take(&mut shown.waiting));
            before.into_iter().for_each(|it| commands.entity(it).despawn());
        }
    }
    if !around.old.is_empty() && around.is_there() {
        around.old.drain(..).for_each(|it| commands.entity(it).despawn());
    }
}

#[cfg(test)]
mod tests;
