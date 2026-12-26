//! One large picture with the sides of every house, stall and pole that shows from afar. The game
//! paints them from the models: `soup/facade.rs`. The whole far town then still shares one material.

use bevy::{
    asset::RenderAssetUsages,
    image::ImageSampler,
    prelude::*,
    render::{
        ExtractSchedule, MainWorld, Render, RenderApp, RenderSystems,
        render_asset::RenderAssets,
        render_resource::{
            Extent3d, Origin3d, TexelCopyBufferLayout, TexelCopyTextureInfo, TextureAspect,
            TextureDimension, TextureFormat,
        },
        renderer::RenderQueue,
        texture::GpuImage,
    },
};

use crate::{
    finish::{Finished, TownPaint},
    soup::{Picture, SIDES, Sides, Soup, Spot, textured_sides},
    work,
};

/// The width and the height of a layer of the sheet, in texels: an old phone allows no more.
const LAYER: u32 = 2_048;
const LAYERS: u32 = 2;
/// The whole sheet: its layers under each other.
const SHEET: UVec2 = UVec2::new(LAYER, LAYERS * LAYER);
/// The sheet has so many smaller copies, itself counted, each one half as wide.
const COPIES: u32 = 4;
/// Each picture starts at a multiple of this, so that it does on every copy.
const STEP: u32 = 1 << (COPIES - 1);
/// The edge of a picture goes on for so many texels, or a small copy would show its neighbour.
const EDGE: u32 = 4;

/// A picture that waits for its place on the sheet.
pub(super) struct Patch {
    /// With its edges.
    size: UVec2,
    /// Without them.
    inner: UVec2,
    copies: Vec<Vec<u8>>,
    at: UVec2,
}

/// The sides of one look.
pub(super) struct Facade {
    pub(super) sides: Sides,
    pub(super) patches: Vec<Patch>,
}

/// A row of pictures of about the same height.
struct Shelf {
    top: u32,
    high: u32,
    used: u32,
}

/// The sheet, and what is free on it.
#[derive(Resource, Default)]
pub(super) struct Facades {
    sheet: Option<Handle<Image>>,
    shelves: Vec<Shelf>,
    /// On its way to the graphics chip.
    new: Vec<Patch>,
}

impl Facade {
    /// The sides of this model, with pauses.
    pub(super) async fn of(whole: &Soup) -> Option<Self> {
        Some(Self::painted(whole.sides().await?).await)
    }

    /// The same for a model with a picture of its own.
    pub(super) async fn of_textured(whole: &Mesh, picture: &Image) -> Option<Self> {
        Some(Self::painted(textured_sides(whole, picture).await?).await)
    }

    async fn painted(sides: Sides) -> Self {
        let mut patches = Vec::with_capacity(SIDES);
        for picture in &sides.pictures {
            work::pause().await;
            patches.push(Patch::new(picture));
        }
        Self { sides, patches }
    }
}

impl Patch {
    fn new(picture: &Picture) -> Self {
        let inner = picture.size;
        let size = (inner + 2 * EDGE).map(|it| it.next_multiple_of(STEP));
        let mut texels = Vec::with_capacity(size.element_product() as usize);
        for y in 0..size.y {
            for x in 0..size.x {
                let at = UVec2::new(x, y).saturating_sub(UVec2::splat(EDGE)).min(inner - 1);
                texels.push(picture.texels[(at.y * inner.x + at.x) as usize]);
            }
        }
        let mut copies = Vec::with_capacity(COPIES as usize);
        let mut now = size;
        for copy in 0..COPIES {
            if copy > 0 {
                texels = half(&texels, now);
                now /= 2;
            }
            copies.push(texels.iter().flat_map(|&it| bytes(it)).collect());
        }
        Self { size, inner, copies, at: UVec2::ZERO }
    }
}

