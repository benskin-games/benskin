use super::*;
use crate::comfort::{Comfort, Mood};

const SEEDS: u64 = 200;
const DAY: u32 = 1800;

fn skies() -> impl Iterator<Item = Sky> {
    (0..SEEDS).map(|seed| Sky::of_day(seed, DAY))
}

#[test]
fn same_seed_gives_the_same_sky() {
    assert_eq!(Sky::of_day(7, DAY), Sky::of_day(7, DAY));
}

#[test]
fn a_day_always_has_at_least_one_spell() {
    assert_eq!(Sky::of_day(0, 0).spells.len(), 1);
}

/// The weather of each whole spell of many days, and its length.
fn whole_spells() -> Vec<(Weather, u32)> {
    let of = |sky: Sky| {
        let pairs: Vec<_> = sky.spells.windows(2).map(|it| (it[0].clone(), it[1].start)).collect();
        pairs.into_iter().map(|(spell, end)| (spell.weather, end - spell.start))
    };
    skies().flat_map(of).collect()
}

#[test]
fn every_spell_brings_another_weather_and_outlasts_the_warning() {
    for sky in skies() {
        assert_eq!(sky.spells[0].start, 0);
        assert!(sky.spells.windows(2).all(|pair| pair[0].weather != pair[1].weather));
    }
    assert!(whole_spells().iter().all(|(_, length)| *length >= SHORTEST));
    const { assert!(SHORTEST > WARNING) };
}

#[test]
fn three_rains_out_of_four_end_within_two_hours_as_over_yaounde() {
    let rains: Vec<_> =
        whole_spells().into_iter().filter(|(weather, _)| *weather == Weather::Rain).collect();
    let short = rains.iter().filter(|(_, length)| *length <= 200).count();
    let share = short as f32 / rains.len() as f32;
    assert!((0.65..0.85).contains(&share), "{share}");
}

#[test]
fn a_day_changes_its_weather_often_and_has_rain_for_a_quarter_of_it() {
    let by_day = |sky: Sky| sky.spells.iter().filter(|it| (1..DAY).contains(&it.start)).count();
    let changes: usize = skies().map(by_day).sum();
    let a_day = changes as f32 / SEEDS as f32;
    assert!((5.5..9.0).contains(&a_day), "{a_day} changes a day");
    let share = |weather| {
        let seconds = skies()
            .map(|sky| (0..DAY).filter(|second| sky.at(*second) == weather).count())
            .sum::<usize>();
        seconds as f32 / (SEEDS as f32 * DAY as f32)
    };
    let [dry, sun, rain] = [Weather::Dry, Weather::StrongSun, Weather::Rain].map(share);
    assert!((rain - 0.25).abs() < 0.03 && (sun - 0.35).abs() < 0.04, "{dry} {sun} {rain}");
}

#[test]
fn it_rains_more_in_the_afternoon_than_in_the_evening() {
    let rains = |hours: std::ops::Range<u32>| {
        skies()
            .flat_map(|sky| hours.clone().map(move |second| sky.at(second)))
            .filter(|weather| *weather == Weather::Rain)
            .count()
    };
    // From 14:00 to 17:00, then from 19:00 to 22:00.
    let (afternoon, evening) = (rains(840..1_200), rains(1_440..1_800));
    assert!(afternoon as f32 > 1.3 * evening as f32, "{afternoon} and {evening}");
}

#[test]
fn the_weather_goes_on_changing_through_the_night() {
    assert_eq!(with_the_night(DAY), 2_880);
    let changes = skies().map(|sky| sky.spells.iter().filter(|it| it.start > DAY).count());
    assert!(changes.sum::<usize>() as f32 / SEEDS as f32 > 1.0);
    assert!(skies().all(|sky| sky.spells.iter().all(|it| it.start < with_the_night(DAY))));
}

#[test]
fn no_strong_sun_starts_after_sunset() {
    for sky in skies() {
        let late = sky.spells.iter().filter(|it| it.start as f32 >= SUNSET * DAY as f32);
        assert!(late.into_iter().all(|spell| spell.weather != Weather::StrongSun));
    }
}

