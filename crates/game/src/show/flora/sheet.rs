//! The picture that every plant shares: leaves, whole palm leaves, grass and bark, side by side. The
//! game paints it when it starts, so it takes no download.

use bevy::{
    asset::RenderAssetUsages,
    image::{ImageFilterMode, ImageSampler, ImageSamplerDescriptor},
    math::Rect,
    prelude::*,
    render::render_resource::{Extent3d, TextureDimension, TextureFormat},
};

use super::{bark, leaves};

/// The picture has this many squares along each side. A cell takes some of them.
const SQUARES: f32 = 8.0;
/// The smallest copy of the picture still has this many texels for each square, so that two cells
/// never mix.
const SMALLEST_SQUARE: usize = 4;
/// How much of a full cell stays free at each edge: half a texel of the smallest copy. With less, the
/// chip mixes in the next cell, and an empty one cuts a hole across a trunk.
pub(super) const MARGIN: f32 = 0.5 / SMALLEST_SQUARE as f32;
/// The same for a cell whose edges are empty.
const THIN_MARGIN: f32 = 0.012;
/// Of a texel, what is less full than this does not show.
pub(super) const CUT: f32 = 0.5;

/// What a part of the picture shows. The lower edge of each is where it grows from.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) enum Cell {
    /// A twig with long leaves, as those of a mango tree.
    Long,
    /// A rosette of large round leaves.
    Round,
    /// A leaf made of many tiny ones.
    Feather,
    /// Narrow leaves that hang.
    Narrow,
    /// A twig with small leaves.
    Small,
    /// The same twig with red flowers.
    Blossom,
    /// Pink flowers over small leaves.
    Pink,
    /// A twig of bamboo.
    Cane,
    /// The whole leaf of a palm.
    Palm,
    /// The whole leaf of a banana plant.
    Banana,
    /// One long blade, as that of maize.
    Blade,
    /// Leaves so close that nothing shows between them.
    Mass,
    /// A tuft of grass.
    Grass,
    /// Short grass from edge to edge, to stand in rows.
    Lawn,
    /// High grass with ears.
    Ears,
    /// A leaf like a heart.
    Heart,
    /// A leaf like a hand.
    Hand,
    /// A low weed with broad leaves.
    Weed,
    /// A low weed with small white and yellow flowers.
    Flowers,
    /// Dark bark with deep grooves.
    Bark,
    /// Pale bark that peels off.
    PaleBark,
    /// The trunk of a palm, with a ring for each lost leaf.
    PalmBark,
    /// A smooth green stem.
    Stem,
}

impl Cell {
    pub(super) const ALL: [Self; 23] = [
        Self::Long,
        Self::Round,
        Self::Feather,
        Self::Narrow,
        Self::Small,
        Self::Blossom,
        Self::Pink,
        Self::Cane,
        Self::Palm,
        Self::Banana,
        Self::Blade,
        Self::Mass,
        Self::Grass,
        Self::Lawn,
        Self::Ears,
        Self::Heart,
        Self::Hand,
        Self::Weed,
        Self::Flowers,
        Self::Bark,
        Self::PaleBark,
        Self::PalmBark,
        Self::Stem,
    ];

    /// Its left upper corner, its width and its height, in squares.
    fn squares(self) -> [f32; 4] {
        match self {
            Self::Long => [0.0, 0.0, 2.0, 2.0],
            Self::Round => [2.0, 0.0, 2.0, 2.0],
            Self::Feather => [4.0, 0.0, 2.0, 2.0],
            Self::Narrow => [6.0, 0.0, 2.0, 2.0],
            Self::Small => [0.0, 2.0, 2.0, 2.0],
            Self::Blossom => [2.0, 2.0, 2.0, 2.0],
            Self::Pink => [4.0, 2.0, 2.0, 2.0],
            Self::Cane => [6.0, 2.0, 2.0, 2.0],
            Self::Palm => [0.0, 4.0, 2.0, 4.0],
            Self::Banana => [2.0, 4.0, 1.0, 4.0],
            Self::Blade => [3.0, 4.0, 1.0, 2.0],
            Self::Mass => [3.0, 6.0, 1.0, 1.0],
            Self::Grass => [4.0, 4.0, 2.0, 2.0],
            Self::Lawn => [3.0, 7.0, 1.0, 1.0],
            Self::Ears => [6.0, 4.0, 2.0, 2.0],
            Self::Heart => [4.0, 6.0, 1.0, 1.0],
            Self::Hand => [5.0, 6.0, 1.0, 1.0],
            Self::Weed => [6.0, 6.0, 1.0, 1.0],
            Self::Flowers => [7.0, 6.0, 1.0, 1.0],
            Self::Bark => [4.0, 7.0, 1.0, 1.0],
            Self::PaleBark => [5.0, 7.0, 1.0, 1.0],
            Self::PalmBark => [6.0, 7.0, 1.0, 1.0],
            Self::Stem => [7.0, 7.0, 1.0, 1.0],
        }
    }

