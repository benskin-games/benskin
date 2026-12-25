use super::*;

const HOME: Dress = Dress {
    panes: Some(Panes::Louvres),
    is_masonry: true,
    has_grilles: true,
    has_current: true,
    has_dish: true,
    ..Dress::ROOF
};

fn paint(red: u8, green: u8, blue: u8) -> [f32; 4] {
    Color::srgb_u8(red, green, blue).to_linear().to_f32_array()
}

/// White walls, a roof of six sheets that slopes to the street, a dark window and a door.
fn house() -> Soup {
    let mut house = Soup::boxed(Vec3::Y * 1.5, Vec3::new(4.0, 3.0, 4.0), paint(240, 230, 210));
    let mut add = |at: Vec3, size: Vec3, color, turn: Quat| {
        let part = Soup::boxed(Vec3::ZERO, size, color);
        house.add(&part, Transform::from_translation(at).with_rotation(turn));
    };
    for sheet in 0..6u8 {
        // As in the models, one lies a little higher than the next: parts that share corners are one.
        let at = Vec3::new(f32::from(sheet) * 0.8 - 2.0, 3.6 + 0.01 * f32::from(sheet % 2), 0.0);
        let turn = Quat::from_rotation_x(0.25);
        add(at, Vec3::new(0.8, 0.04, 5.0), paint(174, 184, 187), turn);
    }
    let (window, door) = (Vec3::new(1.0, 1.6, 2.02), Vec3::new(-0.8, 1.05, 2.02));
    add(window, Vec3::new(1.0, 1.0, 0.05), paint(44, 40, 39), Quat::IDENTITY);
    add(door, Vec3::new(0.9, 2.1, 0.05), paint(47, 99, 166), Quat::IDENTITY);
    house
}

fn made_of(soup: &Soup, stuff: Stuff) -> impl Iterator<Item = &Triangle> {
    soup.0.iter().filter(move |it| it.stuff == stuff)
}

#[test]
fn a_sheet_gets_ribs_that_look_up_and_the_eave_gets_a_board() {
    let house = house().dressed(Dress::ROOF);
    let ribs = made_of(&house, Stuff::RibbedSheet).filter(|it| it.normals[0].y > 0.5);
    assert!(ribs.count() >= 6 * 5 * 4, "five ribs of four faces on each sheet");
    let boards = made_of(&house, Stuff::Wood).flat_map(|it| it.corners);
    let lowest = boards.map(|it| it.y).fold(f32::MAX, f32::min);
    assert!((2.6..3.0).contains(&lowest), "under the lower end of the roof: {lowest}");
    assert_eq!(made_of(&house, Stuff::Glass).count(), 0, "only the roof");
}

#[test]
fn a_dark_window_gets_slats_of_glass_that_look_at_the_street() {
    let house = house().dressed(HOME);
    let glass: Vec<_> = made_of(&house, Stuff::Glass).collect();
    assert!(glass.len() >= 2 * 2 * 7, "{}", glass.len());
    for slat in glass {
        assert!(slat.normals[0].z > 0.7);
        assert!(slat.corners.iter().all(|it| it.z > 2.04 && (it.y - 1.6).abs() < 0.51));
    }
}

#[test]
fn each_new_face_shows_on_the_side_from_which_the_light_comes() {
    let dress = Dress { curtain: Some([Color::WHITE; 2]), has_coolers: true, ..HOME };
    for panes in [Panes::Louvres, Panes::Sliding, Panes::Bare] {
        for new in house().dressed(Dress { panes: Some(panes), ..dress }).0 {
            let face = new.cross().normalize_or_zero();
            assert!(new.normals.iter().all(|it| it.dot(face) > 0.3), "{new:?}");
        }
    }
}

#[test]
fn the_detail_stays_close_to_the_walls_and_the_roof() {
    let (plain, dressed) = (house(), house().dressed(Dress { has_dish: false, ..HOME }));
    let reach = |soup: &Soup| {
        let corners = soup.0.iter().flat_map(|it| it.corners);
        corners.fold((Vec3::MAX, Vec3::MIN), |(low, high), it| (low.min(it), high.max(it)))
    };
    let ((low, high), (new_low, new_high)) = (reach(&plain), reach(&dressed));
    assert!((low - new_low).max_element() < 0.05 && (new_high - high).max_element() < 0.05);
}

#[test]
fn only_the_house_of_steel_gets_walls_of_sheets() {
    let walls = |dress| made_of(&house().dressed(dress), Stuff::Sheet).count();
    assert_eq!(walls(HOME), 0);
    assert!(walls(Dress { is_steel: true, ..Dress::ROOF }) > 0);
}

#[test]
fn boards_that_lie_on_each_other_make_a_wall_of_boards() {
    let mut wall = Soup::default();
    for row in 0..5u8 {
        let at = Vec3::new(0.01 * f32::from(row % 2), 0.15 + 0.3 * f32::from(row), 0.0);
        let board = Soup::boxed(Vec3::ZERO, Vec3::new(4.0, 0.3, 3.0), paint(222, 205, 170));
        wall.add(&board, Transform::from_translation(at));
    }
    let boards = |soup: Soup| made_of(&soup.dressed(Dress::ROOF), Stuff::Boards).count();
    assert_eq!(boards(wall), 5 * 12);
    assert_eq!(boards(house()), 0);
}

#[test]
fn a_sheet_folded_into_sharp_waves_becomes_one_with_soft_waves() {
    let mut folded = Soup::default();
    let turn = Quat::from_rotation_x(0.3);
    // Four sharp folds, open at both ends, as wide as one sheet.
    let corner = |fold: u8, end: f32| {
        let up = if fold.is_multiple_of(2) { 0.0 } else { 0.05 };
        turn * Vec3::new(f32::from(fold) * 0.1, up, end) + Vec3::Y * 3.0
    };
    for fold in 0..8 {
        let [a, b] = [corner(fold, 1.0), corner(fold + 1, 1.0)];
        let [c, d] = [corner(fold + 1, -1.0), corner(fold, -1.0)];
        for corners in [[a, b, c], [a, c, d]] {
            folded.0.push(Triangle::new(corners, [Vec3::Y; 3], paint(174, 184, 187)));
        }
    }
    let soft = folded.dressed(Dress::ROOF);
    assert!(soft.len() > folded.len());
    assert!(soft.0.iter().all(|it| it.stuff == Stuff::RibbedSheet));
    let wide = |soup: &Soup| {
        let along = || soup.0.iter().flat_map(|it| it.corners).map(|it| it.x);
        (along().fold(f32::MAX, f32::min), along().fold(f32::MIN, f32::max))
    };
    let ((left, right), (old_left, old_right)) = (wide(&soft), wide(&folded));
    assert!((left - old_left).abs() < 0.01 && (right - old_right).abs() < 0.01);
}

#[test]
fn a_cloth_on_a_line_is_no_shutter() {
    let mut home = house();
    let cloth = Soup::boxed(Vec3::ZERO, Vec3::new(0.5, 0.9, 0.04), paint(230, 180, 40));
    let hung = |home: &Soup| made_of(&home.dressed(HOME), Stuff::Wood).count();
    let plain = hung(&home);
    home.add(&cloth, Transform::from_xyz(0.0, 1.4, 5.0));
    assert!(hung(&home) > plain, "without a line, it is the leaf of a shutter");
    let line = Soup::boxed(Vec3::ZERO, Vec3::new(3.0, 0.03, 0.03), paint(44, 40, 39));
    home.add(&line, Transform::from_xyz(0.3, 1.88, 5.0));
    assert_eq!(hung(&home), plain);
}
