//! The bases of stones under the buildings on a hill: dark blocks of lava with mortar between them.
//! `standing.rs` says how high each building stands, and the base fills what is open below it.

use std::collections::BTreeMap;

use benskin_sim::map::{Building, Map};
use bevy::{
    asset::RenderAssetUsages,
    camera::visibility::VisibilityRange,
    image::{ImageAddressMode, ImageSampler, ImageSamplerDescriptor},
    light::NotShadowCaster,
    mesh::{Indices, PrimitiveTopology},
    prelude::*,
    render::render_resource::{Extent3d, TextureDimension, TextureFormat},
};

use crate::{
    ground::{Shape, Town},
    mirror::not_mirrored,
    standing,
    town_view::with_smaller_copies,
    travel::{MakesAhead, MapStage, OfAMap, OnEachMap, ThisMap},
    work::now,
};

/// How far a base goes into the ground, in metres: the ground that the player sees is not smooth.
const DEEP: f32 = 0.3;
/// A lower base than this hides in the grass, in metres.
const LOWEST: f32 = 0.05;
/// The bases of a square of the town with this side are one mesh, in metres.
const PART: f32 = 120.0;
/// Nobody sees a base from further than this, in metres.
const OUT_OF_SIGHT: f32 = 190.0;
/// The picture of the stones: how wide it is on a wall, in metres, its texels, and its stones on each
/// side.
const PICTURE: (f32, usize, usize) = (2.4, 256, 7);
/// The colours of the darkest stone, of the palest one, and of the mortar.
const COLORS: [Vec3; 3] =
    [Vec3::new(38.0, 36.0, 35.0), Vec3::new(82.0, 77.0, 72.0), Vec3::new(134.0, 128.0, 118.0)];

/// Shows the bases of the buildings.
pub struct FoundationsPlugin;

impl Plugin for FoundationsPlugin {
    fn build(&self, app: &mut App) {
        app.makes_ahead::<Walls>().on_each_map(MapStage::After, || spawn);
    }
}

/// The base of one building: the corners of its lot, its top, and its foot below each corner.
#[derive(Debug, Clone, Copy)]
struct Base {
    corners: [Vec2; 4],
    top: f32,
    feet: [f32; 4],
}

impl Base {
    /// `None` when the building needs none.
    fn of(building: &Building, shape: &Shape) -> Option<Self> {
        let is_level = !shape.0.is_hilly(&building.area.bounds());
        if is_level || standing::leans(building) || standing::has_its_own_base(building) {
            return None;
        }
        let top = standing::building(building, shape).translation.y;
        let corners = building.area.corners();
        let feet = corners.map(|(x, z)| shape.0.height(x, z));
        let is_open = feet.iter().any(|foot| top - foot > LOWEST);
        is_open.then(|| Self {
            corners: corners.map(Vec2::from),
            top,
            feet: feet.map(|foot| foot.min(top) - DEEP),
        })
    }
}

/// The bases of one part of the town.
#[derive(Default)]
struct Bases {
    corners: Vec<Vec3>,
    normals: Vec<Vec3>,
    places: Vec<Vec2>,
    triangles: Vec<u32>,
}

impl Bases {
    fn add(&mut self, base: &Base, middle: Vec2) {
        let Base { corners, top, feet } = *base;
        let corners = corners.map(|corner| corner - middle);
        for one in 0..4 {
            let next = (one + 1) % 4;
            let (from, to) = (corners[one], corners[next]);
            let along = to - from;
            let mut out = Vec2::new(along.y, -along.x).normalize_or_zero();
            if out.dot(from + to - corners[0] - corners[2]) < 0.0 {
                out = -out;
            }
            // The stones go on around the corner, and lie level.
            let start = one as f32 * 0.37;
            let sides = [
                (from, top, start),
                (from, feet[one], start),
                (to, feet[next], start + along.length() / PICTURE.0),
                (to, top, start + along.length() / PICTURE.0),
            ];
            let places = sides.map(|(at, high, u)| {
                (Vec3::new(at.x, high, at.y), Vec2::new(u, (top - high) / PICTURE.0))
            });
            self.quad(places, out.extend(0.0).xzy());
        }
        let floor = corners.map(|at| (Vec3::new(at.x, top, at.y), at / PICTURE.0));
        self.quad(floor, Vec3::Y);
    }

