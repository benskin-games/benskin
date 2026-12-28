use std::{
    collections::{HashMap, HashSet},
    f32::consts::PI,
    time::Duration,
};

use avian3d::prelude::Collider;
use benskin_sim::region::Region;
use benskin_sim::{
    map::{Area, BumpKind},
    parts::{Broken, Part},
    relief::Hole,
    riding::{ACCELERATION, TOP_SPEED},
    weather::{Sky, Weather},
};
use bevy::{
    camera::{Exposure, visibility::VisibilityRange},
    input::{
        InputPlugin,
        touch::{TouchInput, TouchPhase},
    },
    mesh::VertexAttributeValues,
    render::view::Tonemapping,
    time::TimeUpdateStrategy,
    window::{PrimaryWindow, WindowResolution},
};

use super::*;
use super::{
    dressing::Dressing,
    ground_mesh::{
        MIDDLE, NEAR, NEAR_REACH, NEAR_ROAD, OUT_OF_SIGHT, SKIRT, STEEPEST_SHOWN, shown_normal,
    },
    input::keyboard_controls,
};
use crate::{
    banks_view::BesideWater,
    bike::{self, Bike, Controls},
    bindings::{Bindings, SLOW_THROTTLE},
    bounce,
    bumps::Bump,
    daylight::{MORNING, NIGHT},
    glow::Hue,
    ground::{Ground, Road, Shape, Town, Yards},
    lamps::{self, HEADLAMP_POWER},
    show::beams::Beam,
    street,
    touch::Halves,
    travel,
    weather::Day,
};

mod ahead;
mod colours;
mod far_look;
mod input;
mod light;
mod seen;
mod shape;

/// The street with everything that the player sees, in the morning.
fn dressed_street() -> App {
    dressed_street_at(MORNING)
}

fn dressed_street_at(hour: f32) -> App {
    dressed_street_of(Region::LargeTown, hour)
}

/// The same on the map of this region.
fn dressed_street_of(region: Region, hour: f32) -> App {
    let mut app = App::new();
    app.init_resource::<Assets<Mesh>>().init_resource::<Assets<StandardMaterial>>();
    app.add_plugins((MinimalPlugins, TransformPlugin, InputPlugin))
        .add_plugins((crate::SimulationPlugin, ViewPlugin))
        .insert_resource(Day::under(Sky::always(Weather::Dry)).at_hour(hour))
        .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_micros(15_625)));
    if region != Region::LargeTown {
        travel::start_on(&mut app, region);
    }
    app.finish();
    app.cleanup();
    go_to(&mut app, 0.0, 0.0);
    app
}

/// Places all over the map: streets, crossings, a yard and the road out.
const PLACES: [(f32, f32); 43] = [
    (0.0, 0.0),
    (0.0, 90.0),
    (0.0, -30.0),
    (3.0, -68.0),
    (0.0, -150.0),
    (0.0, -161.0),
    (0.0, -320.0),
    (0.0, -850.0),
    (24.0, -150.0),
    (60.0, 90.0),
    (120.0, -70.0),
    (-120.0, 90.0),
    (-180.0, -150.0),
    (60.0, 20.0),
    // Between the winding lanes, and in the grid.
    (-306.0, -10.0),
    (-374.0, 100.0),
    (320.0, -30.0),
    (360.0, 30.0),
    // Both ends of the main street, the market, the bus station and the housing estate.
    (0.0, 297.0),
    (0.0, -863.0),
    (0.0, 430.0),
    (0.0, -1010.0),
    (760.0, -470.0),
    // The newer quarters: the hill, the university, the ministries, the factories, the stadium,
    // the plantations and the village of the fishermen.
    (-190.0, -540.0),
    (-350.0, -760.0),
    // In front of the faculty, among the lecture halls, and where the students live.
    (-390.0, -882.0),
    (-428.0, -960.0),
    (-316.0, -904.0),
    (400.0, -470.0),
    (400.0, -830.0),
    // In front of the stadium, on its pitch, and among the traders of its market.
    (400.0, 374.0),
    (472.0, 392.0),
    (400.0, 445.0),
    (-310.0, 330.0),
    (520.0, 690.0),
    // The bridge of stone over the large river, a bridge over the brook, and the beach.
    (-408.0, 427.0),
    (-87.0, -650.0),
    (0.0, 672.0),
    // The quarters in the east: the hospital, the mosque, the port, the quarry, the scrapyards.
    (995.6, -250.4),
    (861.9, 153.4),
    (1000.0, 650.0),
    (1002.0, -1001.9),
    (897.5, -876.0),
];