/// The same picture with half as many texels along each side.
fn half(texels: &[Vec4], size: UVec2) -> Vec<Vec4> {
    let of = |x: u32, y: u32| texels[(y * size.x + x) as usize];
    let smaller = (0..size.y / 2).flat_map(|y| (0..size.x / 2).map(move |x| (2 * x, 2 * y)));
    smaller
        .map(|(x, y)| (of(x, y) + of(x + 1, y) + of(x, y + 1) + of(x + 1, y + 1)) / 4.0)
        .collect()
}

/// As the eye sees the colour. The share of glass stays as it is.
fn bytes(texel: Vec4) -> [u8; 4] {
    Srgba::from(LinearRgba::from_vec4(texel)).to_u8_array()
}

impl Facades {
    /// A free place of this size, if the sheet still has one.
    fn room(&mut self, size: UVec2) -> Option<UVec2> {
        let fits = |it: &&mut Shelf| {
            size.y <= it.high && size.y * 3 >= it.high * 2 && it.used + size.x <= SHEET.x
        };
        if let Some(shelf) = self.shelves.iter_mut().find(fits) {
            let at = UVec2::new(shelf.used, shelf.top);
            shelf.used += size.x;
            return Some(at);
        }
        let mut top = self.shelves.last().map_or(0, |it| it.top + it.high);
        if top % LAYER + size.y > LAYER {
            top = top.next_multiple_of(LAYER);
        }
        if size.y > LAYER || top + size.y > SHEET.y || size.x > SHEET.x {
            return None;
        }
        self.shelves.push(Shelf { top, high: size.y, used: size.x });
        Some(UVec2::new(0, top))
    }

    /// Puts the sides of a look on the sheet, and says where. What finds no room keeps its plain colours.
    pub(super) fn hang(&mut self, patches: Vec<Patch>) -> [Option<Spot>; SIDES] {
        let mut spots = [None; SIDES];
        for (spot, mut patch) in spots.iter_mut().zip(patches) {
            let Some(at) = self.room(patch.size) else {
                debug!("no room for a side of {}", patch.size);
                continue;
            };
            patch.at = at;
            *spot = Some(Spot {
                // The whole part of `y` is the layer.
                start: (at + EDGE).as_vec2() / LAYER as f32,
                size: patch.inner.as_vec2() / LAYER as f32,
            });
            self.new.push(patch);
        }
        let end = self.shelves.last().map_or(0, |it| it.top + it.high);
        debug!("the sheet of the facades is used up to {end} of {}", SHEET.y);
        spots
    }
}

/// Whether the far houses show their pictures. Without them their sides are white: this only measures
/// what the pictures cost a graphics chip.
#[derive(Resource, Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct ShowsFacades(pub(crate) bool);

impl Default for ShowsFacades {
    fn default() -> Self {
        Self(true)
    }
}

fn follow_the_switch(
    shows: Res<ShowsFacades>,
    paint: Res<TownPaint>,
    mut paints: ResMut<Assets<Finished>>,
) {
    if let Some(mut paint) = paints.get_mut(&paint.0) {
        paint.extension.show.shade.y = if shows.0 { 0.0 } else { 1.0 };
    }
}

/// Makes the sheet, and lets the material of the town show it.
fn make_the_sheet(
    mut facades: ResMut<Facades>,
    mut images: ResMut<Assets<Image>>,
    paint: Res<TownPaint>,
    mut paints: ResMut<Assets<Finished>>,
) {
    let size = Extent3d { width: LAYER, height: LAYER, depth_or_array_layers: LAYERS };
    let mut sheet = Image::new_uninit(
        size,
        TextureDimension::D2,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::RENDER_WORLD,
    );
    sheet.texture_descriptor.mip_level_count = COPIES;
    sheet.sampler = ImageSampler::linear();
    let sheet = images.add(sheet);
    if let Some(mut paint) = paints.get_mut(&paint.0) {
        paint.extension.facades = Some(sheet.clone());
    }
    facades.sheet = Some(sheet);
}

/// The new pictures, next to the graphics chip.
#[derive(Resource, Default)]
struct Arrived {
    sheet: Option<AssetId<Image>>,
    patches: Vec<Patch>,
}

