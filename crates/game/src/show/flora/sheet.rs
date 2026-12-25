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

    /// Its height, when its width is 1.
    pub(super) fn height(self) -> f32 {
        let [_, _, width, height] = self.squares();
        height / width
    }

    /// The texture coordinates of a place in it: `across` from left to right, `up` from its foot.
    pub(crate) fn place(self, across: f32, up: f32) -> [f32; 2] {
        // Half a texel of a small copy stays free at each edge.
        const EDGE: f32 = 0.012;
        let [left, top, width, height] = self.squares();
        let inside = |share: f32| EDGE + share * (1.0 - 2.0 * EDGE);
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
    fn half(&self) -> Self {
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

    /// The share of the texels that show, when each is this many times as full.
    fn shown(&self, times: f32) -> f32 {
        let shown = self.texels.iter().filter(|it| it[3] * times >= CUT).count();
        shown as f32 / self.texels.len() as f32
    }

    /// How many times as full its texels must be, to show as much as `share` of it. Without this, a
    /// tree would lose its leaves with the distance.
    fn keeps(&self, share: f32) -> f32 {
        let (mut low, mut high) = (0.5, 6.0);
        for _ in 0..10 {
            let middle = f32::midpoint(low, high);
            if self.shown(middle) < share { low = middle } else { high = middle }
        }
        high
    }
}

/// Paints the picture, this many texels wide, with all its smaller copies.
pub(crate) fn picture(side: usize) -> Image {
    let square = side / SQUARES as usize;
    let copies = (square / SMALLEST_SQUARE).ilog2() + 1;
    let cells = crate::work::on_all_cores(&Cell::ALL, |&cell| {
        let mut canvas =
            leaves::painted(cell, square).unwrap_or_else(|| bark::painted(cell, square));
        let share = canvas.shown(1.0);
        (0..copies)
            .map(|copy| {
                if copy > 0 {
                    canvas = canvas.half();
                }
                let times = if copy > 0 { canvas.keeps(share) } else { 1.0 };
                (canvas.wide, bytes(&canvas, times))
            })
            .collect::<Vec<_>>()
    });
    let mut data = Vec::new();
    for copy in 0..copies as usize {
        let (side, square) = (side >> copy, square >> copy);
        let mut whole = vec![0; side * side * 4];
        for (cell, copies) in Cell::ALL.iter().zip(&cells) {
            let [left, top, ..] = cell.squares().map(|it| it as usize * square);
            let (wide, texels) = &copies[copy];
            for (row, line) in texels.chunks_exact(wide * 4).enumerate() {
                let from = ((top + row) * side + left) * 4;
                whole[from..from + line.len()].copy_from_slice(line);
            }
        }
        data.extend(whole);
    }
    let size = Extent3d { width: side as u32, height: side as u32, depth_or_array_layers: 1 };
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
