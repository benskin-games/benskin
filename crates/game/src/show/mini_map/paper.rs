//! The drawing under the map: the ground, the houses, the trees and the roads, in the manner of a
//! printed street map. The game draws it once from the list of streets and buildings, and again
//! when the driver finds a shortcut.

use benskin_sim::{
    country::Reach,
    known::{Known, Road, Seen},
    map::{Area, BuildingKind, Life, Lot, Map, ObjectKind, Street},
};
use bevy::{
    asset::{AssetPath, RenderAssetUsages, embedded_path},
    image::{ImageAddressMode, ImageFilterMode, ImageSampler, ImageSamplerDescriptor},
    prelude::*,
    render::render_resource::{AsBindGroup, Extent3d, ShaderType, TextureDimension, TextureFormat},
    shader::ShaderRef,
};

use super::{land, waters};

/// How many pixels of the drawing a metre takes, if the graphics chip can hold so many.
const FINE: f32 = 1.5;
/// The drawing goes on this far past the ground, in metres, so that its edge is never in sight as
/// a line.
const MARGIN: f32 = 24.0;
/// What the driver uncovered goes on this far past the drawing, in metres: further than he sees from a
/// road or around a place. So it ends in a round edge, and not at the border of the map. `paper.wesl` has
/// it too.
const BEYOND: f32 = 280.0;
/// One pixel of the ridden roads, in metres.
const COARSE: f32 = 5.0;
/// A point of a ridden road colours this much around it, in metres.
const COLOURS: f32 = 7.5;
/// The dark line beside a road, in metres.
const CASING: f32 = 1.0;
/// An earth road is a line of dashes this long, in metres.
const DASH: f32 = 6.0;
/// Half the width of an earth road on the map, in metres.
const TRACK_HALF: f32 = 1.6;
/// A road worse than this is an earth road.
const EARTH: f32 = 0.35;

pub(super) type Paint = [u8; 3];
// Mixes of the colours in the palette with `charcoal`: dark ones, so that the roads and the signs
// stand out, and the map never dazzles at night.
/// `foliage`: bush, where nobody rides.
pub(super) const BUSH: Paint = [0x22, 0x2a, 0x20];
/// `charcoal`, a little lighter.
const GROUND: Paint = [0x33, 0x2f, 0x2c];
/// `laterite_dust`.
const HOUSE: Paint = [0x5a, 0x4c, 0x40];
const HOUSE_EDGE: Paint = [0x7d, 0x67, 0x54];
/// `ripe_plantain`: what traders put outside.
const GOODS: Paint = [0x74, 0x62, 0x34];
/// `foliage`.
const TREE: Paint = [0x3a, 0x60, 0x38];
const AXIS: Paint = [0xd9, 0x8a, 0x2b];
const MAIN: Paint = [0xc9, 0xb0, 0x70];
const LANE: Paint = [0x9a, 0x94, 0x8a];
const TRACK: Paint = [0xb8, 0x6b, 0x42];
const ROAD_EDGE: Paint = [0x17, 0x15, 0x14];

/// The last number of a pixel beside the roads. In the bush it is 0.
const OFF_ROAD: u8 = 128;

/// The drawing, and the roads that the driver rode on top of it.
#[derive(Asset, AsBindGroup, TypePath, Debug, Clone)]
pub(super) struct Paper {
    #[uniform(0)]
    pub(super) look: Look,
    #[texture(1)]
    #[sampler(2)]
    pub(super) sheet: Handle<Image>,
    #[texture(3)]
    #[sampler(4)]
    pub(super) ridden: Handle<Image>,
    /// What the driver uncovered. Only the large map hides the rest.
    #[texture(5)]
    #[sampler(6)]
    pub(super) seen: Handle<Image>,
}

/// Which part of the drawing shows. `paper.wesl` says what each number is.
#[derive(ShaderType, Debug, Clone, Copy, Default, PartialEq)]
pub(super) struct Look {
    pub(super) at: Vec2,
    pub(super) across: Vec2,
    pub(super) down: Vec2,
    pub(super) low: Vec2,
    pub(super) size: Vec2,
    pub(super) round: f32,
    /// Without one, everything that the drawing has.
    pub(super) layer: f32,
}

