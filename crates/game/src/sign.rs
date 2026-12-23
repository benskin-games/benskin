//! The small sign above the head of a client who is not calm.

use benskin_sim::comfort::Mood;
use bevy::prelude::*;

use crate::{
    client::{self, Client},
    view::{CHARCOAL, RIPE_PLANTAIN, painted},
};

/// Height of the sign, in metres.
const HEIGHT: f32 = 0.7;
/// Room between the head and the sign, in metres. The driver in front is taller than the client,
/// and would hide a lower sign.
const GAP: f32 = 0.45;
/// Width of the dark edge, in metres. The sign then reads on dust as well as on asphalt.
const EDGE: f32 = 0.05;

/// The sign of one client. It is a child of that client.
#[derive(Component)]
pub struct MoodSign;

/// Gives each client a sign, and shows it while the client is not calm.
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
    for client in &clients {
        let above = client::SIZE.y / 2.0 + GAP + HEIGHT / 2.0;
        commands.entity(client).insert_if_new(Visibility::default()).with_child((
            Name::new("Mood sign"),
            MoodSign,
            Mesh3d(meshes.add(exclamation_mark())),
            // Unlit, so it reads the same in the shade.
            MeshMaterial3d(materials.add(StandardMaterial { unlit: true, ..default() })),
            Transform::from_xyz(0.0, above, 0.0),
            Visibility::Hidden,
        ));
    }
}

fn show_moods(
    clients: Query<(&Client, &Children)>,
    mut signs: Query<&mut Visibility, With<MoodSign>>,
) {
    for (client, children) in &clients {
        let wanted = match client.mood() {
            Mood::Calm => Visibility::Hidden,
            Mood::Worried | Mood::WantsOff => Visibility::Inherited,
        };
        for child in children {
            if let Ok(mut shown) = signs.get_mut(*child) {
                shown.set_if_neq(wanted);
            }
        }
    }
}

/// Round, so it looks the same from every side. The shape says it without the colour.
fn exclamation_mark() -> Mesh {
    let mut mesh = painted(stroke_and_dot(0.0), RIPE_PLANTAIN);
    let mut edge = painted(stroke_and_dot(EDGE), CHARCOAL);
    // Inside out, so the camera sees only the part behind the sign. Both parts have triangles
    // and the same attributes, so neither step can fail.
    let _ = edge.invert_winding();
    let _ = mesh.merge(&edge);
    mesh
}

/// The two parts of the sign, each `wider` on every side.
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

#[cfg(test)]
mod tests {
    use super::*;

    /// The budget is 60,000 triangles for the whole street, and two clients can have a sign.
    #[test]
    fn a_sign_takes_few_triangles() {
        let count = exclamation_mark().triangles().map(Iterator::count);
        assert!(count.as_ref().is_ok_and(|count| (1..=600).contains(count)), "{count:?}");
    }
}
