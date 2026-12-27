//! Parts that bend but stay on the bike.

use benskin_sim::{bike_kind::BikeKind, parts::Part};
use bevy::{mesh::VertexAttributeValues, prelude::*};

use super::{AtRest, Fragile, Shown};
use crate::{bike::Bike, bike_view::BikeFile, parts::Damage};

/// The parts that a hit bends out of their place: the point that still holds each one, inside the
/// part, and its turn around `x`, `y` and `z`, in radians.
pub(super) const BENT: [(Part, &str, Vec3, Vec3); 8] = [
    // It hangs from its fixing, and looks at the road.
    (Part::Headlamp, "headlamp", Vec3::ZERO, Vec3::new(0.35, 0.3, 0.6)),
    // The camera behind the bike sees the rack.
    (Part::Seat, "rack", Vec3::new(0.60, 0.76, 0.0), Vec3::new(0.5, 0.15, -0.45)),
    (Part::Mudguard, "guard_front", Vec3::new(-0.2, 0.32, 0.0), Vec3::new(0.0, 0.25, 0.14)),
    (Part::Wheel, "guard_right", Vec3::new(0.45, 0.6, -0.16), Vec3::new(-0.35, 0.0, 0.2)),
    // The end of the exhaust hangs just above the ground.
    (Part::Engine, "exhaust", Vec3::new(0.1, 0.3, -0.12), Vec3::new(0.0, 0.1, -0.2)),
    // It left the teeth of the rear wheel.
    (Part::Chain, "chain", Vec3::new(0.0, 0.0, 0.065), Vec3::new(0.0, 0.0, -0.22)),
    // The rod came loose from the rear wheel, and points away from it.
    (Part::Brakes, "brake_rear", Vec3::new(0.03, -0.06, -0.08), Vec3::new(0.0, 0.2, -0.2)),
    (Part::TailLamp, "tail_lamp", Vec3::new(-0.02, 0.03, 0.0), Vec3::new(0.5, 0.0, -0.5)),
];
/// Share of the usual turn for what goes along the whole long bike.
const LONG_BENDS: f32 = 0.2;
/// Angle of a bent wheel, mudguard or spring, in radians.
const ASKEW: f32 = 0.2;
/// The parts of a wheel that a hit buckles.
pub(super) const BUCKLED: [&str; 2] = ["wheel_front", "tyre_front"];
/// How far the edge of a buckled wheel is out of its plane, in metres.
const BUCKLE: f32 = 0.075;
/// How deep the dent in its edge is, and half the angle that it covers, in metres and radians.
const DENT: (f32, f32) = (0.08, 0.7);
/// Radius of the edge of the wheel, in metres.
pub(super) const EDGE: f32 = 0.31;

/// How the parts of the tricycle hang that are not where those of a bike are. What goes along its whole width
/// still holds at its left end.
fn hangs_on_the_tricycle(name: &str) -> Option<(Vec3, Vec3)> {
    Some(match name {
        "rack" => (Vec3::new(1.70, 0.32, 0.45), Vec3::new(-0.2, 0.0, 0.0)),
        "guard_front" => (Vec3::new(-0.47, 0.585, 0.44), Vec3::new(-0.2, 0.0, 0.0)),
        "guard_right" => (Vec3::new(0.90, 0.29, -0.57), Vec3::new(0.0, 0.0, 0.15)),
        "exhaust" => (Vec3::new(1.26, 0.30, 0.20), Vec3::new(0.0, 0.1, -0.15)),
        "chain" => (Vec3::new(0.41, -0.05, 0.44), Vec3::new(-0.12, 0.0, 0.0)),
        "brake_rear" => (Vec3::new(0.41, -0.05, 0.44), Vec3::new(-0.1, 0.0, 0.0)),
        "tail_lamp" => (Vec3::new(0.03, 0.0, 0.57), Vec3::new(-0.12, 0.0, 0.0)),
        _ => return None,
    })
}