impl Look {
    /// Only the bush: it lies under every map, or it would hide the next one.
    pub(super) const BUSH: f32 = 1.0;
    /// Everything but the bush.
    pub(super) const LAND: f32 = 2.0;
}

impl UiMaterial for Paper {
    fn fragment_shader() -> ShaderRef {
        let path = AssetPath::from_path_buf(embedded_path!("paper.wesl"));
        ShaderRef::Path(path.with_source("embedded"))
    }
}

/// The ground that the drawing shows.
pub(super) fn area(map: &Map) -> Area {
    let mut whole = Area { low: (0.0, 0.0), high: (0.0, 0.0) };
    for ground in &map.ground {
        whole.low = (whole.low.0.min(ground.low.0), whole.low.1.min(ground.low.1));
        whole.high = (whole.high.0.max(ground.high.0), whole.high.1.max(ground.high.1));
    }
    whole.grown(MARGIN)
}

/// How many pixels a metre takes, so that no side of the drawing has more than `most` of them.
pub(super) fn fine_within(most: u32, map: &Map) -> f32 {
    let (width, height) = area(map).size();
    // Half a pixel less, because a side is rounded up.
    FINE.min((most as f32 - 0.5) / width.max(height))
}

/// The area for what the driver uncovered of a drawing.
pub(super) fn around(drawing: Area) -> Area {
    drawing.grown(BEYOND)
}

/// Pixels in rows, from the corner with the lowest `x` and `z`.
pub(super) struct Sheet<const N: usize> {
    pixels: Vec<[u8; N]>,
    width: usize,
    low: (f32, f32),
    /// Pixels for each metre.
    fine: f32,
}

impl<const N: usize> Sheet<N> {
    pub(super) fn new(area: &Area, fine: f32, paint: [u8; N]) -> Self {
        let (width, height) = area.size();
        let count = |metres: f32| (metres * fine).ceil() as usize;
        let width = count(width);
        Self { pixels: vec![paint; width * count(height)], width, low: area.low, fine }
    }

    /// The pixel at a place.
    #[cfg(test)]
    pub(super) fn at(&self, x: f32, z: f32) -> [u8; N] {
        let at = |metres: f32, low: f32| ((metres - low) * self.fine) as usize;
        self.pixels[at(z, self.low.1) * self.width + at(x, self.low.0)]
    }

    fn height(&self) -> usize {
        self.pixels.len() / self.width
    }

    /// The pixels whose middle is inside.
    pub(super) fn fill(&mut self, area: &Area, paint: [u8; N]) {
        self.fill_where(area, |_, _| 1.0, paint);
    }

    /// The pixels inside, and a part of the paint for those on the edge, so that a slanted line has
    /// no steps.
    pub(super) fn fill_lot(&mut self, lot: &Lot, paint: [u8; N]) {
        let mut area = Area { low: lot.middle(), high: lot.middle() };
        for (x, z) in lot.corners() {
            area.low = (area.low.0.min(x), area.low.1.min(z));
            area.high = (area.high.0.max(x), area.high.1.max(z));
        }
        // Half a pixel smaller, a pixel on the edge is half a pixel away from it.
        let inner = lot.grown(-0.5 / self.fine);
        let fine = self.fine;
        let share = |x, z| 1.0 - inner.distance(x, z) * fine;
        self.fill_where(&area.grown(1.0 / fine), share, paint);
    }

    /// Paints the pixels in this area, each with the share that it gets.
    pub(super) fn fill_where(
        &mut self,
        area: &Area,
        share: impl Fn(f32, f32) -> f32,
        paint: [u8; N],
    ) {
        let pixels = |from: f32, to: f32, low: f32, count: usize| {
            // A negative number becomes 0.
            let at = |metres: f32| (((metres - low) * self.fine).round() as usize).min(count);
            at(from)..at(to)
        };
        let columns = pixels(area.low.0, area.high.0, self.low.0, self.width);
        for row in pixels(area.low.1, area.high.1, self.low.1, self.height()) {
            let start = row * self.width;
            let z = self.low.1 + (row as f32 + 0.5) / self.fine;
            for column in columns.clone() {
                let share = share(self.low.0 + (column as f32 + 0.5) / self.fine, z);
                if share <= 0.0 {
                    continue;
                }
                for (part, paint) in self.pixels[start + column].iter_mut().zip(paint) {
                    let (from, to) = (f32::from(*part), f32::from(paint));
                    *part = (from + (to - from) * share.min(1.0)).round() as u8;
                }
            }
        }
    }
}

