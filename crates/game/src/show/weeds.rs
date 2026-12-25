//! Tufts of grass, weeds and small stones beside the roads. They grow where the ground shows grass,
//! and only around the camera. A better quality grows more of them, and further away.

use std::{collections::BTreeMap, f32::consts::PI};

use benskin_sim::{map::Area, quality::Level, relief::Relief, verge::Verge};
use bevy::{
    asset::RenderAssetUsages,
    light::NotShadowCaster,
    mesh::{Indices, PrimitiveTopology},
    prelude::*,
};

use crate::{
    flora::{Cell, FloraPlugin, Leafy, PlantPaint},
    ground::{Shape, Town},
    ground_look::{GRASS, surface_color},
    mirror::{Eye, not_mirrored},
    quality::QualityChoice,
    work::Work,
};
use benskin_sim::relief::Surface;

/// Side of a square of plants that is one mesh, in metres.
const SQUARE: f32 = 40.0;
/// A square goes away this much further than where it appears, in metres.
const LINGERS: f32 = 12.0;
/// Below this thickness of the grass, nothing stands on it.
const GROWS_FROM: f32 = 0.25;
/// How many of the places without grass have a stone: one in this many.
const STONES: f32 = 14.0;
/// Where the leaves are dry, their colour goes this much towards that of straw.
const DRIEST: f32 = 0.75;
const STRAW: Color = Color::srgb_u8(0x9c, 0x98, 0x4e);

/// How many plants a level can pay for.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Growth {
    /// How far from the camera they stand, in metres.
    reach: f32,
    /// From one place for a plant to the next, in metres.
    apart: f32,
    /// Flat pictures of a tuft, which cross each other. Each has two triangles.
    pictures: u8,
    /// Also stones, broad weeds and flowers.
    is_rich: bool,
}

fn growth(level: Level) -> Growth {
    let (reach, apart, pictures, is_rich) = match level {
        Level::Least => (18.0, 2.3, 1, false),
        Level::Light => (22.0, 2.1, 1, false),
        Level::Medium => (50.0, 0.9, 2, true),
        Level::Strong => (70.0, 0.8, 2, true),
        Level::Full => (90.0, 0.7, 2, true),
    };
    Growth { reach, apart, pictures, is_rich }
}

/// Shows the plants beside the roads.
pub struct WeedsPlugin;

impl Plugin for WeedsPlugin {
    fn build(&self, app: &mut App) {
        if !app.is_plugin_added::<FloraPlugin>() {
            app.add_plugins(FloraPlugin);
        }
        app.init_resource::<Squares>()
            .add_systems(PostStartup, prepare)
            .add_systems(Update, (grow_and_go, show).chain().run_if(resource_exists::<Field>));
    }
}

/// What the plants need to know, and their material.
#[derive(Resource)]
struct Field {
    verge: Verge,
    material: Handle<Leafy>,
}

/// The squares around the camera, by their place on the map.
#[derive(Resource, Default)]
struct Squares {
    level: Option<Level>,
    here: BTreeMap<(i32, i32), Entity>,
}

/// One square of plants.
#[derive(Component)]
pub struct Weeds;

/// The mesh of a square, while another thread makes it.
#[derive(Component)]
struct Growing(Option<Work<Option<Mesh>>>);

fn prepare(mut commands: Commands, town: Res<Town>, paint: Res<PlantPaint>) {
    commands.insert_resource(Field { verge: Verge::of(&town.0), material: paint.0.clone() });
}

fn area_of((column, row): (i32, i32)) -> Area {
    let half = SQUARE / 2.0;
    Area::around((column as f32 * SQUARE, row as f32 * SQUARE), (half, half))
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
    let growth = growth(level);
    let Vec3 { x, z, .. } = camera.translation;
    let is_new_level = squares.level.replace(level) != Some(level);
    squares.here.retain(|&square, &mut entity| {
        let stays = !is_new_level && area_of(square).distance(x, z) < growth.reach + LINGERS;
        if !stays {
            commands.entity(entity).despawn();
        }
        stays
    });
    let around = (growth.reach / SQUARE).ceil() as i32;
    let (column, row) = ((x / SQUARE).round() as i32, (z / SQUARE).round() as i32);
    for square in
        (-around..=around).flat_map(|dx| (-around..=around).map(move |dz| (column + dx, row + dz)))
    {
        let area = area_of(square);
        let is_on_the_map = town.0.ground.iter().any(|ground| ground.overlaps(&area));
        let is_near = area.distance(x, z) < growth.reach;
        if !is_near || !is_on_the_map || squares.here.contains_key(&square) {
            continue;
        }
        let (relief, verge) = (shape.0.within(&area), field.verge.within(&area));
        let ground = town.0.ground.clone();
        let work = Work::start(move || {
            let mut plants = Plants::default();
            plants.grow(&relief, &verge, &ground, square, growth);
            plants.mesh()
        });
        let (x, z) = area.middle();
        let entity = commands
            .spawn((
                Name::new("Weeds"),
                Weeds,
                Growing(Some(work)),
                Transform::from_xyz(x, 0.0, z),
                Visibility::default(),
            ))
            .id();
        squares.here.insert(square, entity);
    }
}