fn carry(mut main: ResMut<MainWorld>, mut arrived: ResMut<Arrived>) {
    let Some(mut facades) = main.get_resource_mut::<Facades>() else { return };
    if !facades.new.is_empty() {
        arrived.sheet = facades.sheet.as_ref().map(Handle::id);
        arrived.patches.append(&mut facades.new);
    }
}

/// Puts new pictures on the sheet. A new sheet each time would send all of it again.
fn put(mut arrived: ResMut<Arrived>, images: Res<RenderAssets<GpuImage>>, queue: Res<RenderQueue>) {
    if arrived.patches.is_empty() {
        return;
    }
    let Some(sheet) = arrived.sheet.and_then(|sheet| images.get(sheet)) else { return };
    for patch in arrived.patches.drain(..) {
        for (copy, texels) in (0..).zip(&patch.copies) {
            let place = UVec2::new(patch.at.x, patch.at.y % LAYER);
            let (at, size) = (place >> copy, patch.size >> copy);
            queue.write_texture(
                TexelCopyTextureInfo {
                    texture: &sheet.texture,
                    mip_level: copy,
                    origin: Origin3d { x: at.x, y: at.y, z: patch.at.y / LAYER },
                    aspect: TextureAspect::All,
                },
                texels,
                TexelCopyBufferLayout {
                    offset: 0,
                    bytes_per_row: Some(size.x * 4),
                    rows_per_image: None,
                },
                Extent3d { width: size.x, height: size.y, depth_or_array_layers: 1 },
            );
        }
    }
}

pub(super) fn add_to(app: &mut App) {
    app.init_resource::<Facades>().init_resource::<ShowsFacades>();
    app.add_systems(Update, follow_the_switch.run_if(resource_changed::<ShowsFacades>));
    app.add_systems(Startup, make_the_sheet.run_if(resource_exists::<Assets<Image>>));
    let Some(render) = app.get_sub_app_mut(RenderApp) else { return };
    render
        .init_resource::<Arrived>()
        .add_systems(ExtractSchedule, carry)
        .add_systems(Render, put.in_set(RenderSystems::PrepareResources));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn no_two_pictures_share_a_place() {
        let mut facades = Facades::default();
        let sizes = [(120, 48), (96, 40), (120, 136), (2_000, 40), (96, 48)].map(UVec2::from);
        let places = sizes.map(|size| {
            let min = facades.room(size).unwrap();
            URect { min, max: min + size }
        });
        for (number, one) in places.iter().enumerate() {
            assert!(places[number + 1..].iter().all(|other| one.intersect(*other).is_empty()));
        }
    }

    #[test]
    fn a_full_sheet_leaves_the_next_look_plain() {
        let mut facades = Facades::default();
        for layer in 0..LAYERS {
            assert_eq!(facades.room(UVec2::splat(LAYER)), Some(UVec2::new(0, layer * LAYER)));
        }
        assert!(facades.room(UVec2::splat(8)).is_none());
    }

    #[test]
    fn no_picture_lies_on_two_layers() {
        let mut facades = Facades::default();
        for high in [1_500, 1_000, 900] {
            let at = facades.room(UVec2::new(LAYER, high)).unwrap();
            assert!(at.y % LAYER + high <= LAYER, "{high} at {at}");
        }
    }

    #[test]
    fn the_edge_of_a_picture_goes_on() {
        let red = Vec4::new(1.0, 0.0, 0.0, 0.0);
        let picture =
            Picture { size: UVec2::new(5, 3), texels: vec![red; 15], near: vec![0.0; 15] };
        let patch = Patch::new(&picture);
        assert_eq!(patch.size, UVec2::new(16, 16));
        assert_eq!(patch.copies.len(), COPIES as usize);
        assert!(
            patch.copies.iter().flatten().zip([255, 0, 0, 0].iter().cycle()).all(|(a, b)| a == b)
        );
    }
}
