use super::*;

const WHITE: [f32; 4] = [1.0; 4];
const ALL_EDGES: Spare = Spare::Edges { thin: 0.0, under: f32::MAX };
const BLACK: [f32; 4] = [0.0, 0.0, 0.0, 1.0];

fn wall_with_a_roof_of_sheets() -> Soup {
    let mut house = Soup::boxed(Vec3::Y, Vec3::new(4.0, 2.0, 4.0), WHITE);
    for sheet in 0..8u8 {
        // As in the models, one lies a little higher than the next.
        let up = 2.1 + 0.01 * f32::from(sheet % 2);
        let at = Vec3::new(f32::from(sheet) * 0.5 - 1.75, up, 0.0);
        let color = if sheet % 2 == 0 { WHITE } else { BLACK };
        house.add(
            &Soup::boxed(Vec3::ZERO, Vec3::new(0.5, 0.2, 5.0), color),
            Transform::from_translation(at),
        );
    }
    house
}

#[test]
fn a_box_looks_outwards() {
    for triangle in Soup::boxed(Vec3::ONE, Vec3::new(1.0, 2.0, 3.0), WHITE).0 {
        assert!(triangle.cross().normalize().distance(triangle.normals[0]) < 1e-5);
        let middle = triangle.corners.iter().sum::<Vec3>() / 3.0;
        assert!((middle - Vec3::ONE).dot(triangle.normals[0]) > 0.0);
    }
}

#[test]
fn from_far_the_sheets_of_a_roof_are_one_board_of_their_mean_colour() {
    let house = wall_with_a_roof_of_sheets();
    assert_eq!(house.parts().len(), 9);
    let far = house.simpler(20, ALL_EDGES);
    assert_eq!(far.len(), 20, "two boxes without their undersides");
    let roof = far.0.iter().find(|it| it.color != WHITE).map(|it| it.color);
    assert!(roof.is_some_and(|roof| (roof[0] - 0.5).abs() < 1e-3), "{roof:?}");
    let top =
        |soup: &Soup| soup.0.iter().flat_map(|it| it.corners).fold(0.0, |top, it| it.y.max(top));
    assert!((0.0..0.05).contains(&(top(&house) - top(&far))), "it lies under the sheets");
}

#[test]
fn a_simpler_look_never_has_more_triangles_than_allowed() {
    let house = wall_with_a_roof_of_sheets();
    for most in [0, 11, 12, 30, 108, 500] {
        for spare in [Spare::Small, ALL_EDGES, Spare::Curves] {
            assert!(house.simpler(most, spare).len() <= most);
        }
    }
    assert_eq!(house.simpler(house.len(), Spare::Small).len(), house.len());
}

#[test]
fn a_thin_board_keeps_its_two_large_sides_and_a_thin_post_keeps_its_sides() {
    let thin = Spare::Edges { thin: 0.2, under: 0.0 };
    let board = Soup::boxed(Vec3::Y, Vec3::new(2.0, 1.0, 0.1), WHITE).simpler(12, thin);
    assert_eq!(board.len(), 4);
    assert!(board.0.iter().all(|it| it.normals[0].z.abs() > 0.99));
    let post = Soup::boxed(Vec3::Y, Vec3::new(0.1, 2.0, 0.1), WHITE).simpler(12, thin);
    assert_eq!(post.len(), 8);
    assert!(post.0.iter().all(|it| it.normals[0].y.abs() < 0.01));
}

#[test]
fn a_round_post_becomes_a_square_one_when_it_has_too_many_triangles() {
    let post = Soup::read(&Cylinder::new(0.1, 6.0).mesh().resolution(12).build(), |_| WHITE);
    let far = post.unwrap().simpler(12, Spare::Edges { thin: 0.25, under: f32::MAX });
    assert!((8..=12).contains(&far.len()), "{}", far.len());
    let top = far.0.iter().flat_map(|it| it.corners).fold(0.0, |top: f32, it| top.max(it.y));
    assert!((top - 3.0).abs() < 1e-3);
}

#[test]
fn a_round_crown_becomes_as_large_with_at_most_twelve_triangles() {
    let ball = Sphere::new(2.0).mesh().ico(2).unwrap();
    let round = Soup::read(&ball, |_| WHITE).unwrap();
    let far = round.simpler(12, Spare::Curves);
    assert!((8..=12).contains(&far.len()), "{}", far.len());
    for triangle in &far.0 {
        assert!(triangle.corners.iter().all(|it| (it.length() - 2.0).abs() < 1e-3));
        let middle = triangle.corners.iter().sum::<Vec3>() / 3.0;
        assert!(middle.dot(triangle.normals[0]) > 0.0, "it looks outwards");
    }
}

