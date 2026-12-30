//! Everything the player sees and presses.

use avian3d::prelude::TransformInterpolation;
use benskin_sim::relief::Surface;
use benskin_streaming::plugin::StreamingPlugin;
use bevy::prelude::*;

use crate::{
    banks_view::BanksViewPlugin,
    bike::Motorbike,
    bindings::Bindings,
    breakage::HitAt,
    bumps_view,
    camera::CameraMode,
    crossing::Crosser,
    edge::Bank,
    folds::FoldsPlugin,
    ground_look::{self, surface_color},
    ground_photos::GroundPhotosPlugin,
    hazard::{self, Goat},
    look::{Captured, Device, Look as CameraLook, LookInput, LookSettings},
    onlookers::Watches,
    photo,
    quality::QualityChoice,
    riders::TaxiLook,
    runaway::Runner,
    settings_page::{self, PageInput},
    show::bloom::BloomPlugin,
    show::{
        draw_order::DrawOrderPlugin, dry_ground::DryGroundPlugin, dull_light::DullLightPlugin,
        engine_paint::EnginePaintPlugin, hard_edges::HardEdgesPlugin, plain_film::PlainFilmPlugin,
        shared_note::SharedNotePlugin, smaller_picture::SmallerPicturePlugin,
    },
    sky::SkyPlugin,
    small::SmallPlugin,
    textures::TextureTier,
    travel::{MakesAhead, MapStage, OnEachMap},
    water::{self, Pool, WaterPlugin},
    way_home::WalksHome,
    wet::{self, Wet, WetPlugin},
};

mod ahead;
mod blocks;
mod camera;
mod dressing;
mod far_look;
mod ground_mesh;
mod hanging_edge;
mod input;
mod joined;
mod jolt;
mod leaps;
mod looks;
mod mouse;
mod seen_ground;
mod smooth_ground;

use ahead::{see_as_far_as_the_level, shape_the_roads_ahead};
pub(crate) use camera::follow;
use camera::{look_around, spawn_camera};
use dressing::{dress_the_ground, dress_the_map, prepare_the_ground};
use far_look::join_the_far_look;
pub(crate) use ground_mesh::{earth_mesh, hill_slope, show_slope};
pub(crate) use hanging_edge::{curved_borders, hang};
#[cfg(test)]
pub(crate) use input::keyboard_controls;
use input::{WasUsed, read_input};
use joined::{Making, join_the_distance, join_the_outlines};
pub(crate) use looks::{SHORE, body_mesh, matte, painted};
use looks::{add_look, dress_clients, dress_puddles, pool};
pub(crate) use seen_ground::SeenGround;

// The approved colours, from `style/palette.toml` in the `benskin-assets` repository.
pub(crate) const RIPE_PLANTAIN: Color = Color::srgb_u8(0xe8, 0xb6, 0x2c);
pub(crate) const BIKE_RED: Color = Color::srgb_u8(0xc8, 0x36, 0x2b);
/// The shirt of an officer, in boxes.
pub(crate) const UNIFORM: Color = Color::srgb_u8(0x2f, 0x62, 0xa8);
pub(crate) const SKIN: Color = Color::srgb_u8(0x5a, 0x3a, 0x28);
pub(crate) const SHEET_METAL: Color = Color::srgb_u8(0x9f, 0xa8, 0xab);
pub(crate) const CHARCOAL: Color = Color::srgb_u8(0x1e, 0x1b, 0x1a);
pub(crate) const CREAM: Color = Color::srgb_u8(0xea, 0xdf, 0xc8);
/// Taller than the client behind, so the camera sees both.
pub(crate) const DRIVER_SIZE: Vec3 = Vec3::new(0.45, 1.15, 0.4);
/// How rough dry ground is, from 0 for a mirror to 1.
pub(crate) const DRY_ROUGHNESS: f32 = 1.0;

/// What covers the ground: the weather makes it darker and shinier.
#[derive(Resource)]
pub(crate) struct Earth(pub(crate) Handle<Wet>);

