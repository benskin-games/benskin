use super::*;
use crate::ground::stretches;

#[test]
fn plants_ask_for_the_height_that_the_camera_sees() {
    let (map, relief) = (street::map(), street::relief());
    let pieces: Vec<_> = stretches(&map).into_iter().flat_map(|it| it.pieces).collect();
    for piece in pieces.iter().step_by(37) {
        let area = piece.area();
        let seen = SeenGround::within(&relief, &pieces, &area);
        let mut asked = 0;
        for (mesh, range) in ground_mesh::piece_meshes(&relief.within(&area), *piece) {
            if range.start_margin.start > 0.0 {
                continue;
            }
            for Triangle3d { vertices: [a, b, c] } in mesh.triangles().unwrap() {
                let middle = (a + b + c) / 3.0;
                // The skirt hangs straight down.
                if (b - a).cross(c - a).y.abs() < 1e-3 {
                    continue;
                }
                let height = seen.height(piece.middle.0 + middle.x, piece.middle.1 + middle.z);
                assert!((height - middle.y).abs() < 0.002, "{piece:?} at {middle}: {height}");
                asked += 1;
            }
        }
        assert!(asked > 0);
    }
}