    /// Whether it has no holes, so that nothing may show through it.
    pub(super) fn is_full(self) -> bool {
        matches!(self, Self::Mass | Self::Bark | Self::PaleBark | Self::PalmBark | Self::Stem)
    }

    /// Its height, when its width is 1.
    pub(super) fn height(self) -> f32 {
        let [_, _, width, height] = self.squares();
        height / width
    }

    /// The texture coordinates of a place in it: `across` from left to right, `up` from its foot.
    pub(crate) fn place(self, across: f32, up: f32) -> [f32; 2] {
        let [left, top, width, height] = self.squares();
        let edge = if self.is_full() { MARGIN } else { THIN_MARGIN };
        let inside = |share: f32| edge + share * (1.0 - 2.0 * edge);
        let (x, y) = (left + width * inside(across), top + height * (1.0 - inside(up)));
        [x / SQUARES, y / SQUARES]
    }
}

/// One cell while it is painted. Places in it are in widths of the cell, from its lower left corner.
pub(super) struct Canvas {
    /// Texels along its width.
    pub(super) wide: usize,
    pub(super) high: usize,
    /// Red, green, blue and how full, from 0 to 1, from the top row on.
    pub(super) texels: Vec<[f32; 4]>,
}

impl Canvas {
    /// An empty cell. What is painted later mixes with `behind` at its edges.
    pub(super) fn new(cell: Cell, square: usize, behind: Vec3) -> Self {
        let [_, _, width, height] = cell.squares();
        let (wide, high) = (width as usize * square, height as usize * square);
        let empty = behind.extend(0.0).to_array();
        Self { wide, high, texels: vec![empty; wide * high] }
    }

    /// Asks `color` for each texel in a part of the cell, and lays what it says over the texel.
    pub(super) fn paint(&mut self, part: Rect, color: impl Fn(Vec2) -> Option<[f32; 4]>) {
        let scale = self.wide as f32;
        let last = Vec2::new(self.wide as f32, self.high as f32) - 1.0;
        let clamp = |at: Vec2| (at * scale).clamp(Vec2::ZERO, last).as_uvec2();
        let (low, high) = (clamp(part.min), clamp(part.max));
        for up in low.y..=high.y {
            for x in low.x..=high.x {
                let at = (UVec2::new(x, up).as_vec2() + 0.5) / scale;
                let Some([red, green, blue, full]) = color(at) else { continue };
                let texel =
                    &mut self.texels[(self.high - 1 - up as usize) * self.wide + x as usize];
                for (old, new) in texel.iter_mut().zip([red, green, blue]) {
                    *old += (new - *old) * full;
                }
                texel[3] = 1.0 - (1.0 - texel[3]) * (1.0 - full);
            }
        }
    }

    /// Half as large. Empty texels do not change the colour of their neighbours.
    pub(super) fn half(&self) -> Self {
        let (wide, high) = (self.wide / 2, self.high / 2);
        let texel = |at: usize| {
            let (x, y) = (at % wide * 2, at / wide * 2);
            let four = [(0, 0), (1, 0), (0, 1), (1, 1)]
                .map(|(right, down)| self.texels[(y + down) * self.wide + x + right]);
            let weight = |it: &[f32; 4]| it[3] + 0.02;
            let all: f32 = four.iter().map(weight).sum();
            let mix = |part: usize| four.iter().map(|it| it[part] * weight(it)).sum::<f32>() / all;
            [mix(0), mix(1), mix(2), four.iter().map(|it| it[3]).sum::<f32>() / 4.0]
        };
        Self { wide, high, texels: (0..wide * high).map(texel).collect() }
    }

