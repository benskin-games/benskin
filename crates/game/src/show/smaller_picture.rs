//! Draws the street with fewer pixels, and the signs and the text with all of them.
//!
//! A phone has more pixels than its graphics chip can paint sixty times a second. So the camera of the
//! player paints a smaller picture, and a second camera lays it over the screen, below the interface.
//!
//! A computer paints all pixels, until the player asks for more frames with [`Sharpness`].

use benskin_sim::quality::{Platform, Quality};
use bevy::{
    camera::{
        CameraOutputMode, ImageRenderTarget, RenderTarget, ShadowLodOrigin,
        visibility::RenderLayers,
    },
    core_pipeline::tonemapping::{DebandDither, Tonemapping},
    prelude::*,
    render::{
        render_resource::{BlendComponent, BlendFactor, BlendOperation, BlendState, TextureFormat},
        renderer::RenderDevice,
    },
    window::PrimaryWindow,
};

use crate::{mirror::Eye, quality::QualityChoice, travel::Stays};

/// Below the interface and over all other cameras.
const AFTER_THE_STREET: isize = 10;

/// How much of the width and of the height of the screen the street has on a computer, in percent.
#[derive(Resource, Debug, Clone, Copy, PartialEq, Eq)]
pub struct Sharpness(pub u32);

impl Sharpness {
    /// The choices of the player.
    pub const ALL: [Self; 5] = [Self(100), Self(85), Self(75), Self(67), Self(50)];

    /// The choice in a saved text. Any other number would leave the player without a way back to it.
    pub(crate) fn from_text(text: &str) -> Option<Self> {
        let percent: u32 = text.parse().ok()?;
        Self::ALL.into_iter().find(|choice| choice.0 == percent)
    }

    /// The most pixels of the short side of the picture, on a screen with this short side.
    fn short_side(self, screen: u32) -> Option<u32> {
        (self.0 < 100).then(|| (screen * self.0).div_ceil(100))
    }
}

impl Default for Sharpness {
    fn default() -> Self {
        // Probe only.
        let wish = std::env::var("BENSKIN_SHARPNESS").ok();
        wish.and_then(|it| Self::from_text(&it)).unwrap_or(Self(100))
    }
}

/// The most pixels of the short side of the picture. `None` where it fills the screen.
fn most_for(choice: QualityChoice, sharpness: Sharpness, screen: UVec2) -> Option<u32> {
    match choice.platform {
        Platform::Computer => sharpness.short_side(screen.min_element()),
        _ => short_side_on(choice),
    }
}

/// How many pixels the short side of the picture has at most. `None` where it fills the screen.
fn short_side_on(choice: QualityChoice) -> Option<u32> {
    match (choice.platform, choice.tier) {
        (Platform::Phone, Quality::Low) => Some(720),
        (Platform::Phone, Quality::Medium) => Some(900),
        _ => None,
    }
}

/// The size of the picture for a screen of this size, or `None` when it takes the whole screen.
fn size_for(screen: UVec2, most: Option<u32>) -> Option<UVec2> {
    let short = screen.min_element();
    let most = most.filter(|most| *most < short)?;
    let share = most as f32 / short as f32;
    Some((screen.as_vec2() * share).round().as_uvec2().max(UVec2::ONE))
}

/// Writes the colours of the street and leaves the picture opaque. The edges of leaves are see-through in
/// what the camera paints. A window ignores that, but the sky would shine through a picture.
fn opaque() -> CameraOutputMode {
    let color = BlendComponent::REPLACE;
    let alpha = BlendComponent {
        src_factor: BlendFactor::Zero,
        dst_factor: BlendFactor::One,
        operation: BlendOperation::Add,
    };
    CameraOutputMode::Write {
        blend_state: Some(BlendState { color, alpha }),
        clear_color: ClearColorConfig::Custom(Color::BLACK),
    }
}

/// The camera that lays the picture over the screen.
#[derive(Component)]
pub(crate) struct OverTheScreen;

/// The picture on its way to the screen.
#[derive(Component)]
struct Sheet;

/// Paints fewer pixels on the levels of a phone, and where the player of a computer wants it.
pub struct SmallerPicturePlugin;

impl Plugin for SmallerPicturePlugin {
    fn build(&self, app: &mut App) {
        // The cameras read the size of what they paint on in `PostUpdate`.
        app.add_systems(
            Update,
            fit.run_if(resource_exists::<RenderDevice>).run_if(resource_exists::<QualityChoice>),
        );
    }
}

