//! From `Level::Strong` up, smooth things mirror the real street: a small camera next to the player
//! draws one side of the picture in each frame, all around.
//!
//! The soft copies for rough things stay painted.

use benskin_sim::quality::Level;
use bevy::{
    camera::{RenderTarget, visibility::RenderLayers},
    core_pipeline::tonemapping::{DebandDither, Tonemapping},
    prelude::*,
    render::{
        extract_resource::ExtractResourcePlugin,
        render_resource::{TextureFormatFeatureFlags, TextureUsages},
        renderer::RenderAdapter,
    },
};

use super::{
    Bounce,
    copying::{self, Paint, Side},
    shiny::{self, FORMAT, SIDE},
};
use crate::{
    mirror::Eye,
    on_foot::Player,
    quality::{self, QualityChoice},
    sky::StreetLight,
    travel::Stays,
};

/// How high above the player's middle the camera is, in metres: about where the tank and the glass
/// of a car mirror from.
const HIGH: f32 = 0.6;
/// What is this close to the camera is the player, in metres. It would cover the street.
const PLAYER: f32 = 1.8;
/// The camera draws this many times the pixels of the sharpest copy, which smooths the edges.
const FINER: u32 = 2;
/// The sides it draws, by their number in the picture, with the way to look and the way up. The
/// picture is turned over along `z`, as the engine reads it.
const SIDES: [(u32, Vec3, Vec3); 6] = [
    (0, Vec3::X, Vec3::Y),
    (4, Vec3::NEG_Z, Vec3::Y),
    (1, Vec3::NEG_X, Vec3::Y),
    (5, Vec3::Z, Vec3::Y),
    (2, Vec3::Y, Vec3::Z),
    (3, Vec3::NEG_Y, Vec3::NEG_Z),
];

/// The small camera that looks around for smooth things.
#[derive(Component)]
#[require(Stays)]
pub(crate) struct LooksAround;

/// Lets smooth things mirror the real street.
pub(crate) struct MirrorsTheStreet;

impl Plugin for MirrorsTheStreet {
    fn build(&self, app: &mut App) {
        app.init_resource::<Paint>()
            .init_resource::<Side>()
            .add_systems(Update, look_around.after(super::light_from_below));
        // A test has nothing to draw with.
        if app.world().contains_resource::<Assets<Shader>>() {
            app.add_plugins((
                ExtractResourcePlugin::<Paint>::default(),
                ExtractResourcePlugin::<Side>::default(),
            ));
            copying::add_to(app);
        }
    }
}

/// Whether this graphics chip can draw into the picture and read it smoothly.
pub(super) fn is_possible(chip: Option<&RenderAdapter>) -> bool {
    chip.is_some_and(|chip| {
        let can = chip.get_texture_format_features(FORMAT);
        can.allowed_usages.contains(TextureUsages::RENDER_ATTACHMENT)
            && can.flags.contains(TextureFormatFeatureFlags::FILTERABLE)
    })
}

/// Whether something this large, so far away, is the player or what the player carries.
pub(crate) fn is_the_player(size: f32, distance: f32) -> bool {
    distance < PLAYER && size < 2.0 * PLAYER
}

fn spawn(commands: &mut Commands, seen: Handle<Image>) {
    commands.spawn((
        Name::new("Camera that looks around"),
        LooksAround,
        Camera3d::default(),
        Camera { order: -2, is_active: false, ..default() },
        Projection::from(PerspectiveProjection {
            fov: std::f32::consts::FRAC_PI_2,
            aspect_ratio: 1.0,
            ..default()
        }),
        RenderTarget::Image(seen.into()),
        RenderLayers::from_layers(&[0, 1]),
        Tonemapping::None,
        DebandDither::Disabled,
        Msaa::Off,
    ));
}

type Around = (With<LooksAround>, Without<crate::bike::Bike>, Without<crate::on_foot::OnFoot>);

/// Turns the camera to the next side, and tells the graphics chip where that side goes.
fn look_around(
    mut commands: Commands,
    (chip, tier): (Option<Res<RenderAdapter>>, Option<Res<QualityChoice>>),
    (bounce, images): (Option<Res<Bounce>>, Option<ResMut<Assets<Image>>>),
    (street, player, eye): (Res<StreetLight>, Player, Query<(), Eye>),
    (mut side, mut turn): (ResMut<Side>, Local<usize>),
    mut camera: Query<(&mut Transform, &mut Camera), Around>,
) {
    let (Some(bounce), Some(mut images)) = (bounce, images) else { return };
    let is_on = quality::now(tier) >= Level::Strong && !eye.is_empty();
    let Ok((mut place, mut camera)) = camera.single_mut() else {
        if is_on && is_possible(chip.as_deref()) {
            let wide = SIDE * FINER;
            let seen = images.add(Image::new_target_texture(wide, wide, FORMAT, None));
            spawn(&mut commands, seen.clone());
            side.seen = Some(seen);
        }
        side.picture = Some(bounce.mirrored.clone());
        return;
    };
    if camera.is_active != is_on {
        camera.is_active = is_on;
    }
    side.now = None;
    if is_on {
        *turn = (*turn + 1) % SIDES.len();
        let (number, ahead, up) = SIDES[*turn];
        let from = player.place().translation + Vec3::Y * HIGH;
        *place = Transform::from_translation(from).looking_to(ahead, up);
        side.now = Some(number);
        side.share = 1.0 / shiny::ground(&street);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_side_looks_where_the_engine_reads_it() {
        for (number, ahead, up) in SIDES {
            let camera = Transform::default().looking_to(ahead, up);
            for (right, down) in [(0.0, 0.0), (0.7, 0.2), (-0.4, 0.9)] {
                let seen = camera.rotation * Vec3::new(right, -down, -1.0).normalize();
                let read = shiny::direction(number, right, down) * Vec3::new(1.0, 1.0, -1.0);
                assert!(seen.distance(read) < 1e-5, "side {number}: {seen} is not {read}");
            }
        }
    }

    #[test]
    fn it_leaves_out_the_bike_of_the_player_but_no_house_and_no_car() {
        assert!(is_the_player(1.1, 0.7));
        assert!(!is_the_player(1.1, 4.0));
        assert!(!is_the_player(40.0, 1.0));
    }
}
