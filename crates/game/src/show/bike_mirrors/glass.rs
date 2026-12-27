//! The shape of the glasses, and which part of the picture each one shows.

use std::f32::consts::TAU;

use benskin_sim::bike_kind::BikeKind;
use bevy::{
    asset::RenderAssetUsages,
    mesh::{Indices, PrimitiveTopology},
    prelude::*,
};

/// Where the painted glass of the left mirror is: its middle from the origin of its part, in metres, and
/// where it looks, at the driver. The model looks towards `-x`, and its left is `+z`.
type Painted = (Vec3, Vec3);
/// `scripts/bike/front.py` of `benskin-assets` builds this one, and `scripts/keke/cab.py` the other.
const ON_A_BIKE: Painted = (Vec3::new(0.038, 0.122, 0.123), Vec3::new(1.0, -0.10, -0.12));
const ON_THE_TRICYCLE: Painted = (Vec3::new(-0.077, 0.040, 0.235), Vec3::new(1.0, 0.0, -0.10));
/// From the middle to the edge, in metres: a little wider than the painted one, because the driver sees
/// it from above. And and how much wider than high it is.
const RADIUS: f32 = 0.055;
const WIDER: f32 = 1.12;
/// It lies this far in front of the painted one, in metres.
const IN_FRONT: f32 = 0.0066;
const CORNERS: u16 = 32;
/// The edge is darker from here on, as a share of the way from the middle, and this dark.
const EDGE: f32 = 0.93;
const DARK: f32 = 0.35;
/// The rest takes only a little of the light.
const CLEAR: f32 = 0.92;

/// How much of the width of the picture one glass shows. Both show the middle: what is right behind.
const SHOWS: f32 = 0.6;
/// The width of the picture for a height of 1, so that nothing looks squeezed on the glass.
pub(super) const WIDTH_TO_HEIGHT: f32 = WIDER / SHOWS;

/// Which of the two mirrors.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Side {
    Left,
    Right,
}

impl Side {
    /// The side of the part of the model with this name, if it is a mirror.
    pub(super) fn of_part(name: &str) -> Option<Self> {
        match name {
            "mirror_left" => Some(Self::Left),
            "mirror_right" => Some(Self::Right),
            _ => None,
        }
    }

    /// Where a point of the glass is in the picture. `across` goes to the right of the driver and
    /// `up` up, both from -1 to 1.
    ///
    /// The camera looks back, so its right is the left of the driver, and what a mirror shows on the
    /// left is on the left.
    pub(super) fn in_the_picture(self, across: f32, up: f32) -> Vec2 {
        let own = (1.0 - SHOWS) / 2.0;
        let middle = match self {
            Self::Left => 0.5 + own,
            Self::Right => 0.5 - own,
        };
        Vec2::new(middle - across * SHOWS / 2.0, 0.5 - up / 2.0)
    }

    /// The glass, seen from the origin of its part.
    pub(super) fn mesh(self, kind: BikeKind) -> Mesh {
        let (middle, faces) = if kind == BikeKind::Keke { ON_THE_TRICYCLE } else { ON_A_BIKE };
        let mirrored = match self {
            Self::Left => Vec3::ONE,
            Self::Right => Vec3::new(1.0, 1.0, -1.0),
        };
        let faces = (faces * mirrored).normalize();
        // To the right of a driver who looks at the glass.
        let right = Vec3::Y.cross(faces).normalize();
        let up = faces.cross(right);
        let middle = middle * mirrored + faces * IN_FRONT;

        let ring = |far: f32| {
            (0..CORNERS).map(move |corner| {
                let angle = TAU * f32::from(corner) / f32::from(CORNERS);
                Vec2::from_angle(angle) * far
            })
        };
        let points: Vec<_> = [Vec2::ZERO].into_iter().chain(ring(EDGE)).chain(ring(1.0)).collect();
        let place = |at: &Vec2| middle + (right * at.x * WIDER + up * at.y) * RADIUS;
        let light = |at: &Vec2| {
            let light = if at.length() > (1.0 + EDGE) / 2.0 { DARK } else { CLEAR };
            [light, light, light, 1.0]
        };
        let triangles = (0..CORNERS).flat_map(|corner| {
            let next = (corner + 1) % CORNERS;
            let [a, b] = [corner, next].map(|corner| 1 + corner);
            let [c, d] = [a, b].map(|inner| inner + CORNERS);
            [0, a, b, a, c, d, a, d, b]
        });
        let places: Vec<_> = points.iter().map(place).collect();
        let shows: Vec<_> = points.iter().map(|at| self.in_the_picture(at.x, at.y)).collect();
        let lights: Vec<_> = points.iter().map(light).collect();
        Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::default())
            .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, vec![faces; places.len()])
            .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, places)
            .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, shows)
            .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, lights)
            .with_inserted_indices(Indices::U16(triangles.collect()))
    }
}
