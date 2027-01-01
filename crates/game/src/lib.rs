//! The playable part of Benskin: a bike, a street and a camera.

use avian3d::prelude::*;
use bevy::{ecs::schedule::ScheduleLabel, prelude::*};

pub mod adapters;
pub mod app;
#[cfg(feature = "bench")]
pub mod bench;
pub mod bike_motion;
pub mod breakage;
pub mod counter;
#[cfg(feature = "demo")]
pub mod demo;
pub mod frame_log;
pub mod fullscreen;
#[cfg(feature = "bench")]
pub mod gates;
pub mod graphics;
pub mod horn;
pub mod memory_parts;
pub mod play;
pub mod ports;
pub mod purse;
pub mod riders;
pub mod savings;
pub mod show;
pub mod town;
pub mod wares;
pub mod way_home;
pub mod yards;

pub use play::bargain;
pub(crate) use play::floor;
pub use play::one_thread::run_frames_on_one_thread;

pub use play::climbing;
pub use play::drenched;
pub use play::games;
pub use play::good_name;
pub use play::in_view;
pub use play::seeds;
pub use play::soiled;
pub use play::washing;
pub use play::witnesses;
pub(crate) use show::notice;
pub use show::witnesses_view;
pub use show::{duck, lens_drops, pillion_view, rain_sign, wet_clothes};

// The modules that moved keep their names here.
pub use play::bar;
pub use play::bystanders;
pub use play::drunk;
pub use play::flight;
pub use play::floored;
pub use play::gearbox;
pub use play::kick;
pub use play::minister;
pub use play::run_over;
pub use play::springs;
pub use play::{
    bike, bindings, bumps, busy, cars, chase, client, crossing, daylight, deep_water, edge,
    fallen_poles, ground, hazard, headlamp, knock, look, moving, noise, on_foot, onlookers, parts,
    pieces, police, power, reaction, rides, rivals, runaway, second_client, soak, speech, stir,
    strangers, street, theft, touch, travel, trunks, watering, weather,
};
pub(crate) use play::{footing, river_level, standing, work};
pub use show::bar_view;
pub(crate) use show::bike_in_water;
pub use show::cabin;
pub(crate) use show::chair;
pub(crate) use show::chip;
pub use show::floored_view;
pub(crate) use show::folds;
pub use show::gear_view;
pub use show::kick_view;
pub use show::minister_view;
pub use show::pebbles;
pub use show::price_tag;
pub use show::sitting;
pub use show::smaller_picture;
pub use show::town_name;
pub use show::{
    air_wave, beyond, bike_joined, bike_view, bumps_view, cables, camera, cars_view, chase_view,
    coats, counter_page, crossing_view, cut, dashboard, driver_view, finish, first_start,
    foot_down, forest_view, hud, kit_view, lamp_button, lamps, mini_map, money_plate, moving_view,
    officers, on_foot_view, onlookers_view, parts_view, passenger_view, pedestrians, photo,
    poles_view, police_view, props, puffs, purse_view, quality, rider_models, riders_fall,
    riders_view, rocks, runaway_view, settings, settings_page, shake, showers, sign, sky, sound,
    speech_bubble, startle, strays, street_people, textures, theft_view, thrown, town_detail,
    town_look, town_view, travel_view, view, walking, watering_view, weeds, yards_view,
};
pub(crate) use show::{
    banks_view, bounce, cloud_shade, dome, eddies, figure, flora, glow, ground_look, ground_photos,
    horizon, lingers, measured, mirror, mirror_copies, mosque_look, open_water, patch, photos,
    redraw, roof_garden, round, shade, shore, small, smooth, soil_look, soup, tumble, ui,
    vehicle_look, wall_photos, water, waves, wet,
};
pub use show::{bike_mirrors, bike_plate, pitch_view};

pub use show::climbing_view;
pub(crate) use show::country_net;
pub use show::decks_view;
pub use show::foundations;
pub(crate) use show::limb;
pub(crate) use show::pay_button;

pub(crate) use show::goods_look;
pub(crate) use show::lamp_post;
pub(crate) use show::landmark_look;
pub(crate) use show::ministry_look;
pub(crate) use show::village_look;

pub use play::{tired, turbo};
pub use show::groves_view;
pub use show::pylons;
pub use show::tricycle_drivers;
pub use show::wash_button;
pub use show::{focus_view, stand_up, turbo_button};

pub use play::townsfolk;
pub(crate) use show::bones;
pub use show::mud_view;
pub use show::{neighbours, townsfolk_view};

/// What gives the world its solid things at the start, in this order. The physics adds up its forces
/// in the order in which they came, and the last digit of a sum depends on that. Without an order, a
/// plugin that only draws could change a ride.
#[derive(SystemSet, Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) enum Builds {
    Ground,
    Edge,
    Street,
    Power,
    Kiosk,
    Workshop,
    Bench,
    Bike,
}

/// Everything that moves, without anything that draws.
pub struct SimulationPlugin;