/// The colour of a road, and whether it is only a line of dashes.
struct Class {
    half: f32,
    paint: Paint,
    dashed: bool,
}

/// `None` for a road that the driver does not know.
fn class(street: &Street, known: &Known) -> Option<Class> {
    let class = |half, paint| Class { half, paint, dashed: false };
    Some(match known.road(street)? {
        Road::Main if street.life == Life::Axis => class(5.0, AXIS),
        Road::Main => class(4.5, MAIN),
        Road::Shortcut if street.quality < EARTH && !street.highway => {
            Class { half: TRACK_HALF, paint: TRACK, dashed: true }
        }
        Road::Shortcut => class(3.0, LANE),
    })
}

/// The ground of a road, and a little more at its ends, so that a bend has no gap on its outside.
/// Its dark edge lies only beside it: before its end, the edge would cross the road of the next map.
fn joined(street: &Street, half: f32, edge: f32) -> Lot {
    let middle = street.point(street.length() / 2.0, 0.0);
    Lot::around(middle, (street.length() / 2.0 + half / 2.0, half + edge), street.ahead())
}

/// The finest drawing.
#[cfg(test)]
fn draw(map: &Map, known: &Known) -> Image {
    draw_at(FINE, map, known)
}

// The last number of a pixel says where the roads are, and what is only bush.
fn in_the_bush([red, green, blue]: Paint) -> [u8; 4] {
    [red, green, blue, 0]
}

fn off_road([red, green, blue]: Paint) -> [u8; 4] {
    [red, green, blue, OFF_ROAD]
}

fn on_road([red, green, blue]: Paint) -> [u8; 4] {
    [red, green, blue, u8::MAX]
}

/// Draws the map for a driver who knows these roads, with this many pixels for each metre.
pub(super) fn draw_at(fine: f32, map: &Map, known: &Known) -> Image {
    let mut sheet = Sheet::new(&area(map), fine, in_the_bush(BUSH));
    land::draw(&mut sheet, map, off_road(GROUND));
    waters::draw(&mut sheet, map, off_road);
    let is_tree = |kind: ObjectKind| {
        use ObjectKind::{BananaPlant, Crop, LargeTree, Palm, SmallTree};
        matches!(kind, LargeTree | SmallTree | Palm | BananaPlant | Crop(_))
    };
    for tree in map.objects().iter().filter(|object| is_tree(object.kind)) {
        // Two boxes over each other make a round crown.
        for half in [(2.5, 1.5), (1.5, 2.5)] {
            sheet.fill(&Area::around(tree.at, half), off_road(TREE));
        }
    }
    for building in map.buildings() {
        use BuildingKind::{Display, Goods, PoliceHut, Terrace};
        match building.kind {
            // The map knows nothing about the police.
            PoliceHut => {}
            Goods | Terrace | Display => sheet.fill_lot(&building.area, off_road(GOODS)),
            _ => {
                sheet.fill_lot(&building.area, off_road(HOUSE_EDGE));
                sheet.fill_lot(&building.area.grown(-1.0 / fine), off_road(HOUSE));
            }
        }
    }
    for yard in map.shortcuts.iter().filter(|yard| known.has_found(yard)) {
        dash(&mut sheet, yard.way(), TRACK_HALF, on_road(TRACK));
    }
    // The main roads come first in the list, and lie over the others.
    let behind = land::roads_behind_gates(map);
    let behind = behind.iter().map(|(road, goes_on)| (road, goes_on));
    let roads: Vec<_> = behind
        .chain(map.streets.iter().rev().map(|street| (street, street)))
        .filter_map(|(road, street)| Some((street, class(road, known)?)))
        .collect();
    for (street, class) in roads.iter().filter(|(_, class)| !class.dashed) {
        sheet.fill_lot(&joined(street, class.half, CASING), on_road(ROAD_EDGE));
    }
    for (street, class) in &roads {
        if !class.dashed {
            sheet.fill_lot(&joined(street, class.half, 0.0), on_road(class.paint));
            continue;
        }
        dash(&mut sheet, street, class.half, on_road(class.paint));
    }
    image(sheet, TextureFormat::Rgba8UnormSrgb)
}

