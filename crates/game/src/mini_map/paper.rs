//! The drawing under the map: the ground, the houses, the trees and the roads, in the manner of a
//! printed street map. The game draws it once from the list of streets and buildings, and again
//! when the driver finds a shortcut.

use benskin_sim::{
    known::{Known, Road},
    map::{Area, BuildingKind, Map, ObjectKind, Street},
};
use bevy::{
    asset::{AssetPath, RenderAssetUsages, embedded_path},
    image::{ImageAddressMode, ImageFilterMode, ImageSampler, ImageSamplerDescriptor},
    prelude::*,
    render::render_resource::{AsBindGroup, Extent3d, ShaderType, TextureDimension, TextureFormat},
    shader::ShaderRef,
};

/// How many pixels of the drawing a metre takes.
const FINE: f32 = 2.0;
/// The drawing goes on this far past the ground, in metres, so that its edge is never in sight as
/// a line.
const MARGIN: f32 = 24.0;
/// One pixel of the ridden roads, in metres.
const COARSE: f32 = 5.0;
/// A point of a ridden road colours this much around it, in metres.
const COLOURS: f32 = 7.5;
/// The dark line beside a road, in metres.
const CASING: f32 = 1.0;
/// An earth road is a line of dashes this long, in metres.
const DASH: f32 = 6.0;
/// A road worse than this is an earth road.
const EARTH: f32 = 0.35;

type Paint = [u8; 3];
// Mixes of the colours in the palette with `charcoal`: dark ones, so that the roads and the signs
// stand out, and the map never dazzles at night.
/// `foliage`: bush, where nobody rides.
const BUSH: Paint = [0x22, 0x2a, 0x20];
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
    /// The browser needs the size of a uniform to be a multiple of 16 bytes.
    pub(super) unused: f32,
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

/// Pixels in rows, from the corner with the lowest `x` and `z`.
struct Sheet<const N: usize> {
    pixels: Vec<[u8; N]>,
    width: usize,
    low: (f32, f32),
    /// Pixels for each metre.
    fine: f32,
}

impl<const N: usize> Sheet<N> {
    fn new(area: &Area, fine: f32, paint: [u8; N]) -> Self {
        let (width, height) = area.size();
        let count = |metres: f32| (metres * fine).ceil() as usize;
        let width = count(width);
        Self { pixels: vec![paint; width * count(height)], width, low: area.low, fine }
    }

    fn height(&self) -> usize {
        self.pixels.len() / self.width
    }

    /// The pixels whose middle is inside.
    fn fill(&mut self, area: &Area, paint: [u8; N]) {
        let pixels = |from: f32, to: f32, low: f32, count: usize| {
            // A negative number becomes 0.
            let at = |metres: f32| (((metres - low) * self.fine).round() as usize).min(count);
            at(from)..at(to)
        };
        let columns = pixels(area.low.0, area.high.0, self.low.0, self.width);
        for row in pixels(area.low.1, area.high.1, self.low.1, self.height()) {
            let start = row * self.width;
            self.pixels[start + columns.start..start + columns.end].fill(paint);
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
        Road::Main if street.is_across() => class(5.0, AXIS),
        Road::Main => class(4.5, MAIN),
        Road::Shortcut if street.quality < EARTH => Class { half: 1.6, paint: TRACK, dashed: true },
        Road::Shortcut => class(3.0, LANE),
    })
}