    /// Four corners in a ring, and the way that they look.
    fn quad(&mut self, corners: [(Vec3, Vec2); 4], normal: Vec3) {
        let first = self.corners.len() as u32;
        let [a, b, c] = [0, 1, 2].map(|at| corners[at].0);
        let looks_out = (b - a).cross(c - a).dot(normal) > 0.0;
        let order = if looks_out { [0, 1, 2, 0, 2, 3] } else { [0, 2, 1, 0, 3, 2] };
        self.triangles.extend(order.map(|corner| first + corner));
        for (corner, place) in corners {
            self.corners.push(corner);
            self.places.push(place);
            self.normals.push(normal);
        }
    }

    fn mesh(self) -> Mesh {
        Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::RENDER_WORLD)
            .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, self.corners)
            .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, self.normals)
            .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, self.places)
            .with_inserted_indices(Indices::U32(self.triangles))
    }
}

/// The bases of a town, by the square that they stand in.
fn parts(town: &Town, shape: &Shape) -> BTreeMap<(i32, i32), Bases> {
    let mut parts: BTreeMap<_, Bases> = BTreeMap::new();
    let has_hills = |map: &Map| !map.hills.is_empty() || map.land.is_some();
    if !has_hills(&town.0) && !town.0.shown().joins().any(|(_, map)| has_hills(map)) {
        return parts;
    }
    for building in town.0.shown().buildings() {
        if let Some(base) = Base::of(&building, shape) {
            let part = (Vec2::from(building.area.middle()) / PART).floor().as_ivec2();
            parts.entry((part.x, part.y)).or_default().add(&base, middle(part.into()));
        }
    }
    parts
}

fn middle((x, z): (i32, i32)) -> Vec2 {
    (Vec2::new(x as f32, z as f32) + 0.5) * PART
}

/// The meshes of all bases of a town, by the square that they stand in, and what they are made of.
struct Walls {
    parts: Vec<((i32, i32), Mesh)>,
    stones: Option<Image>,
}

impl OfAMap for Walls {
    fn of(town: &Town, shape: &Shape) -> Self {
        let parts = parts(town, shape).into_iter().map(|(part, bases)| (part, bases.mesh()));
        let parts: Vec<_> = parts.collect();
        let stones = (!parts.is_empty()).then(stones);
        Self { parts, stones }
    }
}

fn spawn(
    mut commands: Commands,
    map: ThisMap,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    images: Option<ResMut<Assets<Image>>>,
) {
    let Walls { parts, stones } = map.part();
    if parts.is_empty() {
        return;
    }
    let stones = images.zip(stones).map(|(mut images, stones)| images.add(stones));
    let paint = materials.add(StandardMaterial {
        base_color_texture: stones,
        perceptual_roughness: 0.95,
        reflectance: 0.2,
        ..default()
    });
    for (part, mesh) in parts {
        commands.spawn((
            Name::new("Foundations"),
            Mesh3d(meshes.add(mesh)),
            MeshMaterial3d(paint.clone()),
            Transform::from_translation(middle(part).extend(0.0).xzy()),
            VisibilityRange::abrupt(0.0, OUT_OF_SIGHT),
            NotShadowCaster,
            not_mirrored(),
        ));
    }
}