#[test]
fn a_storm_starts_with_wind_that_calms_down_in_the_rain() {
    for sky in skies() {
        for pair in sky.spells.windows(2).filter(|pair| pair[1].weather == Weather::Rain) {
            let start = pair[1].start;
            assert_eq!((sky.wind(start - 1), sky.wind(start)), (1.0, 1.0));
            assert!((sky.wind(start + 60) - 0.2).abs() < 1e-6);
        }
    }
    assert_eq!(Sky::always(Weather::Rain).wind(10), 0.0);
    assert_eq!(Sky::always(Weather::Dry).wind(10), 0.0);
}

#[test]
fn rain_never_starts_a_day() {
    for sky in skies() {
        assert_ne!(sky.at(0), Weather::Rain);
    }
}

#[test]
fn every_change_is_announced_for_the_whole_warning() {
    for sky in skies() {
        for pair in sky.spells.windows(2) {
            let start = pair[1].start;
            let weather = pair[1].weather;
            for lead in 1..=45 {
                assert_eq!(sky.coming(start - lead), Some(weather));
            }
            assert_eq!(sky.coming(start - 46), None);
            assert_ne!(sky.coming(start), Some(weather));
        }
    }
}

#[test]
fn each_change_leads_to_the_weather_that_starts_then() {
    for sky in skies() {
        let mut second = 0;
        while let Some((start, weather)) = sky.next_change(second) {
            assert!(start > second);
            assert_ne!(sky.at(start - 1), weather);
            assert_eq!(sky.at(start), weather);
            second = start;
        }
        assert_eq!(sky.at(second), sky.at(u32::MAX));
    }
}

#[test]
fn rain_soaks_the_street_faster_than_the_sun_dries_it_and_the_sun_faster_than_mild_weather() {
    let seconds_until = |weather: Weather, from: f32, to: f32| {
        let mut wetness = from;
        (1..1_000).find(|_| {
            wetness = weather.soak(wetness, 1.0);
            (wetness - to).abs() < 1e-3
        })
    };
    assert_eq!(seconds_until(Weather::Rain, 0.0, 1.0), Some(40));
    assert_eq!(seconds_until(Weather::StrongSun, 1.0, 0.0), Some(60));
    assert_eq!(seconds_until(Weather::Dry, 1.0, 0.0), Some(120));
}

#[test]
fn a_street_is_never_wetter_than_soaked_nor_drier_than_dry() {
    assert_eq!(Weather::Rain.soak(0.9, 1_000.0), 1.0);
    assert_eq!(Weather::StrongSun.soak(0.1, 1_000.0), 0.0);
    assert_eq!(Weather::Dry.soak(0.1, 1_000.0), 0.0);
}

#[test]
fn the_last_spell_lasts_for_ever() {
    for sky in skies() {
        let last = sky.spells.last().expect("a sky has at least one spell");
        assert_eq!(sky.at(last.start), last.weather);
        assert_eq!(sky.at(u32::MAX), last.weather);
    }
}

#[test]
fn a_steady_sky_never_announces_anything() {
    for weather in [Weather::Dry, Weather::StrongSun, Weather::Rain] {
        let sky = Sky::always(weather);
        for second in 0..2_000 {
            assert_eq!(sky.at(second), weather);
            assert_eq!(sky.coming(second), None);
        }
    }
}

#[test]
fn the_weather_sets_the_patience_of_an_unsheltered_client() {
    assert_eq!(Weather::Dry.patience(false), 1.0);
    assert_eq!(Weather::StrongSun.patience(false), 0.7);
    assert_eq!(Weather::Rain.patience(false), 0.8);
}

#[test]
fn shelter_keeps_the_ordinary_patience_and_stops_every_refusal() {
    for weather in [Weather::Dry, Weather::StrongSun, Weather::Rain] {
        assert_eq!(weather.patience(true), Weather::Dry.patience(false));
        for roll in [0.0, 0.1, 0.14, 0.39, 0.9] {
            assert!(!weather.refuses(true, roll));
        }
    }
}

#[test]
fn a_careful_driver_keeps_a_client_calm_in_every_weather_without_shelter() {
    for weather in [Weather::Dry, Weather::StrongSun, Weather::Rain] {
        let mut client = Comfort::with_patience(weather.patience(false));
        for _ in 0..500 {
            client.jolt(1.2);
        }
        assert_eq!(client.mood(), Mood::Calm, "{weather:?} shook the client");
    }
}

