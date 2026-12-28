//! Looks at the models of the other riders: who rides, what they carry and what their arms say.

use std::time::{Duration, Instant};

use benskin::{
    SimulationPlugin,
    bike::Controls,
    client::Passenger,
    ground::Shape,
    quality::QualityChoice,
    rider_models::RiderModelsPlugin,
    riders::{OtherRider, RidersPlugin, Traffic, the_same_way},
    riders_view::RidersViewPlugin,
    view::ViewPlugin,
    walking::{Model, Shown, StandIn, WalkingPlugin},
};
use benskin_sim::{
    quality::{Platform, Quality},
    relief::Relief,
    traffic::Manner,
};
use bevy::{
    log::LogPlugin,
    prelude::*,
    render::{RenderPlugin, settings::WgpuSettings},
    time::TimeUpdateStrategy,
    winit::WinitPlugin,
};

const LONGEST_LOAD: Duration = Duration::from_secs(60);
/// The rider starts just ahead of the player, who stands still.
const AHEAD: f32 = -4.0;

/// Flat ground with this one rider, but no window and no graphics card.
fn game(asset_folder: &str, manner: Manner) -> (App, Entity) {
    let mut app = App::new();
    app.add_plugins((
        DefaultPlugins
            .set(AssetPlugin { file_path: asset_folder.into(), ..default() })
            .set(RenderPlugin {
                render_creation: WgpuSettings { backends: None, ..default() }.into(),
                ..default()
            })
            .disable::<WinitPlugin>()
            .disable::<LogPlugin>(),
        SimulationPlugin,
        ViewPlugin,
        RidersPlugin,
        RidersViewPlugin,
        WalkingPlugin,
        RiderModelsPlugin,
    ))
    .insert_resource(Traffic::EMPTY)
    .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::ZERO))
    .insert_resource(Shape(Relief::flat()))
    .insert_resource(Controls { throttle: 0.0, steer: 0.0 });
    app.finish();
    app.cleanup();
    app.update();
    let rider = the_same_way(&Shape(Relief::flat()), manner, 1, 0, AHEAD);
    let rider = app.world_mut().spawn(rider).id();
    (app, rider)
}

/// The same once everyone on this bike has their model. No time passed until then.
fn loaded(manner: Manner) -> (App, Entity) {
    let (mut app, rider) = game("assets", manner);
    let start = Instant::now();
    while models(&app, rider).is_empty() || !models(&app, rider).iter().all(|it| it.1) {
        assert!(start.elapsed() < LONGEST_LOAD, "a model never came");
        app.update();
    }
    app.insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(16)));
    app.update();
    app.update();
    (app, rider)
}

/// The models of a rider, and whether each one is there.
fn models(app: &App, rider: Entity) -> Vec<(Model, bool)> {
    let world = app.world();
    let children = world.get::<Children>(rider).into_iter().flatten();
    children
        .filter_map(|&it| Some((*world.get::<Model>(it)?, world.entity(it).contains::<Shown>())))
        .collect()
}

/// Whether the boxes and the models of a rider can be seen.
fn looks(app: &App, rider: Entity) -> (bool, bool) {
    let world = app.world();
    let seen = |is_box: bool| {
        world.get::<Children>(rider).into_iter().flatten().any(|&it| {
            let it = world.entity(it);
            let is_kind = if is_box { it.contains::<StandIn>() } else { it.contains::<Model>() };
            is_kind && it.get::<Visibility>() != Some(&Visibility::Hidden)
        })
    };
    (seen(true), seen(false))
}

/// Where a bone of the rider is, from the middle of the bike, which goes towards `-z`.
fn bone(app: &mut App, rider: Entity, name: &str) -> Option<Vec3> {
    let world = app.world_mut();
    let mut children = world.query::<&Children>();
    let mut parts = world.query::<(&Name, &GlobalTransform)>();
    let place = children
        .query(world)
        .iter_descendants(rider)
        .filter_map(|part| parts.get(world, part).ok())
        .find(|(it, _)| it.as_str() == format!("mixamorig:{name}"))
        .map(|(_, place)| place.translation())?;
    let bike = world.get::<GlobalTransform>(rider)?;
    Some(bike.affine().inverse().transform_point3(place))
}