/// Draws a part of the river of the country, where no other map is known. No road is on it.
pub(super) fn draw_river(fine: f32, area: &Area, river: &[Reach]) -> [Image; 2] {
    let mut sheet = Sheet::new(area, fine, in_the_bush(BUSH));
    waters::draw_river(&mut sheet, river, off_road);
    let nobody_rode = Sheet { pixels: vec![[0]], width: 1, low: area.low, fine: 1.0 };
    [image(sheet, TextureFormat::Rgba8UnormSrgb), image(nobody_rode, TextureFormat::R8Unorm)]
}

/// A line of dashes along a way.
fn dash<const N: usize>(sheet: &mut Sheet<N>, way: &Street, half: f32, paint: [u8; N]) {
    let dashes = (way.length() / (2.0 * DASH)) as u16;
    for dash in 0..dashes {
        let middle = way.point((f32::from(dash) * 2.0 + 0.5) * DASH, 0.0);
        sheet.fill_lot(&Lot::around(middle, (DASH / 2.0, half), way.ahead()), paint);
    }
}

/// Where the driver rode.
pub(super) fn ridden(map: &Map, known: &Known) -> Image {
    let mut sheet = Sheet::new(&area(map), 1.0 / COARSE, [0]);
    for point in known.ridden().chain(land::ridden_behind_gates(map, known)) {
        sheet.fill(&Area::around(point, (COLOURS, COLOURS)), [u8::MAX]);
    }
    image(sheet, TextureFormat::R8Unorm)
}

/// What the driver uncovered.
pub(super) fn uncovered(seen: &Seen) -> Image {
    let (cells, width) = seen.cells();
    let pixels = cells.iter().map(|cell| [*cell]).collect();
    image(Sheet { pixels, width, low: (0.0, 0.0), fine: 1.0 }, TextureFormat::R8Unorm)
}

fn image<const N: usize>(sheet: Sheet<N>, format: TextureFormat) -> Image {
    let (width, height) = (sheet.width, sheet.height());
    let size = Extent3d { width: width as u32, height: height as u32, depth_or_array_layers: 1 };
    let levels = with_smaller(sheet.pixels, width, height);
    let mut image = Image::new_uninit(size, TextureDimension::D2, format, {
        // Only the graphics card needs it.
        RenderAssetUsages::RENDER_WORLD
    });
    image.texture_descriptor.mip_level_count = levels.1;
    image.data = Some(levels.0.into_flattened());
    image.sampler = ImageSampler::Descriptor(ImageSamplerDescriptor {
        address_mode_u: ImageAddressMode::ClampToEdge,
        address_mode_v: ImageAddressMode::ClampToEdge,
        mag_filter: ImageFilterMode::Linear,
        min_filter: ImageFilterMode::Linear,
        mipmap_filter: ImageFilterMode::Linear,
        ..default()
    });
    image
}

/// The pixels, then the same drawing at half the size, and so on down to one pixel. Without the
/// small ones, a map seen from far would flicker. Also returns how many drawings there are.
fn with_smaller<const N: usize>(
    mut pixels: Vec<[u8; N]>,
    mut width: usize,
    mut height: usize,
) -> (Vec<[u8; N]>, u32) {
    let (mut start, mut levels) = (0, 1);
    while width.max(height) > 1 {
        let (half_width, half_height) = ((width / 2).max(1), (height / 2).max(1));
        let end = pixels.len();
        for row in 0..half_height {
            let rows = [row * 2, (row * 2 + 1).min(height - 1)];
            for column in 0..half_width {
                let columns = [column * 2, (column * 2 + 1).min(width - 1)];
                let mut sum = [0_u16; N];
                for from in rows.iter().flat_map(|row| columns.map(|at| start + row * width + at)) {
                    for (sum, part) in sum.iter_mut().zip(pixels[from]) {
                        *sum += u16::from(part);
                    }
                }
                pixels.push(sum.map(|sum| (sum / 4) as u8));
            }
        }
        (start, width, height) = (end, half_width, half_height);
        levels += 1;
    }
    (pixels, levels)
}

#[cfg(test)]
mod tests;
