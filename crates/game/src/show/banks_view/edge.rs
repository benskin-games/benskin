//! The hanging edge around the banks on a hill.

use benskin_sim::relief::Relief;
use bevy::math::Vec3;

use super::sheet::Sheet;
use crate::view::{curved_borders, hang};

/// Hangs an edge under the borders of this ground where its hill curves. The street beside it follows the
/// curve, and the banks do not.
pub(super) fn hang_down(relief: &Relief, ground: &mut Sheet) {
    let lies = |at: Vec3| relief.lifted_flat(at.x, at.z);
    let borders = curved_borders(relief, &ground.corners, &ground.triangles, lies);
    let (low, hanging) = hang(&borders, &ground.corners, ground.corners.len() as u32);
    for (top, at) in low {
        let top = top as usize;
        ground.corners.push(at);
        ground.normals.push(ground.normals[top]);
        ground.marks.push(ground.marks[top]);
        ground.flows.push(ground.flows[top]);
        ground.places.push(ground.places[top]);
    }
    ground.triangles.extend(hanging);
}

#[cfg(test)]
mod tests {
    use benskin_sim::{map::Map, region::Region};
    use bevy::prelude::*;

    use super::*;
    use crate::banks_view::sheet;

    /// Seen from the street, the sky showed as a thin line under the banks of Black Ground.
    #[test]
    fn no_gap_opens_between_the_banks_on_a_hill_and_the_street() {
        let map = Map::of(Region::SlopeTown, 21);
        let relief = Relief::of(&map);
        let (mut checked, mut hidden, mut triangles) = (0, 0, (0, 0));
        for square in map.waters.squares() {
            let near = map.waters.within(&square.grown(20.0));
            let (ground, _) = sheet::near(&relief, &near, &[*square]);
            let hangs: Vec<[Vec3; 3]> = ground
                .triangles
                .iter()
                .map(|it| it.map(|corner| ground.corners[corner as usize]))
                .filter(|it| (it[1] - it[0]).cross(it[2] - it[0]).normalize().y.abs() < 0.01)
                .collect();
            triangles.0 += ground.triangles.len();
            triangles.1 += hangs.len();
            // Halfway between two corners of the flat ground, on each side of the square.
            let (low, high) = (Vec2::from(square.low), Vec2::from(square.high));
            for step in [0.25, 0.75] {
                let (x, z) = (low.x.lerp(high.x, step), low.y.lerp(high.y, step));
                for (x, z) in [(x, low.y), (x, high.y), (low.x, z), (high.x, z)] {
                    let gap = relief.lifted_flat(x, z) - relief.lifted(x, z);
                    if gap < 0.005 {
                        continue;
                    }
                    checked += 1;
                    let is_over = |it: &&[Vec3; 3]| {
                        let ends = it.map(|at| at.xz());
                        let (from, to) =
                            (ends[0].min(ends[1]).min(ends[2]), ends[0].max(ends[1]).max(ends[2]));
                        let at = Vec2::new(x, z);
                        at.cmpge(from - 0.02).all() && at.cmple(to + 0.02).all()
                    };
                    hidden += usize::from(hangs.iter().any(|it| is_over(&it)));
                }
            }
        }
        println!("{checked} gaps, {} triangles, {} of them hang", triangles.0, triangles.1);
        assert!(checked > 20, "only {checked} places to look at");
        assert_eq!(hidden, checked, "the sky shows through");
    }
}