/// Draws the map for a driver who knows these roads.
pub(super) fn draw(map: &Map, known: &Known) -> Image {
    // The last number says where the roads are.
    let off_road = |[red, green, blue]: Paint| [red, green, blue, 0];
    let on_road = |[red, green, blue]: Paint| [red, green, blue, u8::MAX];
    let mut sheet = Sheet::new(&area(map), FINE, off_road(BUSH));
    for ground in &map.ground {
        sheet.fill(ground, off_road(GROUND));
    }
    let trees =
        [ObjectKind::LargeTree, ObjectKind::SmallTree, ObjectKind::Palm, ObjectKind::BananaPlant];
    for tree in map.objects().iter().filter(|object| trees.contains(&object.kind)) {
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
            Goods | Terrace | Display => sheet.fill(&building.area, off_road(GOODS)),
            _ => {
                sheet.fill(&building.area, off_road(HOUSE_EDGE));
                sheet.fill(&building.area.grown(-1.0 / FINE), off_road(HOUSE));
            }
        }
    }
    // The main roads come first in the list, and lie over the others.
    let roads: Vec<_> = (map.streets.iter().rev())
        .filter_map(|street| Some((street, class(street, known)?)))
        .collect();
    for (street, class) in roads.iter().filter(|(_, class)| !class.dashed) {
        sheet.fill(&street.area(class.half + CASING), on_road(ROAD_EDGE));
    }
    for (street, class) in &roads {
        let road = street.area(class.half);
        if !class.dashed {
            sheet.fill(&road, on_road(class.paint));
            continue;
        }
        let dashes = (street.length() / (2.0 * DASH)) as u16;
        for dash in 0..dashes {
            let from = f32::from(dash) * 2.0 * DASH;
            let mut piece = road;
            if street.is_across() {
                piece.low.0 += from;
                piece.high.0 = piece.low.0 + DASH;
            } else {
                piece.low.1 += from;
                piece.high.1 = piece.low.1 + DASH;
            }
            sheet.fill(&piece, on_road(class.paint));
        }
    }
    image(sheet, TextureFormat::Rgba8UnormSrgb)
}

/// Where the driver rode.
pub(super) fn ridden(map: &Map, known: &Known) -> Image {
    let mut sheet = Sheet::new(&area(map), 1.0 / COARSE, [0]);
    for point in known.ridden() {
        sheet.fill(&Area::around(point, (COLOURS, COLOURS)), [u8::MAX]);
    }
    image(sheet, TextureFormat::R8Unorm)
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
mod tests {
    use super::*;

    /// On the quiet street, an earth road far from its crossings.
    const QUIET: (f32, f32) = (-120.0, 30.0);

    /// The largest drawing, and the colour and the road at a place.
    fn pixel(map: &Map, image: &Image, (x, z): (f32, f32)) -> (Paint, bool) {
        let low = area(map).low;
        let (column, row) = (((x - low.0) * FINE) as usize, ((z - low.1) * FINE) as usize);
        let at = (row * image.width() as usize + column) * 4;
        let data = image.data.as_deref().unwrap_or_default();
        let &[red, green, blue, road] = &data[at..at + 4] else { return default() };
        ([red, green, blue], road > 0)
    }

    #[test]
    fn the_main_roads_are_there_and_a_shortcut_comes_once_it_is_found() {
        let (map, mut known) = (Map::first(1), Known::default());
        let first = draw(&map, &known);
        assert_eq!(pixel(&map, &first, (0.0, 30.0)), (MAIN, true));
        assert_eq!(pixel(&map, &first, (60.0, -150.0)), (AXIS, true));
        let on_shortcut = |image: &Image| {
            (0_u8..12).any(|step| pixel(&map, image, (QUIET.0, QUIET.1 + f32::from(step))).1)
        };
        assert!(!on_shortcut(&first));
        known.ride(&map, QUIET.0, QUIET.1);
        assert!(on_shortcut(&draw(&map, &known)));
    }

    #[test]
    fn every_house_shows_but_the_hut_of_the_police_does_not() {
        let map = Map::first(1);
        let image = draw(&map, &Known::default());
        for building in map.buildings() {
            let (paint, _) = pixel(&map, &image, building.area.middle());
            let police = building.kind == BuildingKind::PoliceHut;
            assert_eq!(paint == GROUND, police, "{building:?}");
        }
    }

    #[test]
    fn the_drawing_has_every_smaller_size_and_fits_a_phone() {
        let image = draw(&Map::first(1), &Known::default());
        assert!(image.width().max(image.height()) <= 4096);
        let (mut width, mut height, mut pixels) = (image.width(), image.height(), 0);
        for _ in 0..image.texture_descriptor.mip_level_count {
            pixels += width * height;
            (width, height) = ((width / 2).max(1), (height / 2).max(1));
        }
        assert_eq!(image.data.map(|data| data.len()), Some(pixels as usize * 4));
    }

    #[test]
    fn only_a_ridden_road_has_a_colour() {
        let (map, mut known) = (Map::first(1), Known::default());
        let coloured = |known: &Known| {
            let image = ridden(&map, known);
            let count = (image.width() * image.height()) as usize;
            image.data.unwrap_or_default()[..count].iter().filter(|pixel| **pixel > 0).count()
        };
        assert_eq!(coloured(&known), 0);
        known.ride(&map, 0.0, 30.0);
        assert_eq!(coloured(&known), 9, "15 m on each side");
    }
}
