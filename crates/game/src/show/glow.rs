//! The soft light around a lamp that shines towards the player: a bright middle that fades slowly,
//! as the eye sees it at night.
//!
//! The processor writes every glow into one mesh, so all of them cost one draw call, and no
//! platform has to draw the whole picture again to blur it.

use bevy::{
    asset::RenderAssetUsages,
    camera::visibility::NoFrustumCulling,
    light::NotShadowCaster,
    mesh::{Indices, PrimitiveTopology},
    prelude::*,
    render::render_resource::{Extent3d, TextureDimension, TextureFormat},
    transform::TransformSystems,
};

use crate::{daylight::STREET_LAMP, mirror::Eye};

/// Width and height of the picture of a glow, in pixels.
const PICTURE: u32 = 64;
/// Farther than this, nobody sees a glow, in metres. It fades out over the last quarter.
const SEEN: f32 = 260.0;
/// A glow looks twice as wide as it is from this far, in metres: a lamp far away still shines.
const WIDER_FROM: f32 = 70.0;
/// How far in front of the glass a glow is drawn, in metres. Any further, and it would show in front
/// of the roof or the parasol that hides its lamp.
const BEFORE_THE_GLASS: f32 = 0.12;
/// Fainter than this, a glow is not drawn.
const TOO_FAINT: f32 = 0.01;

/// Something that shines towards the player. Its place is the middle of the glass.
#[derive(Component, Debug, Clone, Copy)]
pub(crate) struct Glow {
    /// From its middle to where it ends, in metres.
    pub(crate) radius: f32,
    /// How bright it is now, from 0 to 1.
    pub(crate) strength: f32,
    /// Whether it only shines ahead, towards its own `-z`, like the lamp of a bike.
    pub(crate) is_beam: bool,
    pub(crate) hue: Hue,
}

/// The colour of a glow.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Hue {
    /// A bulb.
    Warm,
    /// The lit glass of a headlamp close by: so bright that it turns white.
    Glass,
    /// The lamp behind a vehicle.
    Red,
    /// Coals and burning wood.
    Fire,
}

impl Hue {
    fn color(self) -> LinearRgba {
        match self {
            Self::Warm => STREET_LAMP.mix(&Color::WHITE, 0.25).to_linear(),
            Self::Glass => LinearRgba::rgb(5.0, 4.2, 3.0),
            Self::Red => LinearRgba::rgb(1.0, 0.05, 0.03),
            Self::Fire => LinearRgba::rgb(1.0, 0.24, 0.04),
        }
    }
}

/// Shows every glow.
pub(crate) struct GlowPlugin;

impl Plugin for GlowPlugin {
    fn build(&self, app: &mut App) {
        // After everything has its place for this frame, or a glow would trail behind its lamp.
        app.add_systems(Startup, prepare)
            .add_systems(PostUpdate, draw.after(TransformSystems::Propagate));
    }
}

/// The one mesh that shows every glow.
#[derive(Component)]
struct Drawn;

fn prepare(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut images: Option<ResMut<Assets<Image>>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let material = StandardMaterial {
        // A test has nothing to draw with.
        base_color_texture: images.as_mut().map(|images| images.add(picture())),
        alpha_mode: AlphaMode::Add,
        unlit: true,
        cull_mode: None,
        ..default()
    };
    commands.spawn((
        Name::new("Glows"),
        Drawn,
        // A mesh with nothing in it makes the engine warn, so a hidden square waits for the first glow.
        Mesh3d(meshes.add(Rectangle::default())),
        MeshMaterial3d(materials.add(material)),
        NotShadowCaster,
        NoFrustumCulling,
        Visibility::Hidden,
    ));
}

/// How bright a glow is on the way from its middle, at 0, to its edge, at 1.
fn brightness(away: f32) -> f32 {
    let edge = (1.0 - away * away).max(0.0).powi(2);
    // The glass, the light close around it, and the wide haze.
    let sum =
        (-(away / 0.07).powi(2)).exp() + 0.42 * (-away / 0.13).exp() + 0.2 * (-away / 0.4).exp();
    edge * sum.min(1.0)
}

fn picture() -> Image {
    let middle = (PICTURE as f32 - 1.0) / 2.0;
    let pixels = (0..PICTURE * PICTURE).flat_map(|pixel| {
        let at = Vec2::new((pixel % PICTURE) as f32, (pixel / PICTURE) as f32);
        let away = at.distance(Vec2::splat(middle)) / middle;
        [255, 255, 255, (brightness(away) * 255.0).round() as u8]
    });
    let size = Extent3d { width: PICTURE, height: PICTURE, depth_or_array_layers: 1 };
    let format = TextureFormat::Rgba8UnormSrgb;
    let usage = RenderAssetUsages::RENDER_WORLD;
    Image::new(size, TextureDimension::D2, pixels.collect(), format, usage)
}

/// A square that faces the camera: its middle, half its width and how bright it is.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Spot {
    at: Vec3,
    half: f32,
    strength: f32,
    hue: Hue,
}