/// A picture of a wall of lava stones that goes on over its edges.
fn stones() -> Image {
    let (_, side, count) = PICTURE;
    let mut rng = fastrand::Rng::with_seed(0x1a7a);
    let cells: Vec<(Vec2, f32)> = (0..count * count)
        .map(|at| {
            let cell = Vec2::new((at % count) as f32, (at / count) as f32);
            (cell + 0.18 + 0.64 * Vec2::new(rng.f32(), rng.f32()), rng.f32())
        })
        .collect();
    let mut data = Vec::with_capacity(side * side * 4);
    for texel in 0..side * side {
        let at =
            Vec2::new((texel % side) as f32, (texel / side) as f32) * count as f32 / side as f32;
        // The stone whose middle is nearest, and how near the next one is.
        let (mut nearest, mut second, mut shade) = (f32::MAX, f32::MAX, 0.0);
        for (middle, tone) in &cells {
            let away = *middle - at;
            let away = away - (away / count as f32).round() * count as f32;
            let away = away.length();
            if away < nearest {
                (second, nearest, shade) = (nearest, away, *tone);
            } else {
                second = second.min(away);
            }
        }
        let joint = ((second - nearest - 0.07) / 0.09).clamp(0.0, 1.0);
        let grain = 0.86 + 0.28 * rng.f32();
        // A stone is round: darker towards its edge.
        let stone = COLORS[0].lerp(COLORS[1], shade) * (1.1 - 0.35 * nearest);
        let color = (COLORS[2].lerp(stone, joint) * grain).round();
        data.extend([color.x as u8, color.y as u8, color.z as u8, 255]);
    }
    let size = Extent3d { width: side as u32, height: side as u32, depth_or_array_layers: 1 };
    let usage = RenderAssetUsages::RENDER_WORLD;
    let format = TextureFormat::Rgba8UnormSrgb;
    let mut picture = Image::new(size, TextureDimension::D2, data, format, usage);
    picture.sampler = ImageSampler::Descriptor(ImageSamplerDescriptor {
        address_mode_u: ImageAddressMode::Repeat,
        address_mode_v: ImageAddressMode::Repeat,
        ..ImageSamplerDescriptor::linear()
    });
    now(with_smaller_copies(picture))
}

#[cfg(test)]
mod tests {
    use benskin_sim::{map::BuildingKind, region::Region};

    use super::*;
    use crate::travel::land;

    fn on(region: Region) -> (Town, Shape) {
        let (map, relief) = land(region);
        (Town(map), Shape(relief))
    }

    #[test]
    fn no_corner_of_a_house_on_the_slope_hangs_in_the_air_or_covers_its_front() {
        let (town, shape) = on(Region::SlopeTown);
        let mut bases = 0;
        for building in town.0.buildings().iter().filter(|it| !standing::leans(it)) {
            let foot = standing::building(building, &shape).translation.y;
            let base = Base::of(building, &shape);
            bases += usize::from(base.is_some());
            for (corner, (x, z)) in building.area.corners().into_iter().enumerate() {
                let ground = shape.0.height(x, z);
                let lowest = base.map_or(foot, |it| it.feet[corner]);
                assert!(lowest < ground + LOWEST, "{building:?}: {lowest} m over {ground} m");
            }
        }
        assert!(bases > 700, "only {bases} houses have a base");
    }

    #[test]
    fn nobody_climbs_to_a_door_on_a_hill() {
        // The highest step up to the middle of a front, or to the first step of its stairs, in metres.
        const STEP: f32 = 0.36;
        for region in Region::ALL {
            let (town, shape) = on(region);
            // The crane has no door, and its arm is over the sea.
            let has_a_door =
                |it: &&Building| !standing::leans(it) && it.kind != BuildingKind::QuayCrane;
            for building in town.0.buildings().iter().filter(has_a_door) {
                let foot = standing::building(building, &shape).translation.y;
                let step = foot - standing::before_the_entrance(building, &shape);
                assert!(step < STEP, "{region:?}: {step} m up to the door of {building:?}");
            }
        }
    }

    #[test]
    fn a_level_town_has_no_bases() {
        // Alone, because the first road behind its gate has hills.
        let (town, shape) = (Town(crate::street::map()), Shape(crate::street::relief()));
        assert!(parts(&town, &shape).is_empty());
    }

    #[test]
    fn the_bases_look_out_of_their_houses() {
        let base = Base {
            corners: [(5.0, 4.0), (5.0, -4.0), (-5.0, -4.0), (-5.0, 4.0)].map(Vec2::from),
            top: 1.0,
            feet: [0.0; 4],
        };
        let mut bases = Bases::default();
        bases.add(&base, Vec2::ZERO);
        for triangle in bases.triangles.chunks(3) {
            let [a, b, c] = [0, 1, 2].map(|at| bases.corners[triangle[at] as usize]);
            let faces = (b - a).cross(c - a);
            assert!(faces.dot(bases.normals[triangle[0] as usize]) > 0.0);
            assert!(faces.dot((a + b + c) / 3.0 - Vec3::Y * 0.5) > 0.0);
        }
    }
}
