use super::*;

const WHITE: [f32; 4] = [1.0; 4];

fn wall() -> Soup {
    Soup::boxed(Vec3::Y * 2.0, Vec3::new(8.0, 4.0, 0.2), WHITE)
}

#[test]
fn a_copy_that_would_be_too_large_gets_larger_triangles() {
    let wall = wall().finished(false);
    let whole = work::now(wall.finer()).len();
    let most = whole / 2;
    let (small, enough) =
        (work::now(wall.finer_within(most)), work::now(wall.finer_within(usize::MAX)));
    assert!((wall.len()..=most).contains(&small.len()), "{} of {most}", small.len());
    assert_eq!(enough.len(), whole);
    assert_eq!(work::now(wall.finer_within(0)).len(), wall.len());
}

#[test]
fn a_wall_is_darker_at_its_foot_than_at_its_top() {
    let fine = work::now(wall().finished(false).finer());
    let light = |up: f32| {
        let corners = fine.0.iter().flat_map(|it| it.corners.into_iter().zip(it.light));
        let there = corners.filter(|(at, _)| (at.y - up).abs() < 0.01).map(|(_, light)| light);
        there.fold(0.0, f32::max)
    };
    assert!(light(0.0) < 0.8 && light(4.0) > 0.95, "{} {}", light(0.0), light(4.0));
}

#[test]
fn a_finer_wall_stands_where_the_plain_one_does() {
    let (plain, fine) = (wall(), work::now(wall().finer()));
    let area = |soup: &Soup| soup.0.iter().map(|it| it.cross().length()).sum::<f32>();
    assert!(fine.len() > plain.len());
    assert!((area(&plain) - area(&fine)).abs() < 0.01);
}

#[test]
fn a_flat_wall_gets_no_rounder() {
    let plain = wall().finished(false);
    assert_eq!(plain.rounder().len(), plain.len());
}

#[test]
fn a_model_that_is_smooth_in_its_file_keeps_its_light() {
    let mut fruit = Soup::boxed(Vec3::Y, Vec3::ONE, WHITE);
    for triangle in &mut fruit.0 {
        triangle.normals = triangle.corners.map(|corner| (corner - Vec3::Y).normalize());
    }
    let finished = fruit.finished(false);
    for triangle in &finished.0 {
        for (corner, normal) in triangle.corners.iter().zip(triangle.normals) {
            assert!((corner - Vec3::Y).normalize().dot(normal) > 0.999);
        }
    }
}

#[test]
fn a_sheet_with_ribs_in_its_file_gets_no_second_set() {
    let grey = Color::srgb_u8(0xa9, 0xb4, 0xb8).to_linear().to_f32_array();
    let flat = Soup::boxed(Vec3::Y, Vec3::new(0.8, 0.02, 3.0), grey);
    assert!(flat.finished(false).0.iter().all(|it| it.stuff == Stuff::Sheet));
    // The two slopes of one rib have another angle than those of the next.
    let mut ribbed = flat;
    for rib in 0..4u8 {
        let turn = Quat::from_rotation_z(0.2 + 0.15 * f32::from(rib));
        let board = Soup::boxed(Vec3::ZERO, Vec3::new(0.8, 0.02, 3.0), grey);
        ribbed.add(&board, Transform::from_xyz(0.0, 1.0, 0.0).with_rotation(turn));
    }
    assert!(Part::new(ribbed.0).has_ribs());
}