/// How this camera sees a glow, or nothing when it does not.
fn seen(glow: &Glow, place: &GlobalTransform, camera: &Transform) -> Option<Spot> {
    let to_camera = camera.translation - place.translation();
    let away = to_camera.length();
    let is_ahead = camera.forward().dot(to_camera) < glow.radius;
    if !(0.1..=SEEN).contains(&away) || !is_ahead {
        return None;
    }
    let ahead = place.forward().dot(to_camera / away).max(0.0);
    let turned = if glow.is_beam { ahead * ahead } else { 1.0 };
    let fades = ((SEEN - away) / (SEEN / 4.0)).min(1.0);
    let strength = glow.strength * turned * fades;
    if strength < TOO_FAINT {
        return None;
    }
    let half = glow.radius * (1.0 + away / WIDER_FROM);
    let forward = BEFORE_THE_GLASS.min(away / 2.0);
    let at = place.translation() + to_camera / away * forward;
    Some(Spot { at, half, strength, hue: glow.hue })
}

fn mesh_of(spots: &[Spot], camera: &Transform) -> Mesh {
    let (right, up) = (*camera.right(), *camera.up());
    let corners = spots.len() * 4;
    let mut positions = Vec::with_capacity(corners);
    let mut colors = Vec::with_capacity(corners);
    let mut uvs = Vec::with_capacity(corners);
    let mut indices = Vec::with_capacity(spots.len() * 6);
    for spot in spots {
        let color = spot.hue.color();
        let first = positions.len() as u32;
        for (x, y) in [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
            positions.push(spot.at + (right * x + up * y) * spot.half);
            colors.push(color.with_alpha(spot.strength).to_f32_array());
            uvs.push([(x + 1.0) / 2.0, (1.0 - y) / 2.0]);
        }
        indices.extend([0, 1, 2, 0, 2, 3].map(|corner| first + corner));
    }
    Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::RENDER_WORLD)
        .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, vec![Vec3::Y; positions.len()])
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, positions)
        .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, colors)
        .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, uvs)
        .with_inserted_indices(Indices::U32(indices))
}

fn draw(
    camera: Single<&Transform, Eye>,
    glows: Query<(&Glow, &GlobalTransform, &InheritedVisibility)>,
    mut meshes: ResMut<Assets<Mesh>>,
    drawn: Single<(&Mesh3d, &mut Visibility), With<Drawn>>,
) {
    let (mesh, mut visibility) = drawn.into_inner();
    let shown = glows.iter().filter(|(.., visibility)| visibility.get());
    let spots: Vec<Spot> =
        shown.filter_map(|(glow, place, _)| seen(glow, place, &camera)).collect();
    if spots.is_empty() {
        visibility.set_if_neq(Visibility::Hidden);
        return;
    }
    visibility.set_if_neq(Visibility::Inherited);
    // The handle is ours, so the mesh is always there.
    let _ = meshes.insert(mesh.id(), mesh_of(&spots, &camera));
}

#[cfg(test)]
mod tests {
    use super::*;

    const LAMP: Glow = Glow { radius: 1.5, strength: 1.0, is_beam: false, hue: Hue::Warm };

    /// A camera at the origin that looks towards `-z`, and a glow this far ahead of it.
    fn seen_at(glow: Glow, ahead: f32) -> Option<Spot> {
        let place = GlobalTransform::from_translation(Vec3::NEG_Z * ahead);
        seen(&glow, &place, &Transform::IDENTITY)
    }

    #[test]
    fn a_glow_fades_softly_from_its_middle_to_nothing() {
        let steps = || (0..=100u8).map(|step| brightness(f32::from(step) / 100.0));
        assert_eq!((brightness(0.0), brightness(1.0)), (1.0, 0.0));
        for (nearer, farther) in steps().zip(steps().skip(1)) {
            assert!(nearer >= farther && nearer - farther < 0.15, "{nearer} then {farther}");
        }
    }

    /// The canopy of a parasol starts less than half a metre from its bulb.
    #[test]
    fn what_hides_a_lamp_hides_its_glow() {
        for away in [3.0, 10.0, 60.0, 200.0] {
            let spot = seen_at(LAMP, away).unwrap();
            let before = away + spot.at.z;
            assert!((0.05..0.3).contains(&before), "{away}: {before} m in front of the glass");
        }
    }

    #[test]
    fn nobody_sees_a_glow_behind_them_or_too_far_away() {
        assert_eq!(seen_at(LAMP, -20.0), None);
        assert_eq!(seen_at(LAMP, SEEN + 1.0), None);
        assert_eq!(seen_at(Glow { strength: 0.0, ..LAMP }, 20.0), None);
    }

    #[test]
    fn a_beam_only_shines_ahead() {
        let beam = Glow { is_beam: true, ..LAMP };
        assert_eq!(seen_at(beam, 20.0), None, "from behind");
        let towards_us = Transform::from_xyz(0.0, 0.0, -20.0).looking_to(Vec3::Z, Vec3::Y);
        assert!(seen(&beam, &towards_us.into(), &Transform::IDENTITY).is_some());
    }
}