/// For so many frames in a row, no ground is still to come: the camera stands still by then.
const SETTLED: u16 = 60;

/// Puts the bike there, and waits until the ground around it shows itself.
fn go_to(app: &mut App, x: f32, z: f32) {
    app.update();
    for _ in 0..3 {
        let height = app.world().resource::<Shape>().0.height(x, z) + 0.6;
        let world = app.world_mut();
        let bike = world.query_filtered::<Entity, With<Bike>>().single(world).unwrap();
        // The smoothing may take it back to where the physics left it.
        let mut bike = world.entity_mut(bike);
        bike.remove_with_requires::<TransformInterpolation>();
        bike.get_mut::<Transform>().unwrap().translation = Vec3::new(x, height, z);
        app.update();
    }
    let world = app.world_mut();
    let mut waiting = world.query::<&Dressing>();
    // The camera follows the bike for some frames, and more ground can appear in each of them.
    let mut quiet = 0;
    for _ in 0..5_000 {
        let is_coming = waiting.iter(app.world()).next().is_some()
            || app.world().resource::<Making>().0.is_some()
            || app.world().resource::<super::far_look::Memory>().is_making();
        quiet = if is_coming { 0 } else { quiet + 1 };
        if quiet > SETTLED {
            return;
        }
        std::thread::sleep(Duration::from_millis(1));
        app.update();
    }
    panic!("the ground around {x}, {z} never shows itself");
}

fn triangles(mesh: &Mesh) -> Vec<Triangle3d> {
    mesh.triangles().unwrap().collect()
}

/// A mesh, where it is, and from how far the camera sees it. Without a range, it always does.
type Drawn = (Vec3, Option<VisibilityRange>, Vec<Triangle3d>);

/// Which meshes a test looks at.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Which {
    All,
    /// The banks and the water of the rivers and of the sea.
    BanksAndWater,
    /// The ground without them: the squares with water have other ground.
    Ground,
}

/// Every mesh that is not hidden, or only the ones of the ground.
fn drawn(app: &mut App, which: Which) -> Vec<Drawn> {
    let world = app.world_mut();
    let mut hidden = world.query::<(&Visibility, &Children)>();
    let hidden = hidden.iter(world).filter(|(it, _)| **it == Visibility::Hidden);
    let hidden: HashSet<Entity> = hidden.flat_map(|(_, its)| its.iter()).collect();
    let mut looks = world.query::<(
        (Entity, &GlobalTransform),
        &Mesh3d,
        Option<&MeshMaterial3d<Wet>>,
        Option<&VisibilityRange>,
        Option<&Visibility>,
        Has<Bump>,
        Has<BesideWater>,
        Option<&Name>,
    )>();
    let meshes = world.resource::<Assets<Mesh>>();
    let earth = &world.resource::<Earth>().0;
    looks
        .iter(world)
        .filter(|((it, _), .., visibility, _, is_beside_water, name)| {
            // The game joins the far banks that its own camera sees in one mesh, and hides each of them.
            // A test looks from other places too, so it counts each one by its range instead.
            let is_joined = name.is_some_and(|it| it.as_str() == "Banks from far");
            let is_one_bank = which == Which::BanksAndWater && *is_beside_water && !is_joined;
            let is_out = *visibility == Some(&Visibility::Hidden) && !is_one_bank;
            let is_twice = which == Which::BanksAndWater && is_joined;
            !is_out && !is_twice && !hidden.contains(it)
        })
        // A hump of asphalt has the material of the ground, and stands on it.
        .filter(|(_, _, material, .., is_bump, is_beside_water, _)| {
            let is_ground = !is_bump && material.is_some_and(|it| it.0 == *earth);
            match which {
                Which::All => true,
                Which::BanksAndWater => *is_beside_water,
                Which::Ground => is_ground && !is_beside_water,
            }
        })
        .map(|((_, place), mesh, _, range, ..)| {
            (place.translation(), range.cloned(), triangles(meshes.get(&mesh.0).unwrap()))
        })
        .collect()
}

fn drawn_ground(app: &mut App) -> Vec<Drawn> {
    drawn(app, Which::Ground)
}

fn is_shown((place, range, _): &Drawn, camera: Vec3) -> bool {
    range.as_ref().is_none_or(|range| range.is_visible_at_all(camera.distance(*place)))
}