    /// The same, but its empty texels have the usual colour of the others, for the edges between them.
    pub(super) fn on_its_own_colour(mut self) -> Self {
        let color = |it: &[f32; 4]| Vec3::new(it[0], it[1], it[2]);
        let shown = || self.texels.iter().filter(|it| it[3] > 0.0);
        let usual = shown().map(color).sum::<Vec3>() / shown().count().max(1) as f32;
        for texel in self.texels.iter_mut().filter(|it| it[3] == 0.0) {
            *texel = usual.extend(0.0).to_array();
        }
        self
    }

    /// Its texels as the chip takes them, then those of its smaller copies. Each shows as much of the
    /// cell.
    pub(super) fn with_smaller_copies(self, copies: u32) -> Vec<(usize, Vec<u8>)> {
        let mut canvas = self;
        let share = canvas.shown(1.0);
        let copy = |copy| {
            if copy > 0 {
                canvas = canvas.half();
            }
            let times = if copy > 0 { canvas.keeps(share) } else { 1.0 };
            (canvas.wide, bytes(&canvas, times))
        };
        (0..copies).map(copy).collect()
    }

    /// The share of the texels that show, when each is this many times as full.
    fn shown(&self, times: f32) -> f32 {
        let shown = self.texels.iter().filter(|it| it[3] * times >= CUT).count();
        shown as f32 / self.texels.len() as f32
    }

    /// How many times as full its texels must be, to show as much as `share` of it. Without this, a
    /// tree would lose its leaves with the distance.
    fn keeps(&self, share: f32) -> f32 {
        // The search looks for the least that is enough. Bark would end right at the cut, and the
        // smallest mix with another cell would make a hole.
        if share >= 1.0 {
            return 1.0;
        }
        let (mut low, mut high) = (0.5, 6.0);
        for _ in 0..10 {
            let middle = f32::midpoint(low, high);
            if self.shown(middle) < share { low = middle } else { high = middle }
        }
        high
    }
}

/// The painted picture, for the pictures of whole plants.
pub(super) struct Sheet {
    side: usize,
    /// The picture and its smaller copies.
    copies: Vec<Vec<u8>>,
}

impl Sheet {
    #[cfg(test)]
    pub(super) fn painted(side: usize) -> Self {
        Self::of(&picture(side))
    }

    pub(super) fn of(picture: &Image) -> Self {
        let side = picture.width() as usize;
        let mut rest = picture.data.as_deref().unwrap_or_default();
        let sides = (0..picture.texture_descriptor.mip_level_count).map(|copy| side >> copy);
        let copies = sides.map(|side| {
            let (copy, after) = rest.split_at(side * side * 4);
            rest = after;
            copy.to_vec()
        });
        Self { side, copies: copies.collect() }
    }

    /// The copy in which a triangle between these places has about as many texels as it covers.
    pub(super) fn copy_for(&self, places: [Vec2; 3], covers: f32) -> usize {
        let area = (places[1] - places[0]).perp_dot(places[2] - places[0]).abs();
        let texels = area * (self.side * self.side) as f32;
        let copy = (texels / covers).max(1.0).log2() / 2.0;
        (copy.round() as usize).min(self.copies.len() - 1)
    }

    /// The colour there, linear, and how full it is.
    pub(super) fn texel(&self, copy: usize, place: Vec2) -> [f32; 4] {
        let side = self.side >> copy;
        let [across, down] = (place * side as f32).to_array().map(|it| (it as usize).min(side - 1));
        let from = (down * side + across) * 4;
        let [red, green, blue, full] = [0, 1, 2, 3].map(|part| self.copies[copy][from + part]);
        let color = LinearRgba::from(Srgba::rgb_u8(red, green, blue));
        [color.red, color.green, color.blue, f32::from(full) / 255.0]
    }
}