/// How far the last bone of the fingers is from the wrist, for each hand.
fn reach(app: &mut App, rider: Entity) -> Option<[f32; 2]> {
    let mut from_wrist = |side: &str| {
        let wrist = bone(app, rider, &format!("{side}Hand"))?;
        Some(wrist.distance(bone(app, rider, &format!("{side}Fingers3"))?))
    };
    Some([from_wrist("Left")?, from_wrist("Right")?])
}

#[test]
fn a_rider_sits_on_the_bike_with_both_hands_on_the_handlebar() {
    let (mut app, rider) = loaded(Manner::Ordinary);
    assert_eq!(looks(&app, rider), (false, true), "the model takes the place of the boxes");
    let [left, right] = ["LeftHand", "RightHand"].map(|hand| bone(&mut app, rider, hand).unwrap());
    let hips = bone(&mut app, rider, "Hips").unwrap();
    assert!(left.x < -0.2 && right.x > 0.2, "{left} and {right}");
    assert!(
        (left.y - right.y).abs() < 0.1 && left.z < hips.z - 0.2,
        "{left} and {right}, hips {hips}"
    );
}

#[test]
fn an_arm_shows_what_a_rider_is_about_to_do() {
    let (mut app, rider) = loaded(Manner::ThreeClients);
    let closed = reach(&mut app, rider).expect("fingers");
    for _ in 0..1500 {
        app.update();
        let signals = app.world().get::<OtherRider>(rider).unwrap().signals();
        let hands = ["LeftHand", "RightHand"].map(|hand| bone(&mut app, rider, hand).unwrap());
        let head = bone(&mut app, rider, "Head").unwrap();
        let is_out = hands.iter().any(|hand| hand.x.abs() > 0.65);
        let is_up = hands.iter().any(|hand| hand.y > head.y + 0.1);
        if signals.arm_out.is_some() && is_out || signals.arm_up && is_up {
            let open = reach(&mut app, rider).expect("fingers");
            assert!(
                (0..2).any(|hand| open[hand] > closed[hand] + 0.01),
                "a hand that signals is open: {closed:?} on the handlebar, {open:?} now"
            );
            return;
        }
        let has_signal = signals.arm_out.is_some() || signals.arm_up;
        assert!(has_signal || !(is_out || is_up), "an arm moves without a signal");
    }
    panic!("no signal in 24 seconds");
}

#[test]
fn the_loads_are_people_and_a_goat() {
    let (app, rider) = loaded(Manner::ThreeClients);
    let clients = models(&app, rider).into_iter().filter(|(it, _)| {
        matches!(
            it,
            Model::Passenger(
                Passenger::LateStudent | Passenger::Grandfather | Passenger::GoatOwner
            )
        )
    });
    assert_eq!(clients.count(), 3);
    let (app, rider) = loaded(Manner::WithGoat);
    assert!(models(&app, rider).iter().any(|(it, _)| *it == Model::Goat));
}

#[test]
fn on_a_slow_phone_three_clients_stay_boxes() {
    let (mut app, rider) = loaded(Manner::ThreeClients);
    app.insert_resource(QualityChoice { tier: Quality::Low, platform: Platform::Phone });
    for _ in 0..3 {
        app.update();
    }
    assert_eq!(looks(&app, rider), (true, false));
}

/// The mesh that stands in for the models of a rider.
fn stand_in(app: &App, rider: Entity) -> Option<&Mesh> {
    let world = app.world();
    let shape = world.get::<Children>(rider)?.iter().find(|&it| world.get::<StandIn>(it).is_some());
    world.resource::<Assets<Mesh>>().get(&world.get::<Mesh3d>(shape?)?.0)
}

#[test]
fn far_away_a_rider_is_a_still_copy_of_the_same_people() {
    for (manner, people) in [(Manner::Ordinary, 1), (Manner::ThreeClients, 4)] {
        let (mut app, rider) = game("assets", manner);
        app.update();
        let soft = stand_in(&app, rider).unwrap().count_vertices();
        let start = Instant::now();
        while stand_in(&app, rider).unwrap().count_vertices() == soft {
            assert!(start.elapsed() < LONGEST_LOAD, "the still copy never came");
            app.update();
        }
        let mesh = stand_in(&app, rider).unwrap();
        let corners = mesh.attribute(Mesh::ATTRIBUTE_POSITION).unwrap().as_float3().unwrap();
        let widest = corners.iter().map(|it| it[0].abs()).fold(0.0, f32::max);
        // In their file, everyone stretches out their arms, 0.8 m to each side.
        assert!((0.25..0.6).contains(&widest), "{manner:?}: {widest} m to the side");
        let top = corners.iter().map(|it| it[1]).fold(0.0, f32::max);
        assert!((0.9..1.6).contains(&top), "{manner:?}: {top} m above the middle of the bike");
        let triangles = mesh.triangles().unwrap().count();
        assert!(triangles < 1_800 + people * 1_500, "{manner:?}: {triangles} triangles");
    }
}

