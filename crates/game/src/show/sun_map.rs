//! The shade of the sun on the street, for every level.
//!
//! The engine draws the street a second time for its shadows, which a phone cannot pay for. Here,
//! another thread works out how high the shade of the houses and of the trees reaches over each place
//! around the player. The materials read that from one picture: `sun_map.wesl`. The sun moves slowly,
//! so the picture is made again every few seconds only.
//!
//! The picture lies on the metres of the country, and not on those of a map. So it stays right when the
//! next map takes over around the player.

use std::{f32::consts::SQRT_2, sync::Arc};

use benskin_sim::{
    country::Laid, grove, map::Area, map::ObjectKind, quality::Level, relief::Relief,
};
use bevy::{
    asset::RenderAssetUsages,
    ecs::system::SystemParam,
    image::{ImageAddressMode, ImageFilterMode, ImageSampler, ImageSamplerDescriptor},
    prelude::*,
    render::render_resource::{Extent3d, TextureDimension, TextureFormat},
    shader::load_shader_library,
};

use crate::{
    daylight::Daylight,
    finish::{Finished, TownPaint},
    flora::{Leafy, PlantPaint, Portrait},
    ground::{Shape, Town},
    lingers::Lingers,
    mirror::Eye,
    play::groves::Groves,
    quality::{self, QualityChoice},
    sky::Air,
    town_view::FarShapes,
    travel::{MapStage, OnEachMap, SkyTurn, rides_over},
    view::Earth,
    weather::Day,
    wet::Wet,
    work::Work,
};

mod heights;
mod sweep;

use heights::{CELL, Crown, Heights};

/// The picture is made again when the player went this far, in metres.
const AGAIN_AFTER: f32 = 40.0;
/// The same when the sun turned by this much, in radians: about half a degree.
const SUN_TURNED: f32 = 0.009;
/// Nobody sees the shade change by less than this.
const SEEN: f32 = 0.01;

/// Makes the shade of the sun, and gives it to the materials of the street.
pub(crate) struct SunMapPlugin;

impl Plugin for SunMapPlugin {
    fn build(&self, app: &mut App) {
        // A test has nothing to draw with.
        if app.world().contains_resource::<Assets<Shader>>() {
            load_shader_library!(app, "haze.wesl");
            load_shader_library!(app, "sun_map.wesl");
        }
        app.init_resource::<SunMap>()
            .on_each_map(MapStage::After, || {
                (forget.run_if(not(rides_over)), go_on.run_if(rides_over))
            })
            .add_systems(
                Update,
                (cast, darken)
                    .chain()
                    .run_if(resource_exists::<Assets<Image>>.and_then(resource_exists::<Day>))
                    .run_if(resource_exists::<Town>.and_then(resource_exists::<Shape>)),
            );
    }
}

/// What casts a shade on one map.
struct Casters {
    laid: Laid,
    relief: Relief,
    /// The trees that people planted, on the metres of the map. The others grow in the groves.
    planted: Vec<Crown>,
    groves: Arc<grove::Groves>,
}

impl Casters {
    /// The ground and the trees of a square of the country.
    fn without_houses(&self, middle: Vec2, side: usize) -> Heights {
        let laid = self.laid;
        let mut heights = Heights::of_the_ground(middle, side, |x, z| {
            let (x, z) = laid.back((x, z));
            self.relief.ground(x, z)
        });
        let mut grow = |crown: Crown| {
            heights.grow(&Crown { at: laid.out(crown.at.into()).into(), ..crown });
        };
        self.planted.iter().copied().for_each(&mut grow);
        let reach = side as f32 * CELL / 2.0 * SQRT_2;
        let around = Area::around(laid.back(middle.into()), (reach, reach));
        let trees = self.groves.trees(&around).into_iter();
        let crowns = trees.filter_map(|it| crown_of((it.kind, it.at, it.size), &self.relief));
        crowns.for_each(grow);
        heights
    }

    /// Puts these parts of the town, at their places of the map, in the place of those that stand there.
    fn build(&self, heights: &mut Heights, houses: &[(Vec3, Arc<Mesh>)]) {
        heights.clear();
        for (at, mesh) in houses {
            for face in mesh.triangles().into_iter().flatten() {
                heights.cover(face.vertices.map(|corner| {
                    let Vec3 { x, y, z } = corner + *at;
                    let (x, z) = self.laid.out((x, z));
                    Vec3::new(x, y, z)
                }));
            }
        }
    }
}

/// What another thread made: the heights around the player, and the picture for one place of the sun.
struct Cast {
    of: Arc<Casters>,
    heights: Arc<Heights>,
    picture: Vec<u8>,
}

/// The heights that are known, and what they were made of.
struct Known {
    of: Arc<Casters>,
    heights: Arc<Heights>,
    middle: Vec2,
    houses: usize,
}

