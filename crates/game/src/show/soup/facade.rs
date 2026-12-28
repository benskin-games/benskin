//! Pictures of a whole model from each side. Its far look wears them: a few flat faces then show each
//! window, door and sheet that the model shows up close, and nothing changes when the player comes.

use bevy::{mesh::VertexAttributeValues, prelude::*};

use super::{DARKEST, Soup, Triangle};
use crate::{finish::Stuff, town_view::texel, work};

/// So many texels show one metre of a model.
const TEXELS: f32 = 16.0;
/// No side of a picture has more texels than this. A larger model gets fewer for each metre.
const MOST: f32 = 224.0;
/// The picture from above has this share of them along each side: a rider sees a roof at a low angle.
const OF_A_ROOF: f32 = 0.5;
/// Each texel is the mean of so many places along each side.
const FINE: u32 = 2;
/// The sides of a model that a rider sees: to the east, to the west, to the south, to the north, and
/// from above.
pub(crate) const SIDES: usize = 5;
const FROM_ABOVE: usize = 4;
/// A face so far below what the picture from above shows keeps its plain colour, in metres: a floor does
/// not wear the roof over it.
const BEHIND: f32 = 0.5;
/// A face that looks down more than this has no picture: 1 is straight down.
const DOWN: f32 = 0.5;

/// One side of a model.
pub(crate) struct Picture {
    pub(crate) size: UVec2,
    /// Row by row from the top: linear red, green and blue, then how much of it is glass.
    pub(crate) texels: Vec<Vec4>,
    /// How near to the eye each texel is, in metres, or minus infinity in a gap.
    pub(crate) near: Vec<f32>,
}

impl Picture {
    /// How near the model is at this place, from 0 to 1.
    fn near_at(&self, place: Vec2) -> f32 {
        let at = (place.clamp(Vec2::ZERO, Vec2::ONE) * self.size.as_vec2()).as_uvec2();
        let at = at.min(self.size - 1);
        self.near[(at.y * self.size.x + at.x) as usize]
    }
}

/// Where a side has its picture on the common sheet, from 0 to 1. The whole part of `y` is the layer.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Spot {
    pub(crate) start: Vec2,
    pub(crate) size: Vec2,
}

/// All sides of a model, and the box around it.
pub(crate) struct Sides {
    pub(crate) pictures: [Picture; SIDES],
    low: Vec3,
    high: Vec3,
}

/// Something whose sides the game can paint.
trait Shown {
    fn count(&self) -> usize;
    /// The corners of one of its triangles.
    fn corners(&self, triangle: usize) -> [Vec3; 3];
    /// The colour of a triangle where its corners have these shares, linear, then how much is glass.
    fn color(&self, triangle: usize, shares: Vec3) -> Vec4;
}

/// A model with a picture of its own.
struct Textured<'a> {
    corners: &'a [[f32; 3]],
    places: &'a [[f32; 2]],
    order: Vec<usize>,
    picture: &'a Image,
    /// What each corner makes of the picture. Empty when it leaves it alone.
    tints: &'a [[f32; 4]],
}

impl Shown for Textured<'_> {
    fn count(&self) -> usize {
        self.order.len() / 3
    }

    fn corners(&self, triangle: usize) -> [Vec3; 3] {
        [0, 1, 2].map(|it| self.corners[self.order[3 * triangle + it]].into())
    }

    fn color(&self, triangle: usize, shares: Vec3) -> Vec4 {
        let [a, b, c] = [0, 1, 2].map(|it| Vec2::from(self.places[self.order[3 * triangle + it]]));
        let place = a * shares.x + b * shares.y + c * shares.z;
        let tint = |corner: usize| {
            let tint = self.tints.get(self.order[3 * triangle + corner]);
            tint.map_or(Vec4::ONE, |it| Vec4::from(*it))
        };
        let tint = tint(0) * shares.x + tint(1) * shares.y + tint(2) * shares.z;
        (tint * Vec4::from(texel(self.picture, place.rem_euclid(Vec2::ONE)))).with_w(0.0)
    }
}

impl Shown for Soup {
    fn count(&self) -> usize {
        self.0.len()
    }

    fn corners(&self, triangle: usize) -> [Vec3; 3] {
        self.0[triangle].corners
    }

