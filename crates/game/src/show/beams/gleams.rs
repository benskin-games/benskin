//! The lamps that show as a long streak on a wet road although they do not light it from the side:
//! street lamps, bulbs, fires and tail lamps. Headlamps have theirs in their beam.

use bevy::{prelude::*, render::render_resource::ShaderType};

use super::{LIGHTS_UP_OVER, MOST, SEEN, color};
use crate::{
    glow::{Glow, Hue},
    lamps::{reach, share_at},
};

/// How bright a streak is for each metre of the glow above it.
const SHOWS: f32 = 0.4;

/// One such lamp, as the shader reads it.
#[derive(ShaderType, Debug, Clone, Copy, Default, PartialEq)]
pub(super) struct Gleam {
    /// The middle of the lamp, then the strength.
    at: Vec4,
    /// Its colour.
    color: Vec4,
}

/// The lamps nearest to the camera that shine towards it, and how many they are.
pub(super) fn gleams<'a>(
    glows: impl Iterator<Item = (&'a Glow, &'a GlobalTransform)>,
    camera: &GlobalTransform,
    at_once: u8,
) -> ([Gleam; MOST], u8) {
    let to_camera = |place: &GlobalTransform| camera.translation() - place.translation();
    let mut lit: Vec<_> = glows
        .filter(|(glow, _)| glow.strength > 0.0 && glow.radius > 0.0)
        .filter(|(glow, _)| !glow.is_beam || glow.hue == Hue::Red)
        .filter(|(_, place)| camera.forward().dot(to_camera(place)) < 0.0)
        .map(|(glow, place)| (to_camera(place).length(), glow, place))
        .filter(|(away, ..)| *away < SEEN)
        .collect();
    lit.sort_by(|one, other| one.0.total_cmp(&other.0));
    let ends = reach(lit.iter().map(|it| it.0), at_once, SEEN);
    let mut all = [Gleam::default(); MOST];
    let mut used = 0;
    for (gleam, (away, glow, place)) in all.iter_mut().zip(lit).take(usize::from(at_once)) {
        let ahead = place.forward().dot(to_camera(place) / away.max(0.1)).max(0.0);
        let turned = if glow.is_beam { ahead } else { 1.0 };
        let share = share_at(away, ends, LIGHTS_UP_OVER) * turned * glow.strength;
        gleam.at = place.translation().extend(share * glow.radius * SHOWS);
        gleam.color = color(glow.hue).to_vec4();
        used += 1;
    }
    (all, used)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::glow::Surface;

    const BULB: Glow = Glow {
        radius: 1.0,
        strength: 1.0,
        is_beam: false,
        hue: Hue::Warm,
        surface: Surface::Point,
    };

    /// The strengths of what shows, for a camera at the origin that looks towards `-z`.
    fn shown(lamps: &[(Glow, Transform)], at_once: u8) -> Vec<f32> {
        let places: Vec<_> =
            lamps.iter().map(|(glow, place)| (glow, GlobalTransform::from(*place))).collect();
        let lamps = places.iter().map(|(glow, place)| (*glow, place));
        let (all, used) = gleams(lamps, &GlobalTransform::IDENTITY, at_once);
        all[..usize::from(used)].iter().map(|gleam| gleam.at.w).collect()
    }

    #[test]
    fn the_nearest_lamps_show_first_and_none_appears_at_once() {
        let row: Vec<_> = (1..=12u8)
            .map(|n| (BULB, Transform::from_xyz(0.0, 3.0, -6.0 * f32::from(n))))
            .collect();
        let strengths = shown(&row, 5);
        assert_eq!(strengths.len(), 5);
        assert!(strengths.is_sorted_by(|near, far| near >= far), "{strengths:?}");
        assert!(strengths[4] < 0.6 * strengths[0], "{strengths:?}");
    }

    #[test]
    fn a_tail_lamp_shows_only_from_behind_the_vehicle() {
        let tail = Glow { is_beam: true, hue: Hue::Red, ..BULB };
        let ahead = Transform::from_xyz(0.0, 0.0, -8.0);
        assert!(shown(&[(tail, ahead.looking_to(Vec3::Z, Vec3::Y))], 4)[0] > 0.0);
        assert_eq!(shown(&[(tail, ahead)], 4), [0.0]);
        assert!(shown(&[(BULB, Transform::from_xyz(0.0, 0.0, 8.0))], 4).is_empty(), "behind us");
    }
}