/// The shade around the player, on the metres of the country.
#[derive(Resource, Default)]
pub(crate) struct SunMap {
    casters: Option<Arc<Casters>>,
    known: Option<Known>,
    /// What is made now, for this middle, with this many parts of the town and this sun. A thread of
    /// its own makes it: a small computer loads the whole town on one shared thread, which would wait.
    casting: Option<(Work<Cast>, Vec2, usize, Vec3)>,
    /// Where the sun stood for the picture that shows.
    sun: Option<Vec3>,
    picture: Option<Handle<Image>>,
    /// The houses of the last map stand in for those that are still on their way.
    waits: bool,
    /// The share of the sunlight that the materials take away in the shade.
    strength: f32,
}

/// Another map has other houses.
fn forget(mut map: ResMut<SunMap>) {
    let (picture, strength) = (map.picture.take(), map.strength);
    *map = SunMap { picture, strength, ..default() };
}

/// The next map took over around the player: only its houses are new, and they look the same. What is
/// made now is still right.
fn go_on(mut map: ResMut<SunMap>) {
    map.casters = None;
    map.waits = true;
}

/// How many cells the picture has along each side on this level.
fn side_on(level: Level) -> usize {
    if level.is_light() { 640 } else { 1024 }
}

fn cast(
    mut map: ResMut<SunMap>,
    (town, shape, groves): (Res<Town>, Res<Shape>, Option<Res<Groves>>),
    (day, sky, choice): (Res<Day>, Option<Res<SkyTurn>>, Option<Res<QualityChoice>>),
    (houses, last): (FarShapes, Query<(), With<Lingers>>),
    mut images: ResMut<Assets<Image>>,
    camera: Query<&GlobalTransform, Eye>,
) {
    let map = &mut *map;
    let side = side_on(quality::now(choice));
    if map.casting.as_ref().is_some_and(|(work, ..)| work.is_ready())
        && let Some((work, middle, houses, sun)) = map.casting.take()
    {
        let Cast { of, heights, picture } = work.finish();
        let image = drawn(heights.side, picture);
        if let Some(mut old) = map.picture.as_ref().and_then(|it| images.get_mut(it)) {
            *old = image;
        } else {
            map.picture = Some(images.add(image));
        }
        map.known = Some(Known { of, heights, middle, houses });
        map.sun = Some(sun);
    }
    map.waits &= !last.is_empty();
    let Some(eye) = camera.iter().next().map(|eye| eye.translation().xz()) else { return };
    let light = Daylight::at(day.hour());
    if map.casting.is_some() || map.waits || light.sun_is_up <= 0.0 {
        return;
    }
    let laid = town.0.region.laid();
    let Some(casters) = map.casters.clone().or_else(|| {
        let groves = groves.as_deref()?.ready()?.clone();
        let trees = town.0.shown().objects().into_iter().map(|it| (it.kind, it.at, 1.0));
        let planted = trees.filter_map(|tree| crown_of(tree, &shape.0)).collect();
        Some(Arc::new(Casters { laid, relief: shape.0.clone(), planted, groves }))
    }) else {
        return;
    };
    map.casters = Some(casters.clone());
    // The square of the country has corners farther away than that of the map.
    let reach = side as f32 * CELL / 2.0 * SQRT_2;
    let near = |middle: Vec2| houses.near(laid.back(middle.into()).into(), reach);
    // The trees of another map are not known, also where it has as many houses.
    let same = map.known.as_ref().filter(|it| {
        it.heights.side == side
            && Arc::ptr_eq(&it.of, &casters)
            && it.middle.distance(laid.out(eye.into()).into()) < AGAIN_AFTER
    });
    // Houses farther away also come one after the other, but their shade does not reach here.
    let known = same.filter(|it| it.houses == near(it.middle).count());
    let sun = sky.map_or(Quat::IDENTITY, |sky| sky.turn()) * light.to_the_sun;
    let (x, z) = laid.turned((sun.x, sun.z));
    let sun = Vec3::new(x, sun.y, z);
    if known.is_some() && map.sun.is_some_and(|it| it.angle_between(sun) < SUN_TURNED) {
        return;
    }
    let work = if let Some(known) = known {
        let (of, heights, middle) = (known.of.clone(), known.heights.clone(), known.middle);
        (Work::aside(move || cast_by(of, heights, sun)), middle, known.houses, sun)
    } else {
        // While the houses come one after the other, the trees stay, and they take the most time.
        let middle = same.map_or_else(|| laid.out(eye.into()).into(), |it| it.middle);
        let town: Vec<_> = near(middle).map(|(at, mesh)| (at, Arc::clone(mesh))).collect();
        let there = town.len();
        let trees = same.map(|it| it.heights.clone());
        let make = move || {
            let mut heights =
                trees.map_or_else(|| casters.without_houses(middle, side), Arc::unwrap_or_clone);
            casters.build(&mut heights, &town);
            cast_by(casters, Arc::new(heights), sun)
        };
        (Work::aside(make), middle, there, sun)
    };
    map.casting = Some(work);
}