/// How every puddle looks.
#[derive(Resource)]
pub(crate) struct Pools {
    mesh: Handle<Mesh>,
    pub(crate) material: Handle<Pool>,
}

/// Camera, grey-box shapes and the controls of keyboard, mouse and gamepad.
pub struct ViewPlugin;

impl Plugin for ViewPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins((WetPlugin, WaterPlugin, BanksViewPlugin, leaps::LeapsPlugin));
        // The game moves these 64 times a second. In between, a fast screen would show them standing
        // still. Outside the fixed steps, their `Transform` is now where the player sees them, and
        // the next step may undo whatever is written to it there.
        app.register_required_components::<Motorbike, TransformInterpolation>()
            .register_required_components::<Crosser, TransformInterpolation>()
            .register_required_components::<Goat, TransformInterpolation>()
            .register_required_components::<HitAt, TransformInterpolation>()
            .register_required_components::<Runner, TransformInterpolation>()
            .register_required_components::<Watches, TransformInterpolation>()
            .register_required_components::<WalksHome, TransformInterpolation>()
            .register_required_components::<TaxiLook, TransformInterpolation>();
        let world = app.world_mut();
        let earth = StandardMaterial { perceptual_roughness: DRY_ROUGHNESS, ..matte(Color::WHITE) };
        let earth = wet::dry(earth, ground_look::palette());
        let earth = world.resource_mut::<Assets<Wet>>().add(earth);
        let puddle = world.resource_mut::<Assets<Pool>>().add(water::pool());
        let pool = world.resource_mut::<Assets<Mesh>>().add(pool(hazard::PUDDLE_SIZE));
        app.insert_resource(Earth(earth))
            .insert_resource(Pools { mesh: pool, material: puddle })
            .add_plugins(StreamingPlugin::<StandardMaterial>::new(TextureTier::Low.config()))
            .init_resource::<CameraLook>()
            .init_resource::<Making>()
            .init_resource::<far_look::Memory>()
            .init_resource::<CameraMode>()
            .init_resource::<LookInput>()
            .init_resource::<LookSettings>()
            .init_resource::<Device>()
            .init_resource::<Bindings>()
            .init_resource::<Captured>()
            .init_resource::<WasUsed>()
            .add_plugins((
                SkyPlugin,
                GroundPhotosPlugin,
                HardEdgesPlugin,
                PlainFilmPlugin,
                DullLightPlugin,
                (SmallerPicturePlugin, SharedNotePlugin),
                (FoldsPlugin, BloomPlugin),
                (DrawOrderPlugin, DryGroundPlugin, EnginePaintPlugin),
            ))
            .init_resource::<jolt::Jolt>()
            .add_systems(Startup, spawn_camera)
            .add_systems(
                PreUpdate,
                (read_input.run_if(settings_page::riding), mouse::share_with_the_page)
                    .chain()
                    .after(bevy::input::InputSystems)
                    .after(PageInput),
            )
            .makes_ahead::<dressing::FarGrounds>()
            .makes_ahead::<ground_look::Covers>()
            .makes_ahead::<dressing::FirstGround>()
            .on_each_map(MapStage::After, || {
                (dress_the_map, dressing::bring_the_first_ground, ground_look::cover_the_ground)
            })
            .add_systems(
                Update,
                (
                    (
                        prepare_the_ground,
                        dress_the_ground,
                        see_as_far_as_the_level
                            .run_if(resource_exists_and_changed::<QualityChoice>),
                        shape_the_roads_ahead,
                        join_the_far_look,
                        join_the_outlines,
                        join_the_distance,
                    )
                        .chain(),
                    (dress_clients, dress_puddles, bumps_view::dress),
                    (jolt::feel, look_around, follow.run_if(not(photo::takes_pictures))).chain(),
                ),
            );

        app.add_plugins(SmallPlugin);
        let boxed = Cuboid::from_size;
        add_look::<Bank>(app, boxed(Vec3::ONE), surface_color(Surface::RedEarth));
    }
}

#[cfg(test)]
mod tests;