/// Shows the squares whose mesh is ready, one in each frame.
fn show(
    mut commands: Commands,
    field: Res<Field>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut squares: Query<(Entity, &mut Growing)>,
) {
    let is_ready = |growing: &Growing| growing.0.as_ref().is_some_and(Work::is_ready);
    let ready = squares.iter_mut().find(|(_, growing)| is_ready(growing));
    let Some((entity, mut growing)) = ready else { return };
    let Some(work) = growing.0.take() else { return };
    let mut square = commands.entity(entity);
    square.remove::<Growing>();
    if let Some(mesh) = work.finish() {
        let material = MeshMaterial3d(field.material.clone());
        square.insert((Mesh3d(meshes.add(mesh)), material, NotShadowCaster, not_mirrored()));
    }
}

/// The triangles of a square of plants.
#[derive(Default)]
struct Plants {
    corners: Vec<Vec3>,
    colors: Vec<[f32; 4]>,
    places: Vec<[f32; 2]>,
    /// How far the wind moves each corner, in metres, and when.
    sway: Vec<[f32; 2]>,
    triangles: Vec<[u32; 3]>,
}

impl Plants {
    fn grow(
        &mut self,
        relief: &Relief,
        verge: &Verge,
        ground: &[Area],
        square: (i32, i32),
        growth: Growth,
    ) {
        let area = area_of(square);
        let seed = u64::from(square.0.cast_unsigned()) << 32 | u64::from(square.1.cast_unsigned());
        let mut rng = fastrand::Rng::with_seed(seed);
        let (middle_x, middle_z) = area.middle();
        let count = (SQUARE / growth.apart) as u16;
        for place in 0..count * count {
            let mut along =
                |step: u16, from: f32| from + (f32::from(step) + rng.f32()) * growth.apart;
            let (x, z) = (along(place % count, area.low.0), along(place / count, area.low.1));
            if !ground.iter().any(|it| it.contains(x, z)) {
                continue;
            }
            let thick = verge.grass(x, z);
            let foot = || Vec3::new(x - middle_x, relief.height(x, z), z - middle_z);
            if thick < GROWS_FROM {
                if growth.is_rich && rng.f32() * STONES < 1.0 && is_beside_a_road(relief, x, z) {
                    self.stone(foot(), &mut rng);
                }
            } else if rng.f32() < 0.35 + 0.65 * thick {
                self.tuft(foot(), thick, growth, &mut rng);
            }
        }
    }

    fn corner(&mut self, at: Vec3, color: LinearRgba, place: [f32; 2], sway: [f32; 2]) -> u32 {
        self.corners.push(at);
        self.colors.push(color.with_alpha(1.0).to_f32_array());
        self.places.push(place);
        self.sway.push(sway);
        self.corners.len() as u32 - 1
    }

    /// Pictures of grass that cross each other. The thicker the grass around it, the higher.
    fn tuft(&mut self, foot: Vec3, thick: f32, growth: Growth, rng: &mut fastrand::Rng) {
        let kind = rng.f32();
        // Its height and its width, in metres.
        let (cell, high, wide) = if kind < 0.07 * thick {
            (Cell::Ears, 0.95, 0.85)
        } else if growth.is_rich && kind > 0.94 {
            (Cell::Flowers, 0.38, 0.5)
        } else if growth.is_rich && kind > 0.86 {
            (Cell::Weed, 0.3, 0.55)
        } else {
            (Cell::Grass, 0.2 + 0.24 * thick, 0.6 + 0.25 * thick)
        };
        let size = 0.75 + 0.5 * rng.f32();
        // A light level has few tufts, so each one hides more ground.
        let size = Vec2::new(if growth.is_rich { wide } else { wide * 1.35 }, high) * size;
        // The picture of ears and that of flowers have colours of their own.
        let dries = if matches!(cell, Cell::Grass) { DRIEST } else { 0.0 };
        let dry = dries * rng.f32() * rng.f32();
        let color = LinearRgba::WHITE.mix(&dried(), dry) * (0.85 + 0.35 * rng.f32());
        let (first, when) = (rng.f32() * PI, rng.f32());
        for picture in 0..growth.pictures {
            let turn = first + PI * f32::from(picture) / f32::from(growth.pictures);
            let aside = Vec3::new(turn.cos(), 0.0, turn.sin()) * size.x / 2.0;
            let over = Vec3::new(-aside.z, 0.0, aside.x) * 0.3 * (rng.f32() - 0.5);
            let (low, top) = (foot - Vec3::Y * 0.03, foot + Vec3::Y * size.y + over);
            let mut corner = |at: Vec3, across: f32, up: f32| {
                let sway = [0.16 * size.y * up, when];
                self.corner(at, color * (0.68 + 0.42 * up), cell.place(across, up), sway)
            };
            let [a, b] = [corner(low - aside, 0.0, 0.0), corner(low + aside, 1.0, 0.0)];
            let [c, d] = [corner(top + aside, 1.0, 1.0), corner(top - aside, 0.0, 1.0)];
            self.triangles.extend([[a, b, c], [a, c, d]]);
        }
    }