#[test]
fn a_mesh_keeps_every_triangle_and_shares_its_corners() {
    let mesh = wall_with_a_roof_of_sheets().mesh();
    assert_eq!(mesh.indices().map(Indices::len), Some(9 * 36));
    assert_eq!(mesh.count_vertices(), 9 * 24);
}

#[test]
fn cloth_shines_most_right_above_its_bulb() {
    let green = [0.1, 0.5, 0.1, 1.0];
    let mut parasol = Soup::boxed(Vec3::Y * 2.2, Vec3::new(2.4, 0.1, 2.4), green);
    parasol.add(&Soup::boxed(Vec3::Y * 0.85, Vec3::new(0.1, 1.7, 0.1), green), Transform::IDENTITY);
    let bulb = Vec3::new(0.9, 1.7, 0.9);
    let mesh = parasol.shining(bulb, 1.8);
    assert_eq!(mesh.indices().unwrap().len(), 36, "the pole shines too");
    let Some(VertexAttributeValues::Float32x4(colors)) = mesh.attribute(Mesh::ATTRIBUTE_COLOR)
    else {
        unreachable!()
    };
    let corners = mesh.attribute(Mesh::ATTRIBUTE_POSITION).unwrap().as_float3().unwrap();
    let mut seen: Vec<_> =
        corners.iter().map(|&at| Vec3::from(at).distance(bulb)).zip(colors).collect();
    seen.sort_by(|one, other| one.0.total_cmp(&other.0));
    let (nearest, farthest) = (seen[0].1, seen[seen.len() - 1].1);
    assert!(nearest[1] > 3.0 * farthest[1], "{nearest:?} and {farthest:?}");
    assert!(nearest[1] > nearest[0], "it keeps its colour");
}

#[test]
fn a_house_has_its_rust_at_the_same_places_from_near_and_far() {
    let house = wall_with_a_roof_of_sheets();
    let turned = Transform::from_xyz(130.0, 7.0, -65.0).with_rotation(Quat::from_rotation_y(0.7));
    let mut far = Soup::default();
    far.stand(&house, turned);
    let places = |soup: &Soup| match soup.mesh().attribute(PLACE) {
        Some(VertexAttributeValues::Float32x2(places)) => {
            places.iter().map(|&it| Vec2::from(it)).collect::<Vec<_>>()
        }
        _ => Vec::new(),
    };
    let (near, far) = (places(&house), places(&far));
    assert!(!near.is_empty() && near.len() == far.len());
    for (one, other) in near.iter().zip(&far) {
        assert!(one.distance(*other) < 0.001, "{one} and {other}");
    }
}

#[test]
fn only_the_parts_in_the_paint_of_the_iron_rust() {
    let of = |model, [red, green, blue]: [u8; 3]| {
        let color = Color::srgb_u8(red, green, blue).to_linear().to_f32_array();
        let paints = crate::town_look::iron_of(model);
        Soup::boxed(Vec3::ZERO, Vec3::ONE, color).of_iron(paints).0[0].stuff
    };
    // The red of a mixer in the light and in the shade, then its tyres.
    assert_eq!(of("prop-site-mixer", [0xd5, 0x3b, 0x2f]), Stuff::Iron);
    assert_eq!(of("prop-site-mixer-light", [0xaa, 0x2e, 0x25]), Stuff::Iron);
    assert_ne!(of("prop-site-mixer", [0x27, 0x24, 0x23]), Stuff::Iron);
    // The black iron of a grill, then the fish on it.
    assert_eq!(of("prop-grill", [0x21, 0x1e, 0x1d]), Stuff::Iron);
    assert_ne!(of("prop-grill", [0x94, 0x4c, 0x2d]), Stuff::Iron);
    // The boards of a scaffold.
    assert_ne!(of("prop-site-scaffold", [0xbd, 0x83, 0x59]), Stuff::Iron);
}

#[test]
fn a_house_keeps_its_walls_rather_than_the_floor_under_them() {
    let mut house = Soup::boxed(Vec3::Y * -0.85, Vec3::new(7.0, 2.3, 6.0), WHITE);
    let walls = Soup::boxed(Vec3::Y * 1.75, Vec3::new(6.8, 2.9, 5.8), WHITE);
    house.add(&walls, Transform::IDENTITY);
    let far = house.simpler(12, Spare::Edges { thin: 0.25, under: f32::MAX });
    let heights = || far.0.iter().flat_map(|it| it.corners).map(|corner| corner.y);
    assert_eq!(heights().fold(f32::MIN, f32::max), 3.2, "the walls are gone");
    assert_eq!(heights().fold(f32::MAX, f32::min), 0.0, "the walls float");
}