    fn color(&self, triangle: usize, shares: Vec3) -> Vec4 {
        let it = &self.0[triangle];
        let shade = 1.0 - DARKEST * (1.0 - shares.dot(Vec3::from(it.light)));
        let [red, green, blue, _] = it.color;
        if let Some(pane) = it.pane {
            let [a, b, c] = it.corners;
            let at = a * shares.x + b * shares.y + c * shares.z;
            let (color, glass) = pane.color(at, Vec3::new(red, green, blue));
            return (color * shade).extend(glass);
        }
        let is_glass = if it.stuff == Stuff::Glass { 1.0 } else { 0.0 };
        (Vec3::new(red, green, blue) * shade).extend(is_glass)
    }
}

/// Which side of the model a face with this normal belongs to.
fn side_of(normal: Vec3) -> Option<usize> {
    let size = normal.abs();
    if normal.y < -DOWN || normal == Vec3::ZERO {
        None
    } else if normal.y > size.x.max(size.z) {
        Some(FROM_ABOVE)
    } else if size.x > size.z {
        Some(usize::from(normal.x < 0.0))
    } else {
        Some(2 + usize::from(normal.z < 0.0))
    }
}

/// A place as somebody sees it who looks at this side: to the right, down, and towards the eye.
fn seen_from(side: usize, at: Vec3) -> Vec3 {
    match side {
        0 => Vec3::new(at.z, -at.y, at.x),
        1 => Vec3::new(at.z, -at.y, -at.x),
        2 => Vec3::new(at.x, -at.y, at.z),
        3 => Vec3::new(at.x, -at.y, -at.z),
        _ => Vec3::new(at.x, at.z, at.y),
    }
}

/// The smallest and the largest corner of the box, as this side sees it.
fn frame(side: usize, low: Vec3, high: Vec3) -> (Vec2, Vec2) {
    let [one, other] = [low, high].map(|it| seen_from(side, it).xy());
    (one.min(other), (one - other).abs().max(Vec2::splat(0.01)))
}

/// What each side of this model looks like, with pauses. Nothing for an empty one.
async fn sides_of(model: &(impl Shown + Sync)) -> Option<Sides> {
    let corners = || (0..model.count()).flat_map(|it| model.corners(it));
    let (low, high) = (corners().reduce(Vec3::min)?, corners().reduce(Vec3::max)?);
    let mut pictures = Vec::with_capacity(SIDES);
    for side in 0..SIDES {
        pictures.push(picture(model, side, frame(side, low, high)).await);
    }
    Some(Sides { pictures: pictures.try_into().ok()?, low, high })
}

async fn picture(model: &(impl Shown + Sync), side: usize, (start, wide): (Vec2, Vec2)) -> Picture {
    let share = if side == FROM_ABOVE { OF_A_ROOF } else { 1.0 };
    let texels = share * TEXELS.min(MOST / wide.max_element());
    let size = (wide * texels).ceil().as_uvec2().max(UVec2::splat(2));
    let fine = size * FINE;
    let scale = fine.as_vec2() / wide;
    let mut nearest = vec![(f32::NEG_INFINITY, Vec4::ZERO); fine.element_product() as usize];
    for number in 0..model.count() {
        if number.is_multiple_of(256) {
            work::pause().await;
        }
        let corners = model.corners(number).map(|corner| {
            let seen = seen_from(side, corner);
            ((seen.xy() - start) * scale).extend(seen.z)
        });
        paint(corners, |shares| model.color(number, shares), fine, &mut nearest);
    }
    work::pause().await;
    let near = (0..size.element_product()).map(|at| {
        let (x, y) = (FINE * (at % size.x), FINE * (at / size.x));
        nearest[(y * fine.x + x) as usize].0
    });
    Picture { size, near: near.collect(), texels: with_all_filled(size, &nearest) }
}

/// The sides of a model with a picture of its own, when that is in RAM.
pub(crate) async fn textured_sides(model: &Mesh, picture: &Image) -> Option<Sides> {
    // A packed picture cannot be read, and one texel is what stands in for a file on its way.
    if picture.get_color_at(0, 0).is_err() || picture.size().max_element() < 2 {
        return None;
    }
    let corners = model.attribute(Mesh::ATTRIBUTE_POSITION)?.as_float3()?;
    let Some(VertexAttributeValues::Float32x2(places)) = model.attribute(Mesh::ATTRIBUTE_UV_0)
    else {
        return None;
    };
    let tints: &[[f32; 4]] = match model.attribute(Mesh::ATTRIBUTE_COLOR) {
        Some(VertexAttributeValues::Float32x4(tints)) => tints,
        _ => &[],
    };
    let order = model.indices()?.iter().collect();
    sides_of(&Textured { corners, places, order, picture, tints }).await
}

