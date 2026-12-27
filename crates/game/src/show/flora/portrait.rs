//! Pictures of the plants themselves, for a plant so far away that nobody sees how deep it is. They come
//! from the same stems and leaves as the plant up close, from several sides. So its outline and its
//! colours stay the same when the camera comes near, for four triangles.

use std::{collections::HashMap, f32::consts::PI, sync::LazyLock};

use benskin_sim::forest::TreeKind;
use bevy::{math::Rect, prelude::*};

use super::{
    Detail, forest, grown, has_portrait,
    plant::Plant,
    sheet::{CUT, Canvas, Sheet, image_of},
};
use crate::{town_look::Look, work};

/// How many pictures there are of a plant, in half a turn. From the other side, its outline is the same
/// as in a mirror. `portrait.wesl` has the same number.
pub(super) const VIEWS: usize = 6;
/// The width of the album, in texels.
const ALBUM: usize = 2048;
/// The highest and the lowest picture, in texels. A tree of this many metres or more gets the highest.
const HIGHEST: (usize, f32) = (256, 6.0);
const LOWEST: f32 = 96.0;
/// The highest one of a tree of the forest, which nobody sees alone.
const WILD: usize = 176;
/// Smaller copies of the album. The sides of each picture are a multiple of what the smallest needs.
const COPIES: u32 = 5;
const STEP: usize = 1 << (COPIES - 1);
/// Texels at each edge of a picture that stay free, so that two never mix.
const FREE: f32 = 5.0;

/// Where the pictures of a plant are, and how large the plant in them is.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Frame {
    /// The left upper corner of the first picture, and the size of each, in texels.
    corner: UVec2,
    size: UVec2,
    /// Half the width that a picture shows, and its lowest and highest place, in metres.
    pub(super) wide: f32,
    pub(super) low: f32,
    pub(super) high: f32,
}

impl Frame {
    /// The left edge of the first picture, its upper and lower edge, and its width, as shares of the album.
    pub(super) fn place(&self) -> [f32; 4] {
        let share = |at: u32, of: usize| at as f32 / of as f32;
        let high = FRAMES.high;
        [
            share(self.corner.x, ALBUM),
            share(self.corner.y, high),
            share(self.corner.y + self.size.y, high),
            share(self.size.x, ALBUM),
        ]
    }
}

/// Who sits for a portrait.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(super) enum Sitter {
    Planted(Look),
    /// A tree of the forest: its kind and its edition.
    Wild(TreeKind, u8),
}

struct Frames {
    all: HashMap<Sitter, Frame>,
    /// The height of the album, in texels.
    high: usize,
}

/// The frames never change, so what is made on another thread needs nobody to tell it.
static FRAMES: LazyLock<Frames> = LazyLock::new(Frames::find);

/// The frame of this plant, if it has pictures.
pub(crate) fn frame(look: Look) -> Option<Frame> {
    FRAMES.all.get(&Sitter::Planted(look)).copied()
}

/// The frame of a tree of the forest.
pub(super) fn frame_of_wild(kind: TreeKind, edition: u8) -> Option<Frame> {
    FRAMES.all.get(&Sitter::Wild(kind, edition)).copied()
}

/// What a picture shows of a plant.
fn plant_of(sitter: Sitter) -> Option<Plant> {
    match sitter {
        Sitter::Planted(look) => grown(look, Detail::Some),
        Sitter::Wild(kind, edition) => Some(forest::wild(kind, edition, Detail::Some)),
    }
}