impl Plugin for SimulationPlugin {
    fn build(&self, app: &mut App) {
        use Builds::{Bench, Bike, Edge, Ground, Kiosk, Power, Street, Workshop};
        for schedule in [Startup.intern(), travel::MapStage::Now.intern()] {
            let order = (Ground, Edge, Street, Power, Kiosk, Workshop, Bench, Bike).chain();
            app.configure_sets(schedule, order);
        }
        app.add_plugins((
            // One call takes 15 plugins at most.
            (PhysicsPlugins::default(), play::places::PlacesPlugin, bike::BikePlugin),
            (breakage::BreakagePlugin, wares::WaresPlugin),
            client::ClientPlugin,
            edge::EdgePlugin,
            ground::GroundPlugin,
            (hazard::HazardPlugin, headlamp::HeadlampPlugin),
            (parts::PartsPlugin, knock::KnockPlugin, counter::CounterPlugin),
            props::PropsPlugin,
            purse::PursePlugin,
            (rides::RidesPlugin, second_client::SecondClientPlugin),
            runaway::RunawayPlugin,
            (street::StreetPlugin, power::PowerPlugin),
            town::TownPlugin,
            way_home::WayHomePlugin,
            (weather::WeatherPlugin, drenched::DrenchedPlugin, travel::TravelPlugin),
        ))
        .add_plugins((
            (
                on_foot::OnFootPlugin,
                run_over::RunOverPlugin,
                bystanders::BystandersPlugin,
                witnesses::WitnessesPlugin,
            ),
            trunks::TrunksPlugin,
            (busy::BusyPlugin, deep_water::DeepWaterPlugin),
            (drunk::DrunkPlugin, bar::BarPlugin),
            strangers::StrangersPlugin,
            moving::MovingPlugin,
            fallen_poles::FallenPolesPlugin,
            (turbo::TurboPlugin, gearbox::GearboxPlugin, flight::FlightPlugin),
            play::groves::GrovesPlugin,
            (kick::KickPlugin, climbing::ClimbingPlugin),
            (soiled::SoiledPlugin, washing::WashingPlugin, minister::MinisterPlugin),
        ));
        play::one_thread::run_fixed_step_on_one_thread(app);
    }
}

/// Adds every plugin the game needs beyond the platform's defaults.
pub fn add_game_plugins(app: &mut App, store: impl ports::TextStore) {
    app.add_plugins((
        SimulationPlugin,
        view::ViewPlugin,
        (bike_view::BikeViewPlugin, kit_view::KitViewPlugin, bike_mirrors::BikeMirrorsPlugin),
        (bike_motion::BikeMotionPlugin, bike_joined::BikeJoinedPlugin, mud_view::MudViewPlugin),
        (breakage::BreakageViewPlugin, wares::WaresViewPlugin),
        props::PropsViewPlugin,
        hud::HudPlugin,
        (riders::RidersPlugin, rivals::RivalsPlugin, noise::NoisePlugin),
        (
            riders_view::RidersViewPlugin,
            rider_models::RiderModelsPlugin,
            riders_fall::RidersFallPlugin,
            rocks::RocksPlugin,
        ),
        textures::ModelTexturesPlugin,
        (
            on_foot_view::OnFootViewPlugin,
            bar_view::BarViewPlugin,
            thrown::ThrownPlugin,
            floored_view::FlooredViewPlugin,
        ),
        kick_view::KickViewPlugin,
        // One call takes 15 plugins at most.
        (
            (
                runaway_view::RunawayViewPlugin,
                cut::CutPlugin,
                show::hidden_street::HiddenStreetPlugin,
            ),
            (purse_view::PurseViewPlugin, price_tag::PriceTagPlugin, show::asleep::AsleepPlugin),
            parts_view::PartsViewPlugin,
            police::PolicePlugin,
            police_view::PoliceViewPlugin,
            crossing::CrossingPlugin,
            crossing_view::CrossingViewPlugin,
            (walking::WalkingPlugin, startle::StartlePlugin),
            (puffs::PuffsViewPlugin, air_wave::AirWavePlugin),
            (
                driver_view::DriverViewPlugin,
                foot_down::FootDownViewPlugin,
                stand_up::StandUpViewPlugin,
                cabin::CabinPlugin,
            ),
            town_view::TownViewPlugin,
            (
                (cars::CarsPlugin, cars_view::CarsViewPlugin, coats::CoatsPlugin),
                tricycle_drivers::TricycleDriversPlugin,
            ),
            (
                pebbles::PebblesPlugin,
                (
                    weeds::WeedsPlugin,
                    forest_view::ForestViewPlugin,
                    groves_view::GrovesViewPlugin,
                    lingers::LingersPlugin,
                ),
                (cables::CablesPlugin, pitch_view::PitchPlugin),
            ),
            (
                passenger_view::PassengerViewPlugin,
                pillion_view::PillionViewPlugin,
                climbing_view::ClimbingViewPlugin,
            ),
            (chase::ChasePlugin, chase_view::ChaseViewPlugin),
        ),
        (
            (watering::WateringPlugin, watering_view::WateringViewPlugin),
            (theft::TheftPlugin, theft_view::TheftViewPlugin),
            street_people::StreetPeoplePlugin,
            (yards::YardsPlugin, yards_view::YardsViewPlugin, poles_view::PolesViewPlugin),
            moving_view::MovingViewPlugin,
            beyond::BeyondPlugin,
            (
                foundations::FoundationsPlugin,
                decks_view::DecksViewPlugin,
                show::dam_view::DamViewPlugin,
            ),
            strays::StraysPlugin,
            (onlookers::OnlookersPlugin, onlookers_view::OnlookersViewPlugin),
            (townsfolk::TownsfolkPlugin, townsfolk_view::TownsfolkViewPlugin),
            // Without an umbrella, the rain is felt.
            (duck::DuckPlugin, wet_clothes::WetClothesPlugin, minister_view::MinisterViewPlugin),
            (lens_drops::LensDropsPlugin, rain_sign::RainSignPlugin),
        ),
        quality::QualityPlugin::new(store),
    ));
    play::one_thread::run_frames_on_one_thread(app);
}
