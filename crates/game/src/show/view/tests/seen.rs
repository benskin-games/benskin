use benskin_sim::map::{Area, Hill};

use super::*;
use crate::ground::stretches;

#[test]
fn plants_ask_for_the_height_that_the_camera_sees() {
    let (map, relief) = (street::map(), street::relief());
    let pieces: Vec<_> = stretches(&map).into_iter().flat_map(|it| it.pieces).collect();
    for piece in pieces.iter().step_by(37) {
        let area = piece.area();
        let seen = SeenGround::within(&relief, &pieces, &area);
        // On a slope, a plant may stand a few millimetres off.
        let most = if relief.is_hilly(&area) { 0.01 } else { 0.002 };
        let mut asked = 0;
        for (mesh, detailed) in ground_mesh::piece_meshes(&relief.within(&area), *piece) {
            if detailed != super::super::ahead::Detailed::All {
                continue;
            }
            for Triangle3d { vertices: [a, b, c] } in mesh.triangles().unwrap() {
                let middle = (a + b + c) / 3.0;
                // The skirt hangs straight down.
                if (b - a).cross(c - a).y.abs() < 1e-3 {
                    continue;
                }
                let height = seen.height(piece.middle.0 + middle.x, piece.middle.1 + middle.z);
                assert!((height - middle.y).abs() < most, "{piece:?} at {middle}: {height}");
                asked += 1;
            }
        }
        assert!(asked > 0);
    }
}

#[test]
fn plants_in_a_yard_stand_on_the_hill_under_it() {
    let hill = Hill { middle: (-40.0, 30.0), radius: 165.0, height: 12.0 };
    let relief = street::relief().on_hills(vec![hill]);
    let area = Area::around((-60.0, 30.0), (5.0, 5.0));
    let height = SeenGround::within(&relief, &[], &area).height(-60.0, 30.0);
    assert!((height - hill.lifts(-60.0, 30.0)).abs() < 1e-4, "{height}");
}