impl Frames {
    fn find() -> Self {
        let planted = Look::all().filter(|look| has_portrait(*look)).map(Sitter::Planted);
        let wild = forest::editions().map(|(kind, edition)| Sitter::Wild(kind, edition));
        let mut frames: Vec<(Sitter, Frame)> = planted
            .chain(wild)
            .filter_map(|look| {
                let corners: Vec<Vec3> = plant_of(look)?.faces().into_iter().flatten().collect();
                let wide = corners.iter().map(|it| it.xz().length()).fold(0.0, f32::max);
                let low = corners.iter().map(|it| it.y).fold(f32::MAX, f32::min);
                let high = corners.iter().map(|it| it.y).fold(f32::MIN, f32::max);
                let whole = |texels: f32| (texels / STEP as f32).ceil() as usize * STEP;
                let share = ((high - low) / HIGHEST.1).min(1.0);
                // The plant leaves the edges free. A wide one gets a lower picture, so that a row holds it.
                let widest = (ALBUM / VIEWS / STEP * STEP) as f32 - 2.0 * FREE - 0.5;
                let highest = if matches!(look, Sitter::Wild(..)) { WILD } else { HIGHEST.0 };
                let tall = (highest as f32 * share).max(LOWEST) - 2.0 * FREE;
                let metre = (tall / (high - low)).min(widest / (2.0 * wide));
                let tall = whole((high - low) * metre + 2.0 * FREE);
                let across = whole(2.0 * (wide * metre + FREE));
                let frame = Frame {
                    corner: UVec2::ZERO,
                    size: UVec2::new(across as u32, tall as u32),
                    wide: across as f32 / metre / 2.0,
                    low: high + FREE / metre - tall as f32 / metre,
                    high: high + FREE / metre,
                };
                Some((look, frame))
            })
            .collect();
        // Rows of pictures, the highest first.
        frames.sort_by_key(|(_, frame)| std::cmp::Reverse((frame.size.y, frame.size.x)));
        let mut rows: Vec<(UVec2, u32)> = Vec::new();
        for (look, frame) in &mut frames {
            let long = frame.size.x * VIEWS as u32;
            assert!(long as usize <= ALBUM, "{look:?} does not fit");
            let row = rows.iter().position(|(end, _)| end.x + long <= ALBUM as u32);
            let row = row.unwrap_or_else(|| {
                let top = rows.last().map_or(0, |(end, high)| end.y + high);
                rows.push((UVec2::new(0, top), frame.size.y));
                rows.len() - 1
            });
            frame.corner = rows[row].0;
            rows[row].0.x += long;
        }
        let high = rows.last().map_or(0, |(end, high)| end.y + high) as usize;
        Self { all: frames.into_iter().collect(), high }
    }
}

/// How often the album is halved, so that a chip takes it whose pictures have this many texels along a
/// side at most.
fn halvings(largest: u32) -> u32 {
    let fits = |times: &u32| ALBUM.max(FRAMES.high) >> times <= largest as usize;
    (0..COPIES).find(fits).unwrap_or(COPIES - 1)
}

/// Paints the album with the leaves and the bark of this sheet, for a chip whose pictures have at most
/// this many texels along a side.
pub(super) fn album(sheet: &Sheet, largest: u32) -> Image {
    let smaller = halvings(largest);
    let frames: Vec<(Sitter, Frame)> =
        FRAMES.all.iter().map(|(look, frame)| (*look, *frame)).collect();
    let pictures = work::on_all_cores(&frames, |&(look, frame)| {
        let plant = plant_of(look).unwrap_or_default();
        let copies = |view| {
            let mut copies = portrait(&plant, frame, view, sheet).with_smaller_copies(COPIES);
            copies.split_off(smaller as usize)
        };
        let views: Vec<_> = (0..VIEWS).map(copies).collect();
        (frame, views)
    });
    let placed = pictures.iter().flat_map(|(frame, views)| {
        views.iter().enumerate().map(|(view, copies)| {
            let left = (frame.corner.x + frame.size.x * view as u32) as usize;
            ((left >> smaller, frame.corner.y as usize >> smaller), copies.as_slice())
        })
    });
    image_of((ALBUM >> smaller, FRAMES.high >> smaller), COPIES - smaller, placed)
}

/// What lies to the right of someone who looks at this side of a plant.
fn right_of(view: usize) -> Vec3 {
    let turn = Vec2::from_angle(view as f32 / VIEWS as f32 * PI);
    Vec3::new(turn.y, 0.0, -turn.x)
}

