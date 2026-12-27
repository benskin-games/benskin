//! The approved colours.

use super::*;

fn colours(mesh: &Mesh) -> &Vec<[f32; 4]> {
    let Some(VertexAttributeValues::Float32x4(colors)) = mesh.attribute(Mesh::ATTRIBUTE_COLOR)
    else {
        unreachable!()
    };
    colors
}

/// This body stands in for the player's bike when its model is missing.
#[test]
fn the_bike_is_yellow_with_red_covers() {
    let mesh = body_mesh(RIPE_PLANTAIN);
    let colors = colours(&mesh);
    for part in [RIPE_PLANTAIN, BIKE_RED] {
        assert!(colors.contains(&part.to_linear().to_f32_array()), "no {part:?} on the bike");
    }
    // The camera follows the bike, so it sees the back most of the time.
    let yellow = RIPE_PLANTAIN.to_linear().to_f32_array();
    let positions = mesh.attribute(Mesh::ATTRIBUTE_POSITION).unwrap().as_float3().unwrap();
    let back = positions.iter().zip(colors).filter(|(at, _)| {
        let above_the_wheels = at[1] > 0.0;
        above_the_wheels && (at[2] - bike::SIZE.z / 2.0).abs() < 1e-3
    });
    assert!(back.clone().count() > 0);
    assert!(back.map(|(_, color)| color).all(|color| *color == yellow));
}

#[test]
fn the_ground_shows_its_four_approved_colours() {
    let app = dressed_street();
    let earth = &app.world().resource::<Earth>().0;
    let land = app.world().resource::<Assets<Wet>>().get(earth).unwrap().extension.land;
    let red = crate::soil_look::look(benskin_sim::soil::Soil::Laterite);
    let shown = [land.asphalt.to_vec4(), red.mud, red.firm, red.loose]
        .map(|color| Srgba::from(LinearRgba::from_vec3(color.truncate())).to_hex().to_lowercase());
    assert_eq!(shown, ["#4a4a4f", "#6b3219", "#a8532b", "#c98b5e"]);
}

#[test]
fn the_road_meets_its_sides_without_a_visible_line() {
    let mut app = dressed_street();
    let world = app.world_mut();
    let mut looks = world.query::<(&GlobalTransform, &Mesh3d, &VisibilityRange)>();
    let meshes = world.resource::<Assets<Mesh>>();
    let mut normals: HashMap<(i32, i32), Vec3> = HashMap::new();
    let mut met = 0;
    for (place, mesh, _) in looks.iter(world).filter(|(.., it)| it.end_margin.end == NEAR) {
        let mesh = meshes.get(&mesh.0).unwrap();
        let read = |id| mesh.attribute(id).unwrap().as_float3().unwrap();
        let places = read(Mesh::ATTRIBUTE_POSITION).iter();
        for (at, normal) in places.zip(read(Mesh::ATTRIBUTE_NORMAL)) {
            let at = (Vec3::from(*at) + place.translation()) * 1_000.0;
            let normal = Vec3::from(*normal);
            let key = (at.x.round() as i32, at.z.round() as i32);
            if let Some(other) = normals.insert(key, normal) {
                assert!(other.distance(normal) < 0.01, "a line shows at {at} mm");
                met += 1;
            }
        }
    }
    assert!(met > 1_000, "only {met} corners meet");
}

/// The triangles that keep the other shader ready must be made like the ground, or it is not theirs.
#[test]
fn all_ground_has_the_corners_that_the_other_ground_has() {
    let mut app = dressed_street();
    let world = app.world_mut();
    let mut grounds = world.query_filtered::<&Mesh3d, With<MeshMaterial3d<Wet>>>();
    let handles: Vec<_> = grounds.iter(world).map(|it| it.0.clone()).collect();
    let meshes = world.resource::<Assets<Mesh>>();
    let parts = |mesh: &Mesh| mesh.attributes().map(|(it, _)| it.name).collect::<Vec<_>>();
    let others = crate::show::dry_ground::nothings().map(|it| parts(&it));
    assert!(!handles.is_empty());
    for handle in handles {
        let ground = meshes.get(&handle).expect("the ground has a shape");
        assert!(others.contains(&parts(ground)), "nothing keeps {:?} ready", parts(ground));
    }
}