/// Paints the picture, this many texels wide, with all its smaller copies.
pub(crate) fn picture(side: usize) -> Image {
    let square = side / SQUARES as usize;
    let copies = (square / SMALLEST_SQUARE).ilog2() + 1;
    let cells = crate::work::on_all_cores(&Cell::ALL, |&cell| {
        let canvas = leaves::painted(cell, square).unwrap_or_else(|| bark::painted(cell, square));
        canvas.with_smaller_copies(copies)
    });
    let placed = Cell::ALL.iter().zip(&cells).map(|(cell, copies)| {
        let [left, top, ..] = cell.squares().map(|it| it as usize * square);
        ((left, top), copies.as_slice())
    });
    image_of((side, side), copies, placed)
}

/// One image of this size out of several parts, each with its left upper corner, its width and its
/// texels, and those of its smaller copies.
pub(super) fn image_of<'a>(
    (wide, high): (usize, usize),
    copies: u32,
    parts: impl Iterator<Item = ((usize, usize), &'a [(usize, Vec<u8>)])> + Clone,
) -> Image {
    let mut data = Vec::new();
    for copy in 0..copies as usize {
        let side = wide >> copy;
        let mut whole = vec![0; side * (high >> copy) * 4];
        for ((left, top), copies) in parts.clone() {
            let (part, texels) = &copies[copy];
            for (row, line) in texels.chunks_exact(part * 4).enumerate() {
                let from = (((top >> copy) + row) * side + (left >> copy)) * 4;
                whole[from..from + line.len()].copy_from_slice(line);
            }
        }
        data.extend(whole);
    }
    let size = Extent3d { width: wide as u32, height: high as u32, depth_or_array_layers: 1 };
    let mut image = Image::new_uninit(
        size,
        TextureDimension::D2,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::RENDER_WORLD,
    );
    image.data = Some(data);
    image.texture_descriptor.mip_level_count = copies;
    image.sampler = ImageSampler::Descriptor(ImageSamplerDescriptor {
        mag_filter: ImageFilterMode::Linear,
        min_filter: ImageFilterMode::Linear,
        mipmap_filter: ImageFilterMode::Linear,
        anisotropy_clamp: 4,
        ..default()
    });
    image
}

fn bytes(canvas: &Canvas, times: f32) -> Vec<u8> {
    let byte = |share: f32| (share.clamp(0.0, 1.0) * 255.0).round() as u8;
    let texel = |&[red, green, blue, full]: &[f32; 4]| [red, green, blue, full * times].map(byte);
    canvas.texels.iter().flat_map(texel).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// How full the picture is there in one of its copies, as the chip mixes it from four texels.
    fn full_at(copy: &[u8], side: usize, [x, y]: [f32; 2]) -> f32 {
        let at = Vec2::new(x, y) * side as f32 - 0.5;
        let (low, share) = (at.floor(), at - at.floor());
        let texel = |right: f32, down: f32| {
            let last = side as f32 - 1.0;
            let place = (low + Vec2::new(right, down)).clamp(Vec2::ZERO, Vec2::splat(last));
            f32::from(copy[(place.y as usize * side + place.x as usize) * 4 + 3]) / 255.0
        };
        let row = |down: f32| texel(0.0, down).lerp(texel(1.0, down), share.x);
        row(0.0).lerp(row(1.0), share.y)
    }

    #[test]
    fn bark_has_no_hole_in_any_copy() {
        const SIDE: usize = 256;
        let image = picture(SIDE);
        let data = image.data.unwrap();
        let (mut from, mut side) = (0, SIDE);
        for _ in 0..image.texture_descriptor.mip_level_count {
            let copy = &data[from..from + side * side * 4];
            for cell in Cell::ALL.into_iter().filter(|it| it.is_full()) {
                for (across, up) in (0..=8).flat_map(|x| (0..=8).map(move |y| (x, y))) {
                    let place = cell.place(across as f32 / 8.0, up as f32 / 8.0);
                    let full = full_at(copy, side, place);
                    assert!(full > 0.99, "{cell:?} at {across}, {up} of {side}: {full}");
                }
            }
            (from, side) = (from + copy.len(), side / 2);
        }
        assert_eq!((from, side), (data.len(), SMALLEST_SQUARE * SQUARES as usize / 2));
    }
}
