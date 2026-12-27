//! What throws a shadow that the player cannot see is not drawn into the shadows of the sun.
//!
//! The engine draws whatever lies in the square box around a step of the shadows. The camera sees only a
//! wedge of that box: most of the houses in it stand beside or behind the player, and their shadows fall
//! there too. Here, each thing goes from its place along the light down to the lowest ground around. When
//! no part of that way lies in the wedge, the picture is the same without its shadow.

use bevy::{
    camera::{
        primitives::{Aabb, Frustum},
        visibility::{CascadesVisibleEntities, NoFrustumCulling, VisibilitySystems},
    },
    light::{CascadeShadowConfig, SimulationLightSystems},
    math::Vec3A,
    platform::collections::HashMap,
    prelude::*,
};

use crate::ground::Shape;

/// The way of the light goes this much deeper than the lowest ground that was found, in metres: a brook
/// can lie between two places.
const DEEPER: f32 = 4.0;
/// So many places on each side of the camera say how low the ground is.
const PLACES: i32 = 13;
/// The corners of the picture are this much further away than its middle.
const CORNERS: f32 = 1.6;
/// The soft edge of a shadow, and limbs that reach out of the box around a person, in metres.
const SOFT: f32 = 1.0;

/// Leaves out the shadows that nobody can see.
pub(crate) struct NeedlessShadowsPlugin;

impl Plugin for NeedlessShadowsPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            PostUpdate,
            leave_out
                .after(SimulationLightSystems::CheckLightVisibility)
                .after(VisibilitySystems::UpdateFrusta),
        );
    }
}

/// What a camera sees of one step of the shadows.
struct Wedge<'a> {
    camera: &'a Frustum,
    eye: Vec3A,
    ahead: Vec3A,
    /// From how far ahead to how far, in metres.
    depths: (f32, f32),
}

impl Wedge<'_> {
    /// Whether a shadow may fall in here: the light goes on from `middle` along `way`, and `wide` is how far
    /// the thing reaches from its middle in a direction.
    fn may_show(&self, middle: Vec3A, way: Vec3A, wide: impl Fn(Vec3A) -> f32) -> bool {
        let depth = (middle - self.eye).dot(self.ahead);
        let further = way.dot(self.ahead);
        let size = wide(self.ahead) + SOFT;
        if depth + further.max(0.0) + size < self.depths.0
            || depth + further.min(0.0) - size > self.depths.1
        {
            return false;
        }
        // The last two sides are the nearest and the furthest one.
        self.camera.half_spaces[..4].iter().all(|side| {
            let inside = side.normal().dot(middle) + side.d();
            let further = side.normal().dot(way);
            inside + further.max(0.0) + wide(side.normal()) + SOFT > 0.0
        })
    }
}

/// The lowest ground around the camera. While the player rides, only the places that come new into reach
/// are asked for: each one takes the processor a few microseconds.
#[derive(Default)]
struct Lowest {
    /// How far the places lie apart, in metres.
    apart: f32,
    middle: IVec2,
    heights: HashMap<IVec2, f32>,
    lowest: f32,
}

impl Lowest {
    /// The lowest ground up to `reach` metres from here.
    fn around(&mut self, at: Vec2, reach: f32, shape: &Res<Shape>) -> f32 {
        // One place more, because the camera is not at the middle one.
        let apart = reach / (PLACES - 1) as f32;
        let middle = (at / apart).round().as_ivec2();
        let is_new = shape.is_changed() || self.apart != apart;
        if is_new {
            self.heights.clear();
        } else if self.middle == middle {
            return self.lowest;
        }
        self.heights.retain(|it, _| (*it - middle).abs().max_element() <= PLACES);
        for (x, z) in (-PLACES..=PLACES).flat_map(|x| (-PLACES..=PLACES).map(move |z| (x, z))) {
            let place = middle + IVec2::new(x, z);
            self.heights.entry(place).or_insert_with(|| {
                let at = place.as_vec2() * apart;
                shape.0.ground(at.x, at.y)
            });
        }
        let lowest = self.heights.values().copied().fold(f32::MAX, f32::min);
        (self.apart, self.middle, self.lowest) = (apart, middle, lowest);
        lowest
    }
}

type Sun<'a> = (&'a GlobalTransform, &'a CascadeShadowConfig, &'a mut CascadesVisibleEntities);