    /// A small pyramid, half in the ground.
    fn stone(&mut self, foot: Vec3, rng: &mut fastrand::Rng) {
        let size = 0.05 + 0.11 * rng.f32() * rng.f32();
        let color = surface_color(Surface::RedEarth)
            .to_linear()
            .mix(&LinearRgba::rgb(0.38, 0.33, 0.28), 0.4 + 0.6 * rng.f32());
        let turn = Quat::from_rotation_y(rng.f32() * std::f32::consts::TAU);
        let top = foot + turn * Vec3::new(0.2, 0.75, 0.1) * size;
        let base = [(1.0, 0.0), (0.0, 0.8), (-1.1, 0.0), (0.0, -0.9)]
            .map(|(x, z)| foot + turn * Vec3::new(x, -0.1, z) * size);
        for (side, shade) in [(0, 1.05), (1, 0.8), (2, 0.6), (3, 0.9)] {
            // The picture of pale bark is not white.
            let color = color * shade * 1.7;
            let corners =
                [(base[side], 0.0, 0.0), (base[(side + 1) % 4], 1.0, 0.0), (top, 0.5, 1.0)];
            let corners = corners.map(|(at, across, up)| {
                self.corner(at, color, Cell::PaleBark.place(across, up), [0.0; 2])
            });
            self.triangles.push(corners);
        }
    }

    fn mesh(self) -> Option<Mesh> {
        if self.triangles.is_empty() {
            return None;
        }
        let mesh = Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::RENDER_WORLD)
            .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, vec![Vec3::Y; self.corners.len()])
            .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, self.corners)
            .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, self.colors)
            .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, self.places)
            .with_inserted_attribute(Mesh::ATTRIBUTE_UV_1, self.sway)
            .with_inserted_indices(Indices::U32(self.triangles.into_flattened()));
        Some(mesh)
    }
}

/// What turns the picture of green grass into dry grass, when it is multiplied with it.
fn dried() -> LinearRgba {
    let (straw, green) = (STRAW.to_linear(), GRASS.to_linear());
    LinearRgba::rgb(straw.red / green.red, straw.green / green.green, straw.blue / green.blue)
}

/// Whether stones that wheels threw aside lie here.
fn is_beside_a_road(relief: &Relief, x: f32, z: f32) -> bool {
    let cover = relief.cover(x, z);
    cover.asphalt < 0.0 && (4.6..7.0).contains(&cover.across)
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use super::*;
    use crate::{street, work};

    /// The most triangles of plants that a camera has around it.
    fn most(level: Level) -> usize {
        let growth = growth(level);
        let around = (growth.reach / SQUARE).ceil() as i32 + 1;
        // The greenest places: the road out, the quiet street and the yards.
        let cameras = [(3.0, -400.0), (0.0, -700.0), (-120.0, 0.0), (-119.0, 60.0), (60.0, 10.0)];
        let near = cameras.map(|(x, z): (f32, f32)| {
            let (column, row) = ((x / SQUARE).round() as i32, (z / SQUARE).round() as i32);
            let all = (-around..=around)
                .flat_map(|dx| (-around..=around).map(move |dz| (column + dx, row + dz)));
            all.filter(|&it| area_of(it).distance(x, z) < growth.reach + LINGERS).collect()
        });
        let squares: BTreeSet<(i32, i32)> =
            near.iter().flat_map(|it: &Vec<_>| it).copied().collect();
        let squares: Vec<_> = squares.into_iter().collect();
        let (map, relief) = (street::map(), street::relief());
        let verge = Verge::of(&map);
        let counts = work::on_all_cores(&squares, |&square| {
            let mut plants = Plants::default();
            plants.grow(&relief, &verge, &map.ground, square, growth);
            plants.triangles.len()
        });
        let counts: BTreeMap<_, _> = squares.into_iter().zip(counts).collect();
        near.iter().map(|it| it.iter().map(|square| counts[square]).sum()).max().unwrap()
    }

    #[test]
    fn the_plants_stay_inside_the_budget_of_each_level() {
        for (level, limit) in [
            (Level::Least, 2_000),
            (Level::Light, 2_500),
            (Level::Medium, 35_000),
            (Level::Strong, 80_000),
            (Level::Full, 180_000),
        ] {
            let most = most(level);
            println!("{level:?}: {most} triangles of plants all around");
            assert!((limit / 10..=limit).contains(&most), "{level:?}: {most}");
        }
    }
}
