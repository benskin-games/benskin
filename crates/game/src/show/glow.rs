//! The soft light around a lamp that shines towards the player: a bright middle that fades slowly,
//! as the eye sees it at night. Close by, a lamp is no point: all of its glass shines, and the glow is
//! only the halo around it.
//!
//! The processor writes every glow into one mesh, so all of them cost one draw call, and no
//! platform has to draw the whole picture again to blur it.

use bevy::{
    camera::visibility::NoFrustumCulling, light::NotShadowCaster, prelude::*,
    transform::TransformSystems,
};

use crate::{
    bike_mirrors::LooksBack,
    daylight::STREET_LAMP,
    mirror::{Eye, only_behind},
    travel::Stays,
};

mod shapes;

use shapes::{Picture, Shapes};

/// Farther than this, nobody sees a glow, in metres. It fades out over the last quarter.
const SEEN: f32 = 260.0;
/// A glow looks twice as wide as it is from this far, in metres: a lamp far away still shines.
const WIDER_FROM: f32 = 70.0;
/// How far in front of the glass a glow is drawn, in metres. Any further, and it would show in front
/// of the roof or the parasol that hides its lamp.
const BEFORE_THE_GLASS: f32 = 0.12;
/// The same for a street lamp, in metres: in front of its whole head, or half of the head would lie in
/// the glow and the other half would look dark. No roof hides a street lamp.
const BEFORE_THE_HEAD: f32 = 0.45;
/// Fainter than this, a glow is not drawn.
const TOO_FAINT: f32 = 0.01;
/// Up to the first distance the glass of a lamp shows as a surface, and from the second one on as a
/// point, in metres. In between, one fades into the other.
const A_SURFACE: (f32, f32) = (18.0, 60.0);
/// The light lies this far before the glass, in metres, so that it covers it.
const ON_THE_GLASS: f32 = 0.01;
/// How far a lamp may turn away, as a cosine, before its glass begins to darken.
const TURNED_AWAY: f32 = 0.35;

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
    pub(crate) surface: Surface,
}

/// What shines in the middle of a glow.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum Surface {
    /// Something so small that it looks like a point: a bulb, a flame.
    Point,
    /// A mesh that shines by itself. Close by, the glow is only its halo.
    Itself,
    /// A glass that looks towards the `-z` of its lamp.
    Glass(Glass),
}

/// The shape of a glass, in metres.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Glass {
    /// Half its width and half its height.
    pub(crate) half: Vec2,
    /// How far its edge lies behind its middle.
    pub(crate) bulge: f32,
    /// Whether it has corners, like most tail lamps. Without them it is round.
    pub(crate) has_corners: bool,
}

/// The colour of a glow.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Hue {
    /// A bulb.
    Warm,
    /// The lamp behind a vehicle.
    Red,
    /// Coals and burning wood.
    Fire,
}

impl Hue {
    fn color(self) -> LinearRgba {
        match self {
            Self::Warm => STREET_LAMP.mix(&Color::WHITE, 0.25).to_linear(),
            Self::Red => LinearRgba::rgb(1.0, 0.05, 0.03),
            Self::Fire => LinearRgba::rgb(1.0, 0.24, 0.04),
        }
    }

    /// The colour of a lit glass: so bright that a white one has no colour left.
    fn of_a_glass(self) -> LinearRgba {
        self.color() * if self == Self::Red { 1.6 } else { 4.0 }
    }
}

/// Shows every glow.
pub(crate) struct GlowPlugin;

impl Plugin for GlowPlugin {
    fn build(&self, app: &mut App) {
        // After everything has its place for this frame, or a glow would trail behind its lamp.
        app.add_systems(Startup, prepare)
            .add_systems(PostUpdate, (draw, draw_behind).after(TransformSystems::Propagate));
    }
}

/// The one mesh that shows every glow.
#[derive(Component)]
#[require(Stays)]
struct Drawn;

/// The same for the mirrors of the bike: a glow faces the camera that sees it.
#[derive(Component)]
#[require(Stays)]
struct DrawnBehind;

fn prepare(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut images: Option<ResMut<Assets<Image>>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let material = StandardMaterial {
        // A test has nothing to draw with.
        base_color_texture: images.as_mut().map(|images| images.add(shapes::pictures())),
        alpha_mode: AlphaMode::Add,
        unlit: true,
        cull_mode: None,
        ..default()
    };
    let material = materials.add(material);
    let mut look = || {
        (
            // A mesh with nothing in it makes the engine warn, so a hidden square waits for the first glow.
            Mesh3d(meshes.add(Rectangle::default())),
            MeshMaterial3d(material.clone()),
            NotShadowCaster,
            NoFrustumCulling,
            Visibility::Hidden,
        )
    };
    commands.spawn((Name::new("Glows"), Drawn, look()));
    commands.spawn((Name::new("Glows behind"), DrawnBehind, look(), only_behind()));
}