fn cast_by(of: Arc<Casters>, heights: Arc<Heights>, to_sun: Vec3) -> Cast {
    let shade = sweep::shade(&heights, to_sun);
    let picture =
        shade.into_iter().flatten().flat_map(|height| sweep::half(height).to_le_bytes()).collect();
    Cast { of, heights, picture }
}

fn drawn(side: usize, picture: Vec<u8>) -> Image {
    let size = Extent3d { width: side as u32, height: side as u32, depth_or_array_layers: 1 };
    let mut image = Image::new(
        size,
        TextureDimension::D2,
        picture,
        TextureFormat::Rgba16Float,
        RenderAssetUsages::RENDER_WORLD,
    );
    image.sampler = ImageSampler::Descriptor(ImageSamplerDescriptor {
        address_mode_u: ImageAddressMode::Repeat,
        address_mode_v: ImageAddressMode::Repeat,
        mag_filter: ImageFilterMode::Linear,
        min_filter: ImageFilterMode::Linear,
        ..default()
    });
    image
}

/// The reach, the lowest and the highest leaves of a tree of its usual size, in metres.
fn crown(kind: ObjectKind) -> Option<[f32; 3]> {
    match kind {
        ObjectKind::LargeTree => Some([3.4, 2.6, 7.6]),
        ObjectKind::SmallTree => Some([1.8, 1.6, 4.4]),
        ObjectKind::Palm => Some([2.6, 4.6, 7.4]),
        ObjectKind::BananaPlant => Some([1.7, 1.0, 3.8]),
        _ => None,
    }
}

/// The crown of a tree: its kind, its foot, and its size as a share of the usual one.
fn crown_of((kind, at, size): (ObjectKind, (f32, f32), f32), relief: &Relief) -> Option<Crown> {
    let [reach, low, high] = crown(kind)?.map(|it| it * size);
    let foot = relief.ground(at.0, at.1);
    Some(Crown { at: at.into(), reach, low: foot + low, high: foot + high })
}

/// The materials that lie in the shade. A part of the game that runs alone lacks some of them.
#[derive(SystemParam)]
struct Shaded<'w> {
    earth: Option<Res<'w, Earth>>,
    town: Option<Res<'w, TownPaint>>,
    plants: Option<Res<'w, PlantPaint>>,
    grounds: Option<ResMut<'w, Assets<Wet>>>,
    houses: Option<ResMut<'w, Assets<Finished>>>,
    leaves: Option<ResMut<'w, Assets<Leafy>>>,
    portraits: Option<ResMut<'w, Assets<Portrait>>>,
}

/// Gives the picture and its strength to the materials, when they change.
fn darken(
    mut map: ResMut<SunMap>,
    (day, air): (Res<Day>, Option<Res<Air>>),
    mut shaded: Shaded,
    mut given: Local<Option<AssetId<Image>>>,
) {
    let Some(picture) = map.picture.clone() else { return };
    let light = Daylight::at(day.hour());
    let strength = match (&map.sun, air) {
        (Some(_), Some(air)) => air.shade(&light),
        _ => 0.0,
    };
    let is_new = *given != Some(picture.id());
    let changes =
        (strength - map.strength).abs() > SEEN || (strength == 0.0) != (map.strength == 0.0);
    if !is_new && !changes {
        return;
    }
    *given = Some(picture.id());
    map.strength = strength;
    if let (Some(one), Some(all)) = (&shaded.earth, &mut shaded.grounds)
        && let Some(mut paint) = all.get_mut(&one.0)
    {
        paint.base.emissive_texture = Some(picture.clone());
        paint.extension.sheet.shade = strength;
    }
    if let (Some(one), Some(all)) = (&shaded.town, &mut shaded.houses)
        && let Some(mut paint) = all.get_mut(&one.0)
    {
        paint.base.emissive_texture = Some(picture.clone());
        paint.extension.show.shade.x = strength;
    }
    if let (Some(one), Some(all)) = (&shaded.plants, &mut shaded.leaves)
        && let Some(mut paint) = all.get_mut(&one.leaves)
    {
        paint.base.emissive_texture = Some(picture.clone());
        paint.extension.shade.x = strength;
    }
    if let (Some(one), Some(all)) = (&shaded.plants, &mut shaded.portraits)
        && let Some(mut paint) = all.get_mut(&one.portraits)
    {
        paint.base.emissive_texture = Some(picture);
        paint.extension.shade.x = strength;
    }
}

#[cfg(test)]
mod tests;