impl Soup {
    /// What each side of this model looks like, with pauses. Nothing for an empty one.
    pub(crate) async fn sides(&self) -> Option<Sides> {
        sides_of(self).await
    }

    /// Lets each face show its part of the picture of its side. A side without a spot stays plain.
    pub(crate) fn wear(&mut self, sides: &Sides, spots: &[Option<Spot>; SIDES]) {
        for triangle in &mut self.0 {
            let side = side_of(triangle.cross().normalize_or_zero());
            triangle.face = side.and_then(|side| {
                let spot = spots[side]?;
                let (start, wide) = frame(side, sides.low, sides.high);
                let [a, b, c] = triangle.corners;
                let middle = (a + b + c) / 3.0;
                let is_behind = |at: &Vec3| {
                    let seen = seen_from(side, at.lerp(middle, 0.3));
                    let place = (seen.xy() - start) / wide;
                    sides.pictures[side].near_at(place) > seen.z + BEHIND
                };
                let hidden = [a, b, c, middle].iter().filter(|it| is_behind(it)).count();
                if side == FROM_ABOVE && hidden > 2 {
                    return None;
                }
                Some(triangle.corners.map(|corner| {
                    let place = (seen_from(side, corner).xy() - start) / wide;
                    spot.start + place.clamp(Vec2::ZERO, Vec2::ONE) * spot.size
                }))
            });
            if triangle.face.is_some() {
                // The picture has the colours and the light, and the windows too.
                (triangle.color, triangle.light) = ([1.0; 4], [1.0; 3]);
                if triangle.pane.take().is_some() {
                    triangle.stuff = Stuff::Plain;
                }
            }
        }
    }

    /// The same shape in another coat. `before` and `after` are the plain boxes of the old coat and of
    /// the new one, with the same triangles.
    pub(crate) fn in_a_coat(&self, before: &Self, after: &Self) -> Self {
        let coats = before.0.iter().zip(&after.0);
        let triangles = self.0.iter().zip(coats).map(|(it, (old, new))| {
            let tint = std::array::from_fn(|at| new.color[at] / old.color[at].max(0.02));
            Triangle { color: if it.face.is_some() { tint } else { new.color }, ..*it }
        });
        Self(triangles.collect())
    }
}

/// Paints a triangle wherever nothing nearer is. `corners` has the place on the picture, then how near.
fn paint(
    corners: [Vec3; 3],
    color: impl Fn(Vec3) -> Vec4,
    size: UVec2,
    nearest: &mut [(f32, Vec4)],
) {
    let [a, b, c] = corners;
    let area = (b - a).xy().perp_dot((c - a).xy());
    if area.abs() < 1e-6 {
        return;
    }
    let low = a.min(b).min(c).xy().max(Vec2::ZERO).as_uvec2();
    let high = a.max(b).max(c).xy().max(Vec2::ZERO).ceil().as_uvec2().min(size);
    for y in low.y..high.y {
        for x in low.x..high.x {
            let at = Vec2::new(x as f32 + 0.5, y as f32 + 0.5);
            let one = (at - a.xy()).perp_dot((c - a).xy()) / area;
            let other = (b - a).xy().perp_dot(at - a.xy()) / area;
            let shares = Vec3::new(1.0 - one - other, one, other);
            let near = shares.dot(Vec3::new(a.z, b.z, c.z));
            let place = &mut nearest[(y * size.x + x) as usize];
            if shares.min_element() >= 0.0 && near > place.0 {
                *place = (near, color(shares));
            }
        }
    }
}