/// Draws the plant as someone sees it who stands far away on this side.
fn portrait(plant: &Plant, frame: Frame, view: usize, sheet: &Sheet) -> Canvas {
    // Twice as large, so that its edges get soft when it shrinks.
    let (wide, high) = (frame.size.x as usize * 2, frame.size.y as usize * 2);
    let right = right_of(view);
    let eye = right.cross(Vec3::Y);
    let metre = high as f32 / (frame.high - frame.low);
    let mut nearest = vec![f32::MIN; wide * high];
    let mut texels = vec![[0.0; 4]; wide * high];
    for face in plant.corners_of_faces() {
        let at = face.map(|it| {
            let across = (it.at.dot(right) + frame.wide) * metre;
            Vec3::new(across, (frame.high - it.at.y) * metre, it.at.dot(eye))
        });
        let area = (at[1] - at[0]).xy().perp_dot((at[2] - at[0]).xy());
        if area.abs() < 1e-3 {
            continue;
        }
        let copy = sheet.copy_for(face.map(|it| it.place), area.abs());
        let part = Rect::from_corners(at[0].xy(), at[1].xy()).union_point(at[2].xy());
        // Below nothing, it is nothing.
        let [left, top, end, under] =
            [part.min.x, part.min.y, part.max.x, part.max.y].map(|it| it as usize);
        for y in top..=under.min(high - 1) {
            for x in left..=end.min(wide - 1) {
                let here = Vec2::new(x as f32, y as f32) + 0.5;
                let share = |one: usize, two: usize| {
                    (at[one].xy() - here).perp_dot(at[two].xy() - here) / area
                };
                let shares = Vec3::new(share(1, 2), share(2, 0), share(0, 1));
                if shares.min_element() < 0.0 {
                    continue;
                }
                let depth = shares.dot(Vec3::new(at[0].z, at[1].z, at[2].z));
                let number = y * wide + x;
                if depth <= nearest[number] {
                    continue;
                }
                let mix = |part: [Vec3; 3]| Mat3::from_cols(part[0], part[1], part[2]) * shares;
                let place = mix(face.map(|it| it.place.extend(0.0))).xy();
                let [red, green, blue, full] = sheet.texel(copy, place);
                if full < CUT {
                    continue;
                }
                nearest[number] = depth;
                let color = Vec3::new(red, green, blue) * mix(face.map(|it| it.color));
                let seen = Srgba::from(LinearRgba::rgb(color.x, color.y, color.z));
                texels[number] = [seen.red, seen.green, seen.blue, 1.0];
            }
        }
    }
    Canvas { wide, high, texels }.on_its_own_colour().half()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn album_of_plants() -> &'static HashMap<Sitter, Frame> {
        &FRAMES.all
    }

    #[test]
    fn no_picture_lies_over_another_one() {
        let frames: Vec<_> = album_of_plants().iter().collect();
        println!("{} plants, {ALBUM} x {} texels", frames.len(), FRAMES.high);
        // Some phones take no larger picture.
        assert!(FRAMES.high <= 4096);
        let area = |frame: &Frame| {
            let long = UVec2::new(frame.size.x * VIEWS as u32, frame.size.y);
            URect::from_corners(frame.corner, frame.corner + long)
        };
        for (number, (look, one)) in frames.iter().enumerate() {
            assert!(area(one).max.x as usize <= ALBUM && area(one).max.y as usize <= FRAMES.high);
            for (other, two) in &frames[number + 1..] {
                assert!(area(one).intersect(area(two)).is_empty(), "{look:?} and {other:?}");
            }
        }
    }

    #[test]
    fn the_album_fits_a_chip_that_takes_small_pictures() {
        // The least that OpenGL ES 3.0 promises, and what every chip with Vulkan takes.
        for largest in [2048, 4096] {
            let side = ALBUM.max(FRAMES.high) >> halvings(largest);
            assert!(side <= largest as usize, "{side} texels, but {largest} at most");
        }
        assert_eq!(halvings(4096), 0, "a chip with Vulkan shows the pictures at their full size");
    }

    #[test]
    fn a_picture_has_the_outline_of_the_plant() {
        let sheet = Sheet::painted(512);
        for (&look, &frame) in album_of_plants() {
            let plant = plant_of(look).unwrap();
            let corners: Vec<Vec3> = plant.faces().into_iter().flatten().collect();
            let metre = (frame.high - frame.low) / frame.size.y as f32;
            for view in 0..VIEWS {
                let one = portrait(&plant, frame, view, &sheet);
                let shown = one.texels.iter().enumerate().filter(|(_, it)| it[3] >= CUT);
                let seen = shown.fold(Rect::EMPTY, |all, (number, _)| {
                    let at = Vec2::new((number % one.wide) as f32, (number / one.wide) as f32);
                    let place = Vec2::new(at.x * metre - frame.wide, frame.high - at.y * metre);
                    all.union_point(place)
                });
                let right = right_of(view);
                let own = corners
                    .iter()
                    .fold(Rect::EMPTY, |all, it| all.union_point(Vec2::new(it.dot(right), it.y)));
                // The outer corners of a leaf are empty.
                let slack = 0.16 * (frame.high - frame.low).max(2.0 * frame.wide);
                let is_alike = (seen.min - own.min).abs().max((seen.max - own.max).abs());
                assert!(is_alike.max_element() < slack, "{look:?}: {seen:?} and {own:?}");
            }
        }
    }
}