fn fit(
    mut commands: Commands,
    (choice, sharpness): (Res<QualityChoice>, Option<Res<Sharpness>>),
    window: Single<&Window, With<PrimaryWindow>>,
    mut images: ResMut<Assets<Image>>,
    eye: Single<(Entity, Option<&RenderTarget>, &mut Projection, &mut Camera), Eye>,
    sheet: Query<Entity, With<Sheet>>,
    over: Query<Entity, With<OverTheScreen>>,
) {
    let screen = window.physical_size();
    // A phone takes the screen away while the game is in the background.
    if screen.min_element() == 0 {
        return;
    }
    let (eye, target, mut projection, mut camera) = eye.into_inner();
    let size =
        size_for(screen, most_for(*choice, sharpness.map(|it| *it).unwrap_or_default(), screen));
    let shown = match target {
        Some(RenderTarget::Image(image)) => Some((image.scale_factor, image.handle.clone())),
        _ => None,
    };
    let Some(size) = size else {
        if shown.is_some() {
            commands.entity(eye).insert(RenderTarget::default()).remove::<ShadowLodOrigin>();
            camera.output_mode = CameraOutputMode::default();
            // The engine does not see that the camera paints on something else. It reads the size again when
            // the projection changes.
            projection.set_changed();
            sheet.iter().chain(&over).for_each(|it| commands.entity(it).despawn());
        }
        return;
    };
    // With this factor, a place on the screen has the same numbers as in the picture.
    let factor = window.scale_factor() * size.x as f32 / screen.x as f32;
    let now = shown.as_ref().and_then(|(factor, image)| Some((*factor, images.get(image)?.size())));
    if now == Some((factor, size)) {
        return;
    }
    let format = TextureFormat::Rgba8UnormSrgb;
    let picture = images.add(Image::new_target_texture(size.x, size.y, format, None));
    let target = ImageRenderTarget { handle: picture.clone(), scale_factor: factor };
    // Without the mark, the engine casts the shadows that belong to the place of the second camera, because
    // only that one paints on the window. The houses near the player would then cast none.
    commands.entity(eye).insert((RenderTarget::Image(target), ShadowLodOrigin));
    camera.output_mode = opaque();
    if let Ok(sheet) = sheet.single() {
        commands.entity(sheet).insert(ImageNode::new(picture));
        return;
    }
    commands.spawn((
        Sheet,
        Stays,
        ImageNode::new(picture),
        Node {
            position_type: PositionType::Absolute,
            width: percent(100),
            height: percent(100),
            ..default()
        },
        GlobalZIndex(i32::MIN),
    ));
    commands.spawn((
        OverTheScreen,
        Stays,
        Name::new("Camera of the screen"),
        // It paints the interface and nothing of the street.
        Camera2d,
        Camera { order: AFTER_THE_STREET, ..default() },
        (Tonemapping::None, DebandDither::Disabled, Msaa::Off),
        IsDefaultUiCamera,
        RenderLayers::none(),
    ));
}

#[cfg(test)]
mod tests {
    use bevy::{ecs::system::RunSystemOnce, window::WindowResolution};

    use super::*;

    #[test]
    fn the_street_gets_all_its_pixels_back_when_the_player_picks_a_higher_level() {
        let mut world = World::new();
        world.init_resource::<Assets<Image>>();
        let resolution = WindowResolution::new(2244, 1008);
        world.spawn((Window { resolution, ..default() }, PrimaryWindow));
        let eye = world.spawn((Camera3d::default(), Projection::default())).id();
        let mut fits_on = |tier| {
            world.insert_resource(QualityChoice { tier, platform: Platform::Phone });
            world.clear_trackers();
            world.run_system_once(fit).expect("there is a window and a camera");
            let eye = world.entity(eye);
            let is_small = matches!(eye.get::<RenderTarget>(), Some(RenderTarget::Image(_)));
            (is_small, eye.get_ref::<Projection>().is_some_and(|it| it.is_changed()))
        };
        assert_eq!(fits_on(Quality::Low), (true, false));
        // The engine reads the size of the new target only when the projection changes.
        assert_eq!(fits_on(Quality::High), (false, true));
        assert_eq!(fits_on(Quality::High), (false, false));
    }

    #[test]
    fn the_small_picture_is_opaque_and_keeps_the_shadows_of_the_player() {
        let mut world = World::new();
        world.init_resource::<Assets<Image>>();
        world.spawn((Window::default(), PrimaryWindow));
        world.insert_resource(QualityChoice { tier: Quality::High, platform: Platform::Computer });
        let eye = world.spawn((Camera3d::default(), Projection::default())).id();
        let mut change_to = |sharpness: u32| {
            world.insert_resource(Sharpness(sharpness));
            world.run_system_once(fit).expect("there is a window and a camera");
            let eye = world.entity(eye);
            let mode = eye.get::<Camera>().map(|camera| camera.output_mode);
            let blends = matches!(mode, Some(CameraOutputMode::Write { blend_state: Some(_), .. }));
            (blends, eye.contains::<ShadowLodOrigin>())
        };
        assert_eq!(change_to(100), (false, false));
        assert_eq!(change_to(75), (true, true));
        assert_eq!(change_to(100), (false, false), "a window needs neither");
    }

    #[test]
    fn a_computer_paints_all_pixels_until_the_player_wants_fewer() {
        let high = QualityChoice { tier: Quality::High, platform: Platform::Computer };
        let screen = UVec2::new(2560, 1440);
        let size = |sharpness| size_for(screen, most_for(high, sharpness, screen));
        assert_eq!(size(Sharpness::default()), None);
        assert_eq!(size(Sharpness(75)), Some(UVec2::new(1920, 1080)));
        assert_eq!(size(Sharpness(50)), Some(UVec2::new(1280, 720)));
        // The levels decide on a phone, whatever a copied text says.
        let phone = QualityChoice { platform: Platform::Phone, ..high };
        assert_eq!(most_for(phone, Sharpness(50), screen), None);
    }

    #[test]
    fn a_large_screen_gets_a_smaller_picture_of_the_same_shape() {
        let low = QualityChoice { tier: Quality::Low, platform: Platform::Phone };
        assert_eq!(
            size_for(UVec2::new(2992, 1344), short_side_on(low)),
            Some(UVec2::new(1603, 720))
        );
    }

    #[test]
    fn a_small_screen_and_a_computer_keep_all_their_pixels() {
        let low = QualityChoice { tier: Quality::Low, platform: Platform::Phone };
        assert_eq!(size_for(UVec2::new(1280, 720), short_side_on(low)), None);
        let computer = QualityChoice { platform: Platform::Computer, ..low };
        assert_eq!(size_for(UVec2::new(3840, 2160), short_side_on(computer)), None);
    }
}