#[test]
fn no_client_refuses_in_dry_weather_even_with_roll_zero() {
    assert!(!Weather::Dry.refuses(false, 0.0));
}

#[test]
fn the_refusal_chance_is_respected_on_both_sides_of_the_limit() {
    assert!(Weather::StrongSun.refuses(false, 0.149));
    assert!(!Weather::StrongSun.refuses(false, 0.151));
    assert!(Weather::Rain.refuses(false, 0.399));
    assert!(!Weather::Rain.refuses(false, 0.401));
}

#[test]
fn only_rain_brings_the_next_client_sooner() {
    let time = Durations {
        day: DAY,
        ride: 80,
        saved_by_rain: 10,
        board: 10,
        refusal: 15,
        shop_visit: 60,
        load: 20,
        tie: 8,
        fetch: 25,
        chase: 20,
        deposit: 20,
        repair: 40,
        pay: 5,
        mend: 6,
        glass: 0,
        detour: 40,
        park: 0,
        new_bike: 0,
        way_home: 0,
        saved_by_a_crowd: 30,
        next_client: 15,
        help: 20,
        search: 50,
        lights_near: 20,
        lights_far: 75,
        robbery: 60,
        shortcut: 10,
        turn_back: 15,
        raise_pole: 0,
        around_pole: 0,
        wash: 0,
    };
    assert_eq!(Weather::Rain.ride_time(&time), 70);
    assert_eq!(Weather::StrongSun.ride_time(&time), 80);
    assert_eq!(Weather::Dry.ride_time(&time), 80);
}

#[test]
fn about_half_of_the_rains_are_torrential_and_the_others_clearly_lighter() {
    let rains: Vec<f32> = skies()
        .flat_map(|sky| sky.spells)
        .filter(|spell| spell.weather == Weather::Rain)
        .map(|spell| spell.rainfall)
        .collect();
    let heavy = rains.iter().filter(|rain| **rain >= DOWNPOUR.0).count() as f32;
    let share = heavy / rains.len() as f32;
    assert!((0.4..0.6).contains(&share), "{share} of {} rains", rains.len());
    assert!(rains.iter().all(|rain| *rain >= DOWNPOUR.0 || (LIGHTER.0..=LIGHTER.1).contains(rain)));
}

#[test]
fn a_rain_keeps_its_strength_and_nothing_falls_beside_it() {
    for sky in skies() {
        for second in (0..DAY).step_by(10) {
            assert_eq!(sky.rainfall(second) > 0.0, sky.at(second) == Weather::Rain);
        }
    }
    assert_eq!(Sky::always(Weather::Rain).rainfall(10), 1.0);
    assert_eq!(Sky::always(Weather::Dry).rainfall(10), 0.0);
}

/// Dry for a minute, a rain this hard for two, then dry.
fn a_rain(rainfall: f32) -> Sky {
    let dry = |start| Spell { start, weather: Weather::Dry, rainfall: 0.0 };
    let rain = Spell { start: 60, weather: Weather::Rain, rainfall };
    Sky { spells: vec![dry(0), rain, dry(180)], length: Some(1_800) }
}

#[test]
fn rivers_rise_in_a_torrential_rain_and_fall_slowly_after_it() {
    let sky = a_rain(1.0);
    assert_eq!(sky.flood(60), 0.0);
    assert!(sky.flood(80) > 0.0 && sky.flood(80) < sky.flood(120));
    assert_eq!(sky.flood(180), 1.0);
    assert!(sky.flood(240) > sky.flood(300), "it falls");
    assert_eq!(sky.flood(180 + 270), 0.0);
}

#[test]
fn a_light_rain_hardly_fills_the_rivers() {
    let highest = (0..1_800).map(|second| a_rain(0.6).flood(second)).fold(0.0, f32::max);
    assert!((0.1..0.3).contains(&highest), "{highest}");
}

#[test]
fn a_sky_right_after_a_rain_is_dry_with_full_rivers() {
    let sky = Sky::just_after_rain(1.0);
    assert_eq!((sky.at(500), sky.rainfall(500), sky.flood(500)), (Weather::Dry, 0.0, 1.0));
    assert_eq!(Sky::always(Weather::Dry).flood(500), 0.0);
}
