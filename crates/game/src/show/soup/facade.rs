//! Pictures of a whole model from each side. Its far look wears them: a few flat faces then show each
//! window, door and sheet that the model shows up close, and nothing changes when the player comes.

use bevy::prelude::*;

use super::{DARKEST, Soup, Triangle};
use crate::{finish::Stuff, work};

/// So many texels show one metre of a model.
const TEXELS: f32 = 14.0;
/// No side of a picture has more texels than this. A larger model gets fewer for each metre.
const MOST: f32 = 224.0;
/// Each texel is the mean of so many places along each side.
const FINE: u32 = 2;
/// The sides of a model that a rider sees: to the east, to the west, to the south, to the north, and
/// from above.
pub(crate) const SIDES: usize = 5;
/// A face that looks down more than this has no picture: 1 is straight down.
const DOWN: f32 = 0.5;

/// One side of a model.
pub(crate) struct Picture {
    pub(crate) size: UVec2,
    /// Row by row from the top: linear red, green and blue, then how much of it is glass.
    pub(crate) texels: Vec<Vec4>,
}

/// Where a side has its picture on the common sheet, from 0 to 1.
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

/// Which side of the model a face with this normal belongs to.
fn side_of(normal: Vec3) -> Option<usize> {
    let size = normal.abs();
    if normal.y < -DOWN || normal == Vec3::ZERO {
        None
    } else if normal.y > size.x.max(size.z) {
        Some(4)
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

impl Soup {
    /// What each side of this model looks like, with pauses. Nothing for an empty one.
    pub(crate) async fn sides(&self) -> Option<Sides> {
        let corners = || self.0.iter().flat_map(|it| it.corners);
        let (low, high) = (corners().reduce(Vec3::min)?, corners().reduce(Vec3::max)?);
        let mut pictures = Vec::with_capacity(SIDES);
        for side in 0..SIDES {
            pictures.push(self.picture(side, frame(side, low, high)).await);
        }
        Some(Sides { pictures: pictures.try_into().ok()?, low, high })
    }

    async fn picture(&self, side: usize, (start, wide): (Vec2, Vec2)) -> Picture {
        let texels = TEXELS.min(MOST / wide.max_element());
        let size = (wide * texels).ceil().as_uvec2().max(UVec2::splat(2));
        let fine = size * FINE;
        let scale = fine.as_vec2() / wide;
        let mut nearest = vec![(f32::NEG_INFINITY, Vec4::ZERO); fine.element_product() as usize];
        for (number, triangle) in self.0.iter().enumerate() {
            if number.is_multiple_of(256) {
                work::pause().await;
            }
            let corners = triangle.corners.map(|corner| {
                let seen = seen_from(side, corner);
                ((seen.xy() - start) * scale).extend(seen.z)
            });
            triangle.paint(corners, fine, &mut nearest);
        }
        work::pause().await;
        Picture { size, texels: with_all_filled(size, &nearest) }
    }

    /// Lets each face show its part of the picture of its side. A side without a spot stays plain.
    pub(crate) fn wear(&mut self, sides: &Sides, spots: &[Option<Spot>; SIDES]) {
        for triangle in &mut self.0 {
            let side = side_of(triangle.cross().normalize_or_zero());
            triangle.face = side.and_then(|side| {
                let spot = spots[side]?;
                let (start, wide) = frame(side, sides.low, sides.high);
                Some(triangle.corners.map(|corner| {
                    let place = (seen_from(side, corner).xy() - start) / wide;
                    spot.start + place.clamp(Vec2::ZERO, Vec2::ONE) * spot.size
                }))
            });
        }
    }
}

impl Triangle {
    /// Paints it wherever nothing nearer is. `corners` has the place on the picture, then how near.
    fn paint(&self, corners: [Vec3; 3], size: UVec2, nearest: &mut [(f32, Vec4)]) {
        let [a, b, c] = corners;
        let area = (b - a).xy().perp_dot((c - a).xy());
        if area.abs() < 1e-6 {
            return;
        }
        let low = a.min(b).min(c).xy().max(Vec2::ZERO).as_uvec2();
        let high = a.max(b).max(c).xy().max(Vec2::ZERO).ceil().as_uvec2().min(size);
        let [red, green, blue, _] = self.color;
        let is_glass = if self.stuff == Stuff::Glass { 1.0 } else { 0.0 };
        for y in low.y..high.y {
            for x in low.x..high.x {
                let at = Vec2::new(x as f32 + 0.5, y as f32 + 0.5);
                let one = (at - a.xy()).perp_dot((c - a).xy()) / area;
                let other = (b - a).xy().perp_dot(at - a.xy()) / area;
                let shares = Vec3::new(1.0 - one - other, one, other);
                if shares.min_element() < 0.0 {
                    continue;
                }
                let near = shares.dot(Vec3::new(a.z, b.z, c.z));
                let place = &mut nearest[(y * size.x + x) as usize];
                if near > place.0 {
                    let light = shares.dot(Vec3::from(self.light));
                    let shade = 1.0 - DARKEST * (1.0 - light);
                    *place = (near, (Vec3::new(red, green, blue) * shade).extend(is_glass));
                }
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
    fn the_door_shows_on_its_side_only() {
        let sides = work::now(house().sides()).unwrap();
        let reddest = |side: usize| {
            let texels = sides.pictures[side].texels.iter();
            texels.map(|it| it.x - it.y).fold(0.0, f32::max)
        };
        assert!(reddest(2) > 0.6, "{}", reddest(2));
        assert!(reddest(3) < 0.01 && reddest(0) < 0.01, "{} {}", reddest(3), reddest(0));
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
    fn an_underside_stays_plain() {
        let sides = work::now(house().sides()).unwrap();
        let mut far = house();
        let whole = Spot { start: Vec2::ZERO, size: Vec2::ONE };
        far.wear(&sides, &[Some(whole); SIDES]);
        assert!(far.0.iter().all(|it| it.face.is_none() == (it.normals[0] == Vec3::NEG_Y)));
    }
}
