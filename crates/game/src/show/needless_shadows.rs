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
    prelude::*,
};

use crate::ground::Shape;

/// The way of the light goes this much deeper than the lowest ground that was found, in metres: a brook
/// can lie between two places.
const DEEPER: f32 = 3.0;
/// The lowest ground is asked for at places so far apart, and again after the player went so far, in metres.
const APART: f32 = 8.0;
/// The soft edge of a shadow, and limbs that reach out of the box around a person, in metres.
const SOFT: f32 = 0.6;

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

/// The lowest ground around a place, and that place.
type Lowest = Option<(Vec2, f32, f32)>;

/// The lowest ground up to `reach` metres from here.
fn lowest_around(at: Vec2, reach: f32, shape: &Shape) -> f32 {
    let steps = (reach / APART).ceil() as i16;
    let places = (-steps..=steps).flat_map(|x| (-steps..=steps).map(move |z| (x, z)));
    places
        .map(|(x, z)| at + Vec2::new(x.into(), z.into()) * APART)
        .map(|it| shape.0.ground(it.x, it.y))
        .fold(f32::MAX, f32::min)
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
            // The corners of the picture are further away than its middle.
            let (at, around) = (place.translation().xz(), reach * 1.6 + APART);
            let still_right = known.filter(|(from, for_reach, _)| {
                !shape.is_changed() && *for_reach == around && from.distance(at) < APART
            });
            let (.., lowest) = *known
                .insert(still_right.unwrap_or_else(|| (at, around, lowest_around(at, around, &shape))));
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
                    let falls = middle.y + wide(Vec3A::Y) - (lowest - DEEPER);
                    let way = light * (falls.max(0.0) / -light.y);
                    wedge.may_show(middle, way, wide)
                });
                // The next step begins where this one begins to fade.
                from = until * (1.0 - steps.overlap_proportion);
            }
        }
    }
}