fn leave_out(
    mut suns: Query<Sun, With<DirectionalLight>>,
    cameras: Query<(&GlobalTransform, &Frustum)>,
    things: Query<(&GlobalTransform, &Aabb), Without<NoFrustumCulling>>,
    shape: Option<Res<Shape>>,
    mut known: Local<Lowest>,
) {
    let Some(shape) = shape.filter(|_| !crate::probe::without("culling")) else { return };
    for (sun, steps, mut casters) in &mut suns {
        let light = Vec3A::from(sun.forward().as_vec3());
        let Some(&reach) = steps.bounds.last().filter(|_| light.y < 0.0) else { continue };
        for (&camera, seen) in &mut casters.entities {
            let Ok((place, frustum)) = cameras.get(camera) else { continue };
            let lowest = known.around(place.translation().xz(), reach * CORNERS, &shape) - DEEPER;
            let mut from = 0.0;
            for (number, (step, &until)) in seen.iter_mut().zip(&steps.bounds).enumerate() {
                if crate::probe::without("casters") || number > 0 && crate::probe::without("farcasters") {
                    step.entities.clear();
                }
                let wedge = Wedge {
                    camera: frustum,
                    eye: place.translation_vec3a(),
                    ahead: place.forward().as_vec3().into(),
                    depths: (from, until),
                };
                step.entities.retain(|&thing| {
                    let Ok((place, bounds)) = things.get(thing) else { return true };
                    let affine = place.affine();
                    let middle = affine.transform_point3a(bounds.center);
                    let wide = |way: Vec3A| bounds.relative_radius(&way, &affine.matrix3);
                    let falls = middle.y + wide(Vec3A::Y) - lowest;
                    let way = light * (falls.max(0.0) / -light.y);
                    wedge.may_show(middle, way, wide)
                });
                // The next step begins where this one begins to fade.
                from = until * (1.0 - steps.overlap_proportion);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const HOUSE: Vec3 = Vec3::new(5.0, 4.0, 5.0);
    /// The sun stands high, and the light also goes a little to the right.
    const NOON: Vec3 = Vec3::new(0.3, -1.0, 0.0);

    /// Whether a house here may throw a shadow into a picture that looks north from the origin. The light
    /// goes on until the level ground.
    fn may_show(at: Vec3, light: Vec3, depths: (f32, f32)) -> bool {
        let place = GlobalTransform::from_xyz(0.0, 2.0, 0.0);
        let lens = PerspectiveProjection { aspect_ratio: 16.0 / 9.0, ..default() };
        let camera = Projection::Perspective(lens).compute_frustum(&place);
        let eye = place.translation_vec3a();
        let wedge = Wedge { camera: &camera, eye, ahead: Vec3A::NEG_Z, depths };
        let way = light * ((at.y + HOUSE.y) / -light.y);
        wedge.may_show(at.into(), way.into(), |to| to.abs().dot(HOUSE.into()))
    }

    #[test]
    fn a_house_in_the_picture_keeps_its_shadow() {
        assert!(may_show(Vec3::new(0.0, 4.0, -15.0), NOON, (0.0, 24.0)));
    }

    #[test]
    fn a_house_behind_the_player_needs_a_shadow_only_when_it_falls_ahead() {
        let behind = Vec3::new(0.0, 4.0, 12.0);
        let evening = Vec3::new(0.0, -0.2, -1.0);
        assert!(!may_show(behind, NOON, (0.0, 24.0)));
        assert!(may_show(behind, evening, (0.0, 24.0)));
    }

    #[test]
    fn a_house_beside_the_picture_needs_a_shadow_only_when_it_falls_into_it() {
        let left = Vec3::new(-30.0, 4.0, -10.0);
        let low = Vec3::new(1.0, -0.3, 0.0);
        assert!(!may_show(left, NOON, (0.0, 24.0)));
        assert!(may_show(left, low, (0.0, 24.0)));
        assert!(!may_show(left, low.with_x(-1.0), (0.0, 24.0)));
    }

    #[test]
    fn a_near_house_is_in_no_far_step_and_a_far_one_in_no_near_step() {
        let [near, far] = [-8.0, -45.0].map(|z| Vec3::new(0.0, 4.0, z));
        let steps = [(0.0, 24.0), (19.0, 60.0)];
        assert_eq!(steps.map(|step| may_show(near, NOON, step)), [true, false]);
        assert_eq!(steps.map(|step| may_show(far, NOON, step)), [false, true]);
    }
}