/// The same for the tricycle with a box, whose front half is the usual bike. Its rack is the rail of the box, and
/// the part on its right is the step of the client.
fn hangs_on_the_box(name: &str) -> Option<(Vec3, Vec3)> {
    Some(match name {
        "rack" => (Vec3::new(2.24, 1.10, 0.62), Vec3::new(-0.07, 0.0, 0.03)),
        "guard_right" => (Vec3::new(0.66, 0.62, -0.60), Vec3::new(0.0, 0.0, -0.35)),
        "brake_rear" => (Vec3::new(0.50, -0.13, 0.43), Vec3::new(-0.1, 0.0, 0.0)),
        "tail_lamp" => (Vec3::new(0.0, 0.0, 0.54), Vec3::new(-0.12, 0.0, 0.0)),
        _ => return None,
    })
}

/// How a part hangs on this bike. On the long one, the rack is further back, and what goes along all of it
/// bends only a little: its end would sink into the ground.
pub(super) fn hangs(kind: BikeKind, (name, held, turn): (&str, Vec3, Vec3)) -> Transform {
    let own = match kind {
        BikeKind::Keke => hangs_on_the_tricycle(name),
        BikeKind::Cargo => hangs_on_the_box(name),
        BikeKind::Taxi | BikeKind::Trail | BikeKind::Scooter | BikeKind::Giant => None,
    };
    if let Some((held, turn)) = own {
        return around(held, turn);
    }
    match (kind, name) {
        (BikeKind::Giant, "rack") => around(held + Vec3::X * kind.longer(), turn),
        (BikeKind::Giant, "exhaust" | "guard_right") => around(held, turn * LONG_BENDS),
        _ => around(held, turn),
    }
}

/// Bends what broke out of its place, and puts what was repaired back. It runs last, and notes what
/// the bike now shows.
pub(super) fn bend(
    bike: Single<&Damage, With<Bike>>,
    mut looks: Query<(Entity, &mut Shown, Option<&BikeFile>)>,
    children: Query<&Children>,
    mut parts: Query<(&Name, &AtRest, &mut Transform)>,
) {
    for (look, mut shown, file) in &mut looks {
        let kind = file.map(|file| file.kind).unwrap_or_default();
        if shown.0 == bike.0 {
            continue;
        }
        shown.0 = bike.0;
        for entity in children.iter_descendants(look) {
            let Ok((name, rest, mut place)) = parts.get_mut(entity) else { continue };
            for (part, name, held, turn) in BENT.into_iter().filter(|it| it.1 == name.as_str()) {
                let is_bent = bike.0.has(part);
                let turn = if is_bent { hangs(kind, (name, held, turn)) } else { default() };
                *place = rest.here * turn;
            }
        }
    }
}

/// A turn that leaves `held` where it is.
pub(super) fn around(held: Vec3, turn: Vec3) -> Transform {
    let turn = Quat::from_euler(EulerRot::XYZ, turn.x, turn.y, turn.z);
    Transform::from_translation(held - turn * held).with_rotation(turn)
}

/// Bends a wheel that turns around `z` out of its plane, and dents its edge.
pub(super) fn buckle(wheel: &mut Mesh) {
    let Ok(VertexAttributeValues::Float32x3(corners)) =
        wheel.try_attribute_mut(Mesh::ATTRIBUTE_POSITION)
    else {
        return;
    };
    for corner in corners {
        *corner = buckled(Vec3::from_array(*corner)).to_array();
    }
}

pub(super) fn buckled(corner: Vec3) -> Vec3 {
    let out = corner.xy().length() / EDGE;
    let angle = corner.y.atan2(corner.x);
    let (depth, half) = DENT;
    let dent = depth * out.powi(3) * (1.0 - (angle / half).powi(2)).max(0.0);
    let flat = corner.xy() - corner.xy().normalize_or_zero() * dent;
    flat.extend(corner.z + BUCKLE * out.powi(2) * (2.0 * angle).cos())
}

/// `BikeMotionPlugin` places each of these parts again in every frame. They bend from there.
pub(super) fn bend_parts(
    bike: Single<&Damage, With<Bike>>,
    mut parts: Query<(&Fragile, &mut Transform)>,
) {
    for (Fragile(part), mut place) in &mut parts {
        if bike.0.has(*part) {
            place.rotate_local_x(ASKEW);
        }
    }
}