/// How the camera sees a glow.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Spot {
    /// The middle of the square that faces the camera, and half its width.
    at: Vec3,
    half: f32,
    /// How bright the point of light, the halo without a middle, and the glass are.
    point: f32,
    halo: f32,
    glass: f32,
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
    let strength = glow.strength * fades;
    let near = match glow.surface {
        Surface::Point => 0.0,
        _ => 1.0 - smoothstep(A_SURFACE.0, A_SURFACE.1, away),
    };
    let glass = match glow.surface {
        Surface::Glass(_) => strength * near * smoothstep(0.0, TURNED_AWAY, ahead),
        _ => 0.0,
    };
    if strength * turned < TOO_FAINT && glass < TOO_FAINT {
        return None;
    }
    let half = glow.radius * (1.0 + away / WIDER_FROM);
    let before = match glow.surface {
        Surface::Itself => BEFORE_THE_HEAD,
        _ => BEFORE_THE_GLASS,
    };
    let forward = before.min(away / 2.0);
    let at = place.translation() + to_camera / away * forward;
    let (point, halo) = (strength * turned * (1.0 - near), strength * turned * near);
    Some(Spot { at, half, point, halo, glass })
}

fn smoothstep(from: f32, to: f32, value: f32) -> f32 {
    let share = ((value - from) / (to - from)).clamp(0.0, 1.0);
    share * share * (3.0 - 2.0 * share)
}

fn add(shapes: &mut Shapes, glow: &Glow, place: &GlobalTransform, camera: &Transform) {
    let Some(spot) = seen(glow, place, camera) else { return };
    let color = glow.hue.color();
    for (strength, picture) in [(spot.point, Picture::Point), (spot.halo, Picture::Halo)] {
        if strength >= TOO_FAINT {
            let look = (color.with_alpha(strength), picture);
            shapes.square(spot.at, spot.half, camera, look);
        }
    }
    if let Surface::Glass(glass) = glow.surface
        && spot.glass >= TOO_FAINT
    {
        let mut lamp = place.compute_transform();
        lamp.translation += lamp.forward() * ON_THE_GLASS;
        shapes.glass(&lamp, glass, glow.hue.of_a_glass().with_alpha(spot.glass));
    }
}

type Glows<'w, 's> =
    Query<'w, 's, (&'static Glow, &'static GlobalTransform, &'static InheritedVisibility)>;

fn draw(
    camera: Single<&Transform, Eye>,
    glows: Glows,
    mut meshes: ResMut<Assets<Mesh>>,
    drawn: Single<(&Mesh3d, &mut Visibility), With<Drawn>>,
) {
    let (mesh, visibility) = drawn.into_inner();
    show(&camera, &glows, &mut meshes, mesh, visibility);
}

fn draw_behind(
    camera: Single<(&Transform, &Camera), With<LooksBack>>,
    glows: Glows,
    mut meshes: ResMut<Assets<Mesh>>,
    drawn: Single<(&Mesh3d, &mut Visibility), With<DrawnBehind>>,
) {
    let (place, camera) = *camera;
    if camera.is_active {
        let (mesh, visibility) = drawn.into_inner();
        show(place, &glows, &mut meshes, mesh, visibility);
    }
}

/// Writes the glows that this camera sees into its mesh.
fn show(
    camera: &Transform,
    glows: &Glows,
    meshes: &mut Assets<Mesh>,
    mesh: &Mesh3d,
    mut visibility: Mut<Visibility>,
) {
    let shown = glows.iter().filter(|(.., visibility)| visibility.get());
    let mut shapes = Shapes::default();
    shown.for_each(|(glow, place, _)| add(&mut shapes, glow, place, camera));
    if shapes.is_empty() {
        visibility.set_if_neq(Visibility::Hidden);
        return;
    }
    visibility.set_if_neq(Visibility::Inherited);
    // The handle is ours, so the mesh is always there.
    let _ = meshes.insert(mesh.id(), shapes.mesh());
}

#[cfg(test)]
mod tests {
    use super::*;

    const LAMP: Glow = Glow {
        radius: 1.5,
        strength: 1.0,
        is_beam: false,
        hue: Hue::Warm,
        surface: Surface::Point,
    };

    /// A camera at the origin that looks towards `-z`, and a glow this far ahead of it.
    fn seen_at(glow: Glow, ahead: f32) -> Option<Spot> {
        let place = GlobalTransform::from_translation(Vec3::NEG_Z * ahead);
        seen(&glow, &place, &Transform::IDENTITY)
    }

    #[test]
    fn a_glow_fades_softly_from_its_middle_to_nothing() {
        assert_eq!((shapes::point(0.0), shapes::point(1.0)), (1.0, 0.0));
        assert_eq!(shapes::halo(1.0), 0.0);
        for picture in [shapes::point, shapes::halo] {
            let steps = || (0..=100u8).map(|step| picture(f32::from(step) / 100.0));
            for (nearer, farther) in steps().zip(steps().skip(1)) {
                assert!(nearer >= farther && nearer - farther < 0.15, "{nearer} then {farther}");
            }
        }
    }

    #[test]
    fn a_lamp_is_a_surface_close_by_and_a_point_far_away() {
        let glass = Glass { half: Vec2::splat(0.09), bulge: 0.03, has_corners: false };
        let looking_at_us = Glow { surface: Surface::Glass(glass), is_beam: true, ..LAMP };
        let seen_from = |away: f32| {
            let place = Transform::from_xyz(0.0, 0.0, -away).looking_to(Vec3::Z, Vec3::Y);
            seen(&looking_at_us, &place.into(), &Transform::IDENTITY).unwrap()
        };
        let (near, far) = (seen_from(5.0), seen_from(100.0));
        assert_eq!((near.point, near.glass), (0.0, 1.0));
        assert_eq!((far.halo, far.glass), (0.0, 0.0));
        assert!(near.halo > 0.0 && far.point > 0.0);
        assert_eq!(seen_at(looking_at_us, 5.0), None, "from behind");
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
