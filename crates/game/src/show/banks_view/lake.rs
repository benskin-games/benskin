//! A lake from far: its shore with few triangles, and wide water.

use benskin_sim::{
    map::Area,
    water::{LEVEL, Waters},
};
use bevy::prelude::*;

use super::sheet::{Sheet, earth, rows, water};

/// Side of a piece of the shore, in metres: half a square of the ground.
const PIECE: f32 = 10.0;
/// The ground is level so far inland from the shore, and the bed is level so far out, in metres.
const INLAND: f32 = -5.0;
const DEEP: f32 = 11.0;

/// A place, how far out from the shore it is, and how high the ground is.
#[derive(Clone, Copy)]
struct Place {
    at: Vec2,
    out: f32,
    height: f32,
}

impl Place {
    fn at(waters: &Waters, at: Vec2) -> Self {
        let out = waters.out_on_the_lake(at.x, at.y);
        Self { at, out, height: waters.bed(at.x, at.y) }
    }

    /// Where the shore is on the way to another place.
    fn shore(self, other: Self) -> Self {
        let share = self.out / (self.out - other.out);
        Self { at: self.at.lerp(other.at, share), out: 0.0, height: LEVEL }
    }
}

fn corners(area: &Area) -> [Vec2; 4] {
    let (low, high) = (Vec2::from(area.low), Vec2::from(area.high));
    [low, Vec2::new(low.x, high.y), high, Vec2::new(high.x, low.y)]
}

/// The four pieces of a square of the ground.
fn pieces(square: &Area) -> impl Iterator<Item = Area> {
    let (x, z) = square.middle();
    let half = PIECE / 2.0;
    [(-half, -half), (half, -half), (-half, half), (half, half)]
        .into_iter()
        .map(move |(dx, dz)| Area::around((x + dx, z + dz), (half, half)))
}

/// Whether some of the lake or of its bank is in this square.
pub(super) fn is_lake(waters: &Waters, square: &Area) -> bool {
    let is_bank = |at: &Vec2| waters.out_on_the_lake(at.x, at.y) > INLAND;
    !waters.lake_shores().is_empty()
        && pieces(square).any(|piece| corners(&piece).iter().any(is_bank))
}

/// The part of a convex piece on one side of the shore.
fn part(corners: &[Place], is_wet: bool) -> Vec<Place> {
    let is_here = |it: &Place| (it.out > 0.0) == is_wet;
    let mut part = Vec::new();
    for (one, next) in corners.iter().zip(corners.iter().cycle().skip(1)) {
        if is_here(one) {
            part.push(*one);
        }
        if is_here(one) != is_here(next) {
            part.push(one.shore(*next));
        }
    }
    part
}

/// The lake in these squares, which follow each other row by row.
pub(super) fn lake(waters: &Waters, squares: &[Area], sheets: &mut (Sheet, Sheet)) {
    let is_deep = |square: &&Area| {
        let mut all = pieces(square).flat_map(|piece| corners(&piece));
        all.all(|at| waters.out_on_the_lake(at.x, at.y) > DEEP)
    };
    let (deep, shore): (Vec<&Area>, Vec<&Area>) = squares.iter().partition(is_deep);
    let mut wet = |places: Vec<Place>| {
        sheets.1.add(
            places
                .into_iter()
                .map(|it| water(waters, None, Vec3::new(it.at.x, LEVEL, it.at.y), it.height)),
        );
    };
    for row in rows(deep.into_iter().copied()) {
        wet(corners(&row).map(|at| Place::at(waters, at)).to_vec());
    }
    for piece in shore.into_iter().flat_map(pieces) {
        let [one, two, three, four] = corners(&piece).map(|at| Place::at(waters, at));
        // The shore crosses a triangle once at most.
        for triangle in [[one, two, three], [one, three, four]] {
            wet(part(&triangle, true));
            let dry = part(&triangle, false);
            sheets.0.add(
                dry.into_iter().map(|it| earth(Vec3::new(it.at.x, it.height, it.at.y), Vec3::Y)),
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use benskin_sim::{map::Map, region::Region};

    use super::*;

    /// The size of a sheet from above, in square metres.
    fn size(sheet: &Sheet) -> f32 {
        let triangle = |it: &[u32; 3]| {
            let [one, two, three] = it.map(|corner| sheet.corners[corner as usize].xz());
            (three - one).perp_dot(two - one) / 2.0
        };
        sheet.triangles.iter().map(triangle).sum()
    }

    /// `still_water.wesl` takes a smaller share for the water of a river: `is_lake`.
    #[test]
    fn all_water_of_a_lake_tells_its_shader_that_it_is_a_lake() {
        let waters = Map::of(Region::LakeTown, 1).waters;
        let squares: Vec<Area> =
            waters.squares().iter().filter(|it| is_lake(&waters, it)).copied().collect();
        let mut sheets = default();
        lake(&waters, &squares, &mut sheets);
        assert!(sheets.1.places.iter().all(|it| it.z > 8.0));
    }

    #[test]
    fn far_ground_and_far_water_cover_each_square_once() {
        let waters = Map::of(Region::LakeTown, 1).waters;
        let squares: Vec<Area> =
            waters.squares().iter().filter(|it| is_lake(&waters, it)).copied().collect();
        assert!(squares.len() > 500, "{}", squares.len());
        let mut sheets = default();
        lake(&waters, &squares, &mut sheets);
        let whole = squares.len() as f32 * 400.0;
        let covered = size(&sheets.0) + size(&sheets.1);
        assert!((covered / whole - 1.0).abs() < 1e-3, "{covered} of {whole} square metres");
        let all = sheets.0.triangles.len() + sheets.1.triangles.len();
        assert!(all < 8 * squares.len(), "{all} triangles");
    }
}