/// The means of the fine places. Where the model has a gap, the nearest colour in the row goes on, and
/// an empty row looks like the one before it.
fn with_all_filled(size: UVec2, fine: &[(f32, Vec4)]) -> Vec<Vec4> {
    let texel = |x: u32, y: u32| {
        let places = (0..FINE).flat_map(|down| (0..FINE).map(move |right| (right, down)));
        let there = places
            .map(|(right, down)| (y * FINE + down) * size.x * FINE + x * FINE + right)
            .map(|at| fine[at as usize])
            .filter(|(near, _)| near.is_finite());
        let (sum, count) = there.fold((Vec4::ZERO, 0.0), |(sum, n), it| (sum + it.1, n + 1.0));
        (count > 0.0).then(|| sum / count)
    };
    let mut rows: Vec<Option<Vec<Vec4>>> = Vec::with_capacity(size.y as usize);
    for y in 0..size.y {
        let mut row: Vec<Option<Vec4>> = (0..size.x).map(|x| texel(x, y)).collect();
        for at in 1..row.len() {
            row[at] = row[at].or(row[at - 1]);
        }
        for at in (1..row.len()).rev() {
            row[at - 1] = row[at - 1].or(row[at]);
        }
        rows.push(row.into_iter().collect());
    }
    for at in 1..rows.len() {
        if rows[at].is_none() {
            rows[at] = rows[at - 1].clone();
        }
    }
    for at in (1..rows.len()).rev() {
        if rows[at - 1].is_none() {
            rows[at - 1] = rows[at].clone();
        }
    }
    let empty = || vec![Vec4::ZERO; size.x as usize];
    rows.into_iter().flat_map(|row| row.unwrap_or_else(empty)).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    const WALL: [f32; 4] = [0.5, 0.5, 0.5, 1.0];
    const DOOR: [f32; 4] = [0.8, 0.1, 0.1, 1.0];

    /// A house with a red door in the middle of its south side.
    fn house() -> Soup {
        let mut house = Soup::boxed(Vec3::Y * 1.5, Vec3::new(6.0, 3.0, 4.0), WALL);
        let door = Soup::boxed(Vec3::new(0.0, 1.0, 2.0), Vec3::new(1.0, 2.0, 0.1), DOOR);
        house.add(&door, Transform::IDENTITY);
        house
    }

    #[test]
    fn the_door_does_not_show_through_the_house() {
        let sides = work::now(house().sides()).unwrap();
        let reddest = |side: usize| {
            let texels = sides.pictures[side].texels.iter();
            texels.map(|it| it.x - it.y).fold(0.0, f32::max)
        };
        assert!(reddest(2) > 0.6, "{}", reddest(2));
        assert!(reddest(3) < 0.01, "{}", reddest(3));
    }

    #[test]
    fn a_far_face_shows_the_door_where_the_door_is() {
        let house = house();
        let sides = work::now(house.sides()).unwrap();
        let mut far = Soup::boxed(Vec3::Y * 1.5, Vec3::new(6.0, 3.0, 4.0), WALL);
        let whole = Spot { start: Vec2::ZERO, size: Vec2::ONE };
        far.wear(&sides, &[Some(whole); SIDES]);
        let picture = &sides.pictures[2];
        for triangle in &far.0 {
            if triangle.normals[0] != Vec3::Z {
                continue;
            }
            // The middle of the foot of the wall.
            let face = triangle.face.unwrap();
            let foot = triangle.corners.iter().zip(face).filter(|(corner, _)| corner.y < 0.1);
            for (corner, place) in foot {
                assert!(place.y > 0.99 && (place.x > 0.5) == (corner.x > 0.0), "{place}");
            }
        }
        let foot = (picture.size.y - 2) * picture.size.x + picture.size.x / 2;
        assert!(picture.texels[foot as usize].x > 0.7);
    }

    #[test]
    fn a_floor_does_not_wear_the_roof_over_it() {
        let slab = |up: f32| Soup::boxed(Vec3::Y * up, Vec3::new(4.0, 0.1, 4.0), WALL);
        let mut shed = slab(0.1);
        shed.add(&slab(3.0), Transform::IDENTITY);
        let sides = work::now(shed.sides()).unwrap();
        let whole = Spot { start: Vec2::ZERO, size: Vec2::ONE };
        shed.wear(&sides, &[Some(whole); SIDES]);
        let tops = shed.0.iter().filter(|it| it.normals[0] == Vec3::Y);
        assert!(tops.clone().count() == 4);
        assert!(tops.into_iter().all(|it| it.face.is_some() == (it.corners[0].y > 1.0)));
    }

    #[test]
    fn an_underside_stays_plain() {
        let mut far = Soup::boxed(Vec3::Y * 1.5, Vec3::splat(3.0), WALL);
        let sides = work::now(far.sides()).unwrap();
        let whole = Spot { start: Vec2::ZERO, size: Vec2::ONE };
        far.wear(&sides, &[Some(whole); SIDES]);
        assert!(far.0.iter().all(|it| it.face.is_none() == (it.normals[0] == Vec3::NEG_Y)));
    }
}
