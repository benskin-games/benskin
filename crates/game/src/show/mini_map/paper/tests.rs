//! The drawing under the map.

use super::*;

/// On the quiet street, an earth road far from its crossings.
const QUIET: (f32, f32) = (-38.0, 112.4);

/// The largest drawing, and the colour and the road at a place.
fn pixel(map: &Map, image: &Image, (x, z): (f32, f32)) -> (Paint, bool) {
    let low = area(map).low;
    let (column, row) = (((x - low.0) * FINE) as usize, ((z - low.1) * FINE) as usize);
    let at = (row * image.width() as usize + column) * 4;
    let data = image.data.as_deref().unwrap_or_default();
    let &[red, green, blue, road] = &data[at..at + 4] else { return default() };
    ([red, green, blue], road > OFF_ROAD)
}

#[test]
fn the_main_roads_are_there_and_a_shortcut_comes_once_it_is_found() {
    let (map, mut known) = (Map::first(1), Known::default());
    let first = draw(&map, &known);
    assert_eq!(pixel(&map, &first, (0.0, 30.0)), (AXIS, true));
    assert_eq!(pixel(&map, &first, (0.0, -300.0)), (MAIN, true));
    let on_shortcut = |image: &Image| {
        (0_u8..12).any(|step| pixel(&map, image, (QUIET.0, QUIET.1 + f32::from(step))).1)
    };
    assert!(!on_shortcut(&first));
    known.ride(&map, QUIET.0, QUIET.1);
    assert!(on_shortcut(&draw(&map, &known)));
}

#[test]
fn a_lane_that_bends_is_one_line_without_a_gap() {
    let (map, mut known) = (Map::first(1), Known::default());
    for street in &map.streets {
        for share in [0.2, 0.35, 0.5, 0.65, 0.8] {
            let (x, z) = street.point(street.length() * share, 0.0);
            known.ride(&map, x, z);
        }
    }
    let image = draw(&map, &known);
    for street in map.streets.iter().filter(|street| street.quality >= EARTH) {
        assert!(known.road(street).is_some(), "{street:?}");
        let mut along = 0.0;
        while along < street.length() {
            let at = street.point(along, 0.0);
            assert!(pixel(&map, &image, at).1, "{at:?}");
            along += 1.0;
        }
    }
}

#[test]
fn every_house_shows_but_the_hut_of_the_police_does_not() {
    let map = Map::first(1);
    let image = draw(&map, &Known::default());
    for building in map.buildings() {
        let (paint, _) = pixel(&map, &image, building.area.middle());
        let police = building.kind == BuildingKind::PoliceHut;
        assert_eq!(paint == GROUND, police, "{building:?}");
    }
}

#[test]
fn the_drawing_has_every_smaller_size_and_fits_a_phone() {
    let image = draw(&Map::first(1), &Known::default());
    assert!(image.width().max(image.height()) <= 4096);
    let (mut width, mut height, mut pixels) = (image.width(), image.height(), 0);
    for _ in 0..image.texture_descriptor.mip_level_count {
        pixels += width * height;
        (width, height) = ((width / 2).max(1), (height / 2).max(1));
    }
    assert_eq!(image.data.map(|data| data.len()), Some(pixels as usize * 4));
}

#[test]
fn only_a_ridden_road_has_a_colour() {
    let (map, mut known) = (Map::first(1), Known::default());
    let coloured = |known: &Known| {
        let image = ridden(&map, known);
        let count = (image.width() * image.height()) as usize;
        image.data.unwrap_or_default()[..count].iter().filter(|pixel| **pixel > 0).count()
    };
    assert_eq!(coloured(&known), 0);
    known.ride(&map, 0.0, 30.0);
    assert_eq!(coloured(&known), 9, "15 m on each side");
}

#[test]
fn a_town_that_is_too_wide_for_the_chip_has_a_coarser_drawing_with_the_same_roads() {
    let (map, known) = (Map::first(1), Known::default());
    let fine = fine_within(1024, &map);
    let image = draw_at(fine, &map, &known);
    assert_eq!(image.width().max(image.height()), 1024);
    let width = image.width() as usize;
    let (low, data) = (area(&map).low, image.data.unwrap_or_default());
    let on_road = |x: f32, z: f32| {
        let (column, row) = (((x - low.0) * fine) as usize, ((z - low.1) * fine) as usize);
        data[(row * width + column) * 4 + 3] > OFF_ROAD
    };
    assert!(on_road(0.0, 30.0) && !on_road(low.0 + 5.0, low.1 + 5.0));
}

#[test]
fn a_town_that_fits_keeps_the_finest_drawing() {
    assert_eq!(fine_within(16_384, &Map::first(1)), FINE);
}

#[test]
fn the_shader_has_the_same_edge_and_the_same_bush() {
    let shader = include_str!("../paper.wesl");
    assert!(shader.contains(&format!("BEYOND: f32 = {BEYOND:.1};")), "the edge of the paper");
    let bush = LinearRgba::from(Srgba::rgb_u8(BUSH[0], BUSH[1], BUSH[2]));
    let line = format!("vec3({:.4}, {:.4}, {:.4})", bush.red, bush.green, bush.blue);
    assert!(shader.contains(&line), "the bush is {line}");
}
