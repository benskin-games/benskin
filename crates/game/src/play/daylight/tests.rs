//! The light over a day and the night after it, and the hours that a player can ask for.

use super::*;

/// Every half minute of the day and of the night after it.
fn hours() -> impl Iterator<Item = f32> {
    (0..=2_880u16).map(|step| MORNING + f32::from(step) / 120.0)
}

#[test]
fn the_day_passes_without_a_jump() {
    let lights: Vec<_> = hours().map(Daylight::at).collect();
    // What a surface that faces each way receives, in red, green and blue.
    let seen = |light: &Daylight, normal: Vec3| {
        let sun = light.illuminance() * light.to_the_sun.dot(normal).max(0.0) / PI
            * Exposure::default().exposure();
        light.sun.to_vec3() * sun + light.glow.to_vec3() * light.skylight
    };
    for (at, pair) in lights.windows(2).enumerate() {
        let sky = (pair[0].sky.to_vec3() - pair[1].sky.to_vec3()).abs().max_element();
        let lamps = (pair[0].lamps - pair[1].lamps).abs();
        assert!(sky < 0.02 && lamps < 0.02, "step {at}");
        for normal in [Vec3::Y, Vec3::X, Vec3::NEG_X, Vec3::Z, Vec3::NEG_Z] {
            let change = seen(&pair[0], normal) - seen(&pair[1], normal);
            assert!(change.abs().max_element() < 0.05, "step {at} towards {normal}: {change}");
        }
    }
}

#[test]
fn nothing_shines_when_the_moon_takes_the_place_of_the_sun() {
    for hour in [SUN_TO_MOON, MOON_TO_SUN] {
        assert_eq!(Daylight::at(hour).sunlight, 0.0);
    }
}

#[test]
fn the_sun_goes_down_behind_the_horizon_without_a_jump() {
    let evening: Vec<_> = hours()
        .filter(|hour| (14.0..SUN_TO_MOON).contains(hour))
        .map(|hour| Daylight::at(hour).to_its_disc)
        .collect();
    assert!(evening.iter().all(|way| (way.length() - 1.0).abs() < 1e-4));
    assert!(evening.windows(2).all(|pair| pair[0].angle_between(pair[1]) < 0.01));
    assert!(evening.last().unwrap().y < 0.0);
    let at_eighteen = Daylight::at(18.0).to_its_disc.y;
    assert!((0.02..0.2).contains(&at_eighteen), "{at_eighteen}");
}

#[test]
fn the_sun_comes_up_from_behind_the_horizon_without_a_jump() {
    let morning: Vec<_> = hours()
        .filter(|hour| *hour >= MOON_TO_SUN)
        .map(|hour| Daylight::at(hour).to_its_disc)
        .collect();
    assert!(morning[0].y < 0.0);
    assert!(morning.windows(2).all(|pair| pair[0].angle_between(pair[1]) < 0.01));
    assert!(morning.last().unwrap().y > 0.2);
}

#[test]
fn the_moon_casts_no_shadow() {
    for light in hours().filter(|hour| (19.0..=29.25).contains(hour)).map(Daylight::at) {
        assert_eq!(light.sun_is_up, 0.0, "{light:?}");
    }
}

#[test]
fn by_day_the_ground_and_the_sky_keep_their_approved_colours() {
    for hour in [9.0, 12.0, 16.0] {
        let light = Daylight::at(hour);
        assert!((light.level() - 1.0).abs() < 0.01, "{light:?}");
        assert_eq!(light.sun, LinearRgba::WHITE);
        assert_eq!(light.sky, SKY_DAY.to_linear());
        assert_eq!(light.lamps, 0.0);
    }
}

#[test]
fn the_night_is_dark_and_never_black() {
    let light = Daylight::at(NIGHT);
    assert_eq!(light.sky, SKY_NIGHT.to_linear());
    assert_eq!(light.lamps, 1.0);
    for light in hours().map(Daylight::at) {
        assert!(light.level() >= 0.2, "{light:?}");
    }
    assert!(light.level() < 0.4, "{light:?}");
}

#[test]
fn shadows_grow_longer_until_the_sun_sets() {
    let length = |hour| {
        let sun = Daylight::at(hour).to_the_sun;
        sun.xz().length() / sun.y
    };
    assert!(length(12.0) < 1.2);
    assert!(length(17.0) < length(18.0) && length(18.0) > 2.5, "{}", length(18.0));
}

#[test]
fn the_night_ends_in_the_light_that_the_next_day_starts_with() {
    assert_eq!(Daylight::at(NIGHT_ENDS), Daylight::at(MORNING));
    assert_eq!(Daylight::at(3.0), Daylight::at(MORNING));
    assert_eq!(Daylight::at(40.0), Daylight::at(MORNING));
    assert_eq!(Daylight::at(27.0), Daylight::at(NIGHT));
}

#[test]
fn a_player_can_ask_for_an_hour_of_the_clock_only() {
    assert_eq!(read_hour("19.5"), Some(19.5));
    assert_eq!([read_hour("23"), read_hour("2")], [Some(23.0), Some(26.0)]);
    for refused in ["", "noon", "-1", "25", "NaN"] {
        assert_eq!(read_hour(refused), None, "{refused}");
    }
}

#[test]
fn the_address_of_the_page_can_hold_an_hour() {
    assert_eq!(hour_in_address("?a=1&hour=20"), Some("20"));
    assert_eq!(hour_in_address("?hours=20"), None);
    assert_eq!(hour_in_address(""), None);
}