#[test]
fn without_the_files_the_boxes_stay() {
    let (mut app, rider) = game("no-such-folder", Manner::Ordinary);
    let start = Instant::now();
    while start.elapsed() < Duration::from_secs(2) {
        app.update();
    }
    assert_eq!(looks(&app, rider), (true, false));
}

/// Whether both arms of a rider whom the player can see point straight to the sides, as in the file
/// before a clip moves them.
fn is_stretched_out(app: &mut App, rider: Entity) -> bool {
    let world = app.world();
    let children = world.get::<Children>(rider).into_iter().flatten();
    let is_seen = children.into_iter().any(|&it| {
        matches!(world.get::<Model>(it), Some(Model::Rider(_)))
            && world.get::<InheritedVisibility>(it).is_some_and(|look| look.get())
    });
    let hands = ["LeftHand", "RightHand"].map(|hand| bone(app, rider, hand));
    is_seen && hands.iter().all(|hand| hand.is_some_and(|hand| hand.x.abs() > 0.5))
}

/// How many frames show this rider with their arms stretched out. They come next to the player once
/// their model is there, and the level changes in the frame that `new_level` names.
fn frames_stretched_out(levels: [QualityChoice; 2], new_level: u32) -> u32 {
    let (mut app, rider) = game("assets", Manner::Ordinary);
    let (start, mut after, mut count) = (Instant::now(), 0, 0);
    for frame in 0.. {
        if frame == 0 || frame == new_level {
            app.insert_resource(levels[usize::from(frame == new_level)]);
        }
        app.update();
        count += u32::from(is_stretched_out(&mut app, rider));
        let is_there = models(&app, rider).iter().any(|it| it.1);
        after += u32::from(is_there && frame > new_level);
        if after == 10 {
            let place = app.world().get::<Transform>(rider).copied().unwrap_or_default();
            let next_to_the_player =
                place.with_translation(Vec3::new(1.5, place.translation.y, 2.0));
            app.world_mut().entity_mut(rider).insert(next_to_the_player);
        }
        if after == 60 {
            break;
        }
        assert!(start.elapsed() < LONGEST_LOAD, "a model never came");
    }
    assert_eq!(looks(&app, rider), (false, true), "the player sees the model");
    count
}

/// What the streaming of large textures does: late in a frame, it writes to everything that has a mesh.
#[derive(Component)]
struct Written;

fn write_to_each_shape(mut commands: Commands, shapes: Query<Entity, With<Mesh3d>>) {
    shapes.iter().for_each(|shape| _ = commands.entity(shape).insert(Written));
}

#[test]
fn whoever_sat_for_a_still_copy_goes_after_all_others_wrote_to_them() {
    let (mut app, rider) = game("assets", Manner::ThreeClients);
    app.add_systems(PostUpdate, write_to_each_shape.after(TransformSystems::Propagate));
    app.update();
    let soft = stand_in(&app, rider).unwrap().count_vertices();
    let start = Instant::now();
    while stand_in(&app, rider).unwrap().count_vertices() == soft {
        assert!(start.elapsed() < LONGEST_LOAD, "the still copy never came");
        app.update();
    }
}

#[test]
fn nobody_ever_sees_a_rider_with_arms_stretched_out() {
    let low = QualityChoice { tier: Quality::Low, platform: Platform::Browser };
    let high = QualityChoice { tier: Quality::High, platform: Platform::Computer };
    // The player may choose the level while the models load, or later.
    for (levels, new_level) in [
        ([high, high], 0),
        ([low, low], 0),
        ([high, low], 3),
        ([high, low], 30),
        ([low, high], 30),
        ([high, low], 300),
    ] {
        let frames = frames_stretched_out(levels, new_level);
        assert_eq!(frames, 0, "{levels:?}, after {new_level} frames");
    }
}
