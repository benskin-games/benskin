//! The small sign above the head of a client who is not calm. Each mood has its own shape and
//! its own colour: the shape says it without the colour.

use std::f32::consts::FRAC_PI_4;

use benskin_sim::comfort::Mood;
use bevy::prelude::*;

use crate::{
    client::{self, Client},
    view::{BIKE_RED, CHARCOAL, RIPE_PLANTAIN, painted},
};

/// Height of the sign, in metres.
const HEIGHT: f32 = 0.7;
/// Room between the head and the sign, in metres. The driver in front is taller than the client,
/// and would hide a lower sign.
const GAP: f32 = 0.45;
/// Width of the dark edge, in metres. The sign then reads on dust as well as on asphalt.
const EDGE: f32 = 0.05;

/// How one mood shows above the head.
#[derive(Debug, Clone, Copy)]
struct Sign {
    mood: Mood,
    colour: Color,
    shape: fn(f32) -> Mesh,
}

/// The sign of each mood that has one. A calm client shows nothing.
const SIGNS: [Sign; 2] = [
    Sign { mood: Mood::Worried, colour: RIPE_PLANTAIN, shape: stroke_and_dot },
    Sign { mood: Mood::WantsOff, colour: BIKE_RED, shape: cross },
];

/// The sign of one client, for one mood. It is a child of that client.
#[derive(Component, Debug, Clone, Copy)]
pub struct MoodSign(Mood);

/// Gives each client a sign per mood, and shows only the one of its mood.
pub struct SignPlugin;

impl Plugin for SignPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, (give_signs, show_moods).chain());
    }
}

fn give_signs(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    clients: Query<Entity, Added<Client>>,
) {
    // One material and one mesh per mood, shared by every client.
    let material = materials.add(StandardMaterial { unlit: true, ..default() });
    let signs = SIGNS.map(|sign| (meshes.add(sign.mesh()), sign.mood));
    for client in &clients {
        let above = client::SIZE.y / 2.0 + GAP + HEIGHT / 2.0;
        commands.entity(client).insert_if_new(Visibility::default());
        for (mesh, mood) in &signs {
            commands.entity(client).with_child((
                Name::new("Mood sign"),
                MoodSign(*mood),
                Mesh3d(mesh.clone()),
                // Unlit, so it reads the same in the shade.
                MeshMaterial3d(material.clone()),
                Transform::from_xyz(0.0, above, 0.0),
                Visibility::Hidden,
            ));
        }
    }
}

fn show_moods(
    clients: Query<(&Client, &Children)>,
    mut signs: Query<(&MoodSign, &mut Visibility)>,
) {
    for (client, children) in &clients {
        let mood = client.mood();
        for child in children {
            let Ok((sign, mut shown)) = signs.get_mut(*child) else { continue };
            let wanted = if sign.0 == mood { Visibility::Inherited } else { Visibility::Hidden };
            shown.set_if_neq(wanted);
        }
    }
}

impl Sign {
    /// The mesh of this sign: its shape in its colour, with a dark edge all around.
    fn mesh(self) -> Mesh {
        let mut mesh = painted((self.shape)(0.0), self.colour);
        let mut edge = painted((self.shape)(EDGE), CHARCOAL);
        // Inside out, so the camera sees only the part behind the sign. Both parts have triangles
        // and the same attributes, so neither step can fail.
        let _ = edge.invert_winding();
        let _ = mesh.merge(&edge);
        mesh
    }
}

/// The two parts of an exclamation mark, each `wider` on every side.
fn stroke_and_dot(wider: f32) -> Mesh {
    let dot = HEIGHT * 0.13;
    let stroke = HEIGHT * 0.65;
    let frustum = ConicalFrustum {
        radius_top: HEIGHT * 0.2 + wider,
        radius_bottom: HEIGHT * 0.09 + wider,
        height: stroke + 2.0 * wider,
    };
    // Coarse: the sign is a few pixels wide, and the default shapes take 1,700 triangles.
    let mut mesh =
        Mesh::from(frustum.mesh().resolution(16)).translated_by(Vec3::Y * (HEIGHT - stroke) / 2.0);
    let point = Sphere::new(dot + wider).mesh().uv(12, 8);
    // Both parts have the same attributes, so merging them cannot fail.
    let _ = mesh.merge(&point.translated_by(Vec3::Y * (dot - HEIGHT / 2.0)));
    mesh
}

/// Two bars crossed, each `wider` on every side.
fn cross(wider: f32) -> Mesh {
    let long = HEIGHT * 0.8 + 2.0 * wider;
    let thick = HEIGHT * 0.18 + 2.0 * wider;
    let bar = || -> Mesh { Cuboid::new(long, thick, thick).into() };
    let mut mesh = bar().rotated_by(Quat::from_rotation_z(FRAC_PI_4));
    // Both bars have the same attributes, so merging them cannot fail.
    let _ = mesh.merge(&bar().rotated_by(Quat::from_rotation_z(-FRAC_PI_4)));
    mesh
}

#[cfg(test)]
mod tests {
    use bevy::mesh::VertexAttributeValues;

    use super::*;

    /// The smallest box that holds a mesh.
    fn box_of(mesh: &Mesh) -> Vec3 {
        let Some(VertexAttributeValues::Float32x3(points)) =
            mesh.attribute(Mesh::ATTRIBUTE_POSITION)
        else {
            panic!("no positions");
        };
        let (mut low, mut high) = (Vec3::MAX, Vec3::MIN);
        for point in points {
            let point = Vec3::from_array(*point);
            low = low.min(point);
            high = high.max(point);
        }
        high - low
    }

    /// The budget is 60,000 triangles for the whole street, and two clients can have a sign.
    #[test]
    fn a_sign_takes_few_triangles() {
        for sign in SIGNS {
            let count = sign.mesh().triangles().map(Iterator::count);
            assert!(count.as_ref().is_ok_and(|count| (1..=600).contains(count)), "{count:?}");
        }
    }

    /// A player who does not tell the colours apart reads the mood from the shape alone.
    #[test]
    fn the_two_signs_differ_in_shape_and_colour() {
        let [worried, wants_off] = SIGNS;
        let (mark, cross) = (box_of(&worried.mesh()), box_of(&wants_off.mesh()));
        assert!(mark.y > cross.y, "the exclamation mark is not the taller one");
        assert!(cross.x > mark.x, "the cross is not the wider one");
        assert_ne!(worried.colour, wants_off.colour);
    }

    #[test]
    fn a_calm_client_has_no_sign() {
        assert!(SIGNS.iter().all(|sign| sign.mood != Mood::Calm));
    }
}
