//! The country on the large map.

use std::sync::Arc;

use super::*;
use crate::{adapters::MemoryStore, mini_map::river, ports::TextStore};

const HALF: Vec2 = Vec2::new(640.0, 360.0);

fn view(region: Region, at: Vec2) -> View {
    View { at, ahead: north(region), scale: 0.2, half: HALF, round: false }
}

/// The map of this region, for a driver who rode to these places.
fn place(region: Region, ridden: &[(f32, f32)]) -> Place {
    let text: String = ridden.iter().map(|(x, z)| format!("ridden {x:.0} {z:.0}\n")).collect();
    Place::of(&Map::of(region, street::SEED), &Known::from_text(&text))
}

fn drawn(place: Place) -> Drawn {
    let (from, look) = ((String::new(), Days::default()), Look::default());
    Drawn { region: place.region, from, look, images: default(), place }
}

/// Where this map has its gate to the other one.
fn gate(region: Region, to: Region) -> (f32, f32) {
    Map::of(region, street::SEED).gate_to(to).unwrap().at
}

#[test]
fn the_north_of_the_country_is_at_the_top_on_every_map() {
    for region in Region::ALL {
        let from = region.laid().back((100.0, 100.0));
        let north = region.laid().back((100.0, 0.0));
        let place = view(region, from.into()).place(north.into());
        assert!(place.distance(Vec2::new(0.0, -20.0)) < 0.01, "{region:?}: {place}");
    }
}

#[test]
fn a_road_goes_on_at_the_same_point_of_the_screen_on_the_next_map() {
    for map in Region::ALL.map(|region| Map::of(region, street::SEED)) {
        let here = view(map.region, Vec2::new(-80.0, 300.0));
        for one in &map.gates {
            let there = view_on(&here, map.region, one.to);
            let other = gate(one.to, map.region);
            let (from, to) = (here.place(one.at.into()), there.place(other.into()));
            assert!(from.distance(to) < 0.1, "{:?} to {:?}: {from} and {to}", map.region, one.to);
        }
    }
}

#[test]
fn a_new_player_reads_the_name_of_the_town_and_nothing_about_the_country() {
    let country = Country { here: Some(place(Region::LargeTown, &[(0.0, 0.0)])), ..default() };
    let names: Vec<_> = country.names().into_iter().map(|name| name.words).collect();
    assert_eq!(names, ["Big Wata · 1\u{a0}%"]);
}

#[test]
fn a_gate_that_he_saw_has_a_question_mark_until_he_takes_it() {
    let toll = gate(Region::LargeTown, Region::FirstRoad);
    let mut country = Country { here: Some(place(Region::LargeTown, &[toll])), ..default() };
    let marks = |country: &Country| country.names().iter().filter(|it| it.words == "?").count();
    assert_eq!(marks(&country), 1);
    country
        .others
        .push(drawn(place(Region::FirstRoad, &[gate(Region::FirstRoad, Region::LargeTown)])));
    assert_eq!(marks(&country), 0);
    // The road has more gates, which he has not seen yet.
    let villages = gate(Region::FirstRoad, Region::ForestVillage);
    country.others = vec![drawn(place(Region::FirstRoad, &[villages]))];
    assert_eq!(marks(&country), 1);
}

#[test]
fn the_large_map_reaches_as_far_as_the_maps_that_he_knows() {
    let mut country = Country::default();
    assert_eq!(country.reach(), None);
    assert!(country.sees(Vec2::ZERO), "nothing hides before the map opens");
    country.here = Some(place(Region::LargeTown, &[(0.0, 0.0)]));
    let toll: Vec2 = gate(Region::LargeTown, Region::FirstRoad).into();
    let beyond = toll + Vec2::X * 500.0;
    assert!(country.reach().is_some_and(|reach| !reach.contains(beyond)));
    country.others.push(drawn(place(Region::FirstRoad, &[(0.0, 0.0)])));
    assert!(country.reach().is_some_and(|reach| reach.contains(beyond)));
    assert!(country.sees(Vec2::new(50.0, 0.0)) && !country.sees(Vec2::new(400.0, 0.0)));
}

#[test]
fn the_river_keeps_its_place_on_the_screen_from_one_map_to_the_next() {
    for region in Region::ALL {
        let here = view(region, Vec2::new(-80.0, 300.0));
        let at = (1_500.0, -700.0);
        let on_this_map = here.place(region.laid().back(at).into());
        let on_the_river = view_on(&here, region, None).place(at.into());
        assert!(on_this_map.distance(on_the_river) < 0.1, "{region:?}");
    }
}

#[test]
fn the_river_stays_while_the_game_draws_a_map_again() {
    let mut app = App::new();
    app.add_plugins((TaskPoolPlugin::default(), AssetPlugin::default())).init_asset::<Image>();
    // Beside the river in Grand Tchop.
    let bank = Region::MarketTown.laid().back((4_711.0, -989.0));
    let here = Some(place(Region::MarketTown, &[bank]));
    app.insert_resource(Country { here, ..default() }).add_systems(Update, river::follow);
    let runs = |app: &App| app.world().resource::<Country>().river.places().count();
    app.update();
    let before = runs(&app);
    assert!(before > 0);

    let next = (Region::MarketTown, String::new(), Days::default());
    let mut country = app.world_mut().resource_mut::<Country>();
    let here = country.here.take();
    country.waits.push(next);
    app.update();
    assert_eq!(runs(&app), before, "it waits for the map");

    let mut country = app.world_mut().resource_mut::<Country>();
    // Nothing says that the drawing is done.
    country.bypass_change_detection().waits.clear();
    app.update();
    assert_eq!(runs(&app), 0, "he knows nothing of it any more");
    app.world_mut().resource_mut::<Country>().here = here;
    app.update();
    assert_eq!(runs(&app), before);
}

#[test]
fn the_town_that_he_left_is_drawn_on_the_way_to_the_next_map() {
    let mut app = App::new();
    app.add_plugins((TaskPoolPlugin::default(), AssetPlugin::default()));
    app.init_asset::<Image>().init_asset::<Paper>();
    app.world_mut().spawn(MaterialNode::<Paper>::default());
    let store = MemoryStore::default();
    store.save("ridden 0 0\n").unwrap();
    // He opened the map once, and closed it.
    let here = Some(place(Region::LargeTown, &[(0.0, 0.0)]));
    app.insert_resource(Store(Arc::new(store)))
        .insert_resource(Country { here, ..default() })
        .insert_resource(Town(Map::of(Region::FirstRoad, street::SEED)))
        .init_resource::<Page>()
        .init_resource::<Found>()
        .add_systems(Update, open);
    app.update();
    let country = app.world().resource::<Country>();
    assert_eq!(country.here.as_ref().map(|here| here.region), Some(Region::FirstRoad));
    let waits: Vec<_> = country.waits.iter().map(|it| it.0).collect();
    assert_eq!(waits, [Region::LargeTown]);
}
