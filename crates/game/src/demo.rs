//! `just demo`: the whole game, started at one thing to try, such as a corrupt officer or a crash
//! into a wall. No store build has it: it needs the feature `demo`.
//!
//! A module of [`MODULES`] is a part of the game, and a unit is one thing to try in it. To add one,
//! add a line to the file of its module: `just demo` then lists it. A unit changes the [`Scene`],
//! adds what it needs to the app, or both.
//!
//! A demo reads the settings of the player and never writes them. It neither reads nor writes the
//! saved money and the rest of a real game.

use benskin_sim::seeds::Seeds;
use bevy::{
    app::MainScheduleOrder, ecs::schedule::ScheduleLabel, prelude::*, window::PrimaryWindow,
};

use benskin_sim::region::Region;

use crate::{
    adapters::{MemoryStore, platform_store},
    app,
    ports::TextStore,
};

mod bar;
mod bike;
mod clients;
mod command;
mod crash;
mod fish;
mod map;
mod place;
mod police;
mod ready;
mod scene;
mod street;
#[cfg(test)]
mod tests;
mod theft;
mod travel;
mod weather;

use command::{Command, read};
use scene::{Scene, set};

/// The settings of the player that a demo starts with.
const SETTINGS: [&str; 4] = ["quality", "look", "controls", "settings"];

/// A part of the game.
struct Module {
    name: &'static str,
    what: &'static str,
    units: &'static [Unit],
}

/// One thing to try.
struct Unit {
    name: &'static str,
    what: &'static str,
    /// Prepares it, before the options of the command line change the scene.
    stage: fn(&mut App, &mut Scene),
}

const fn unit(name: &'static str, what: &'static str, stage: fn(&mut App, &mut Scene)) -> Unit {
    Unit { name, what, stage }
}

/// Everything that `just demo` can show.
const MODULES: &[Module] = &[
    Module {
        name: "animal",
        what: "Animals who attack, flee or make friends",
        units: street::ANIMALS,
    },
    Module { name: "bar", what: "The driver visits a bar", units: bar::UNITS },
    Module { name: "bike", what: "Broken parts and things on the bike", units: bike::UNITS },
    Module { name: "client", what: "Who rides or waits", units: clients::UNITS },
    Module { name: "crash", what: "The bike rides into something by itself", units: crash::UNITS },
    Module { name: "crossing", what: "Who crosses the street", units: street::CROSSINGS },
    Module { name: "fish", what: "The former minister in the river", units: fish::UNITS },
    Module { name: "map", what: "The large map of the country", units: map::UNITS },
    Module { name: "people", what: "Those who live in the town", units: street::PEOPLE },
    Module { name: "place", what: "Where the ride starts", units: place::UNITS },
    Module { name: "police", what: "A check, 60 m ahead", units: police::UNITS },
    Module { name: "theft", what: "The bike is parked, and a thief comes", units: theft::UNITS },
    Module { name: "traffic", what: "Others on the road", units: street::TRAFFIC },
    Module { name: "travel", what: "From one map to the next", units: travel::UNITS },
    Module { name: "weather", what: "The sky and the ground", units: weather::UNITS },
];

/// Runs once, when everything of the start is there and before the first frame.
#[derive(ScheduleLabel, Debug, Clone, PartialEq, Eq, Hash)]
struct Stage;

/// Reads the command line, then lists what there is or starts the game.
#[must_use]
pub fn main() -> AppExit {
    #[cfg(all(target_os = "linux", target_env = "gnu"))]
    crate::adapters::give_back_freed_memory();
    let words: Vec<_> = std::env::args().skip(1).collect();
    match read(&words) {
        Ok(Command::Tell(text)) => {
            println!("{text}");
            AppExit::Success
        }
        Ok(Command::Show { name, unit, options }) => {
            let store = |name: &str| copy_of(name, options.tier.map(|tier| tier.name()));
            let mut app = app::build(store);
            if let Some(platform) = options.platform {
                app.world_mut().resource_mut::<crate::quality::QualityChoice>().platform = platform;
            }
            if let Some(sharpness) = options.sharpness {
                app.insert_resource(sharpness);
            }
            stage(&mut app, unit, options.map, |scene| options.change(scene));
            app.add_systems(
                Startup,
                move |mut window: Single<&mut Window, With<PrimaryWindow>>| {
                    window.title = format!("Benskin demo: {name}");
                    if let Some((wide, high)) = std::env::var("BENSKIN_SIZE").ok().and_then(|it| {
                        let (wide, high) = it.split_once('x')?;
                        Some((wide.parse().ok()?, high.parse().ok()?))
                    }) {
                        window.present_mode = bevy::window::PresentMode::AutoNoVsync;
                        window.resolution.set_physical_resolution(wide, high);
                    }
                },
            );
            app.add_plugins((
                bevy::render::diagnostic::RenderDiagnosticsPlugin,
                crate::probe::PassesPlugin,
            ));
            if let Some(picture) = options.picture {
                picture.plan(&mut app);
            }
            app.run()
        }
        Err(refusal) => {
            eprintln!("{refusal}");
            AppExit::error()
        }
    }
}

/// Adds the unit to a game, once `change` had its say about the scene.
fn stage(app: &mut App, unit: &Unit, region: Option<Region>, change: impl FnOnce(&mut Scene)) {
    app.init_schedule(Stage);
    app.world_mut().resource_mut::<MainScheduleOrder>().insert_startup_after(PostStartup, Stage);
    ready::add(app);
    let mut scene = Scene { region: region.unwrap_or_default(), ..default() };
    // The unit fills the empty street, so it comes after.
    scene::empty_the_street(app);
    (unit.stage)(app, &mut scene);
    change(&mut scene);
    scene::add(app, scene);
    app.add_systems(Stage, set.before(AfterTheScene));
}

/// What a unit does in [`Stage`] once the scene is set.
#[derive(SystemSet, Debug, Clone, PartialEq, Eq, Hash)]
struct AfterTheScene;

/// The settings of the player, in memory. Everything else starts empty, as in a new game. Without
/// a saved tier, the game would first ask for one. The seed is the one of the standard game, so that
/// two pictures of the same thing still compare.
fn copy_of(name: &str, tier: Option<&str>) -> MemoryStore {
    let store = MemoryStore::default();
    let saved = SETTINGS.contains(&name).then(|| platform_store(name).load()).flatten();
    let usual = || match name {
        "quality" => Some(scene::usual_tier().name().to_owned()),
        "seed" => Some(Seeds::STANDARD.to_text()),
        _ => None,
    };
    let asked = tier.filter(|_| name == "quality").map(str::to_owned);
    if let Some(text) = asked.or(saved).or_else(usual) {
        // Nothing can go wrong in memory.
        let _ = store.save(&text);
    }
    store
}
