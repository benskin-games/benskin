//! The face above a client who is not calm: a round worried one, then an angry one with spikes. The
//! outline says it without the colour.

use std::f32::consts::TAU;

use benskin_sim::comfort::Mood;
use bevy::{
    asset::RenderAssetUsages, mesh::PrimitiveTopology, prelude::*, transform::TransformSystems,
};

use crate::{
    bike::Bike,
    client::{self, Client, RideLost},
    dashboard::Dashboard,
    mirror::Eye,
    photo::takes_pictures,
    settings_page::Page,
    view::{BIKE_RED, CHARCOAL, CREAM, RIPE_PLANTAIN},
};

/// Height of the sign, in metres.
pub(super) const HEIGHT: f32 = 0.7;
/// Room between the head and the sign, in metres. The driver in front is taller than the client,
/// and would hide a lower sign.
const GAP: f32 = 0.45;
/// From the middle of a client to the middle of the sign, in metres.
pub(super) const ABOVE: f32 = client::SIZE.y / 2.0 + GAP + HEIGHT / 2.0;
/// How long the angry face stays after its client got off, in seconds.
const ANGRY_SECONDS: f32 = 2.0;

/// The side of the box in which the faces are drawn. `icons/mood-*.svg` in the `benskin-assets`
/// repository has the same box and the same shapes: `x` goes right and `y` goes down.
const BOX: f32 = 64.0;
pub(super) const MIDDLE: Vec2 = Vec2::splat(BOX / 2.0);
/// Room between two layers of a face, in metres, so that they never flicker.
const LAYER: f32 = 0.005;

/// The sign of one client. It is a child of that client.
#[derive(Component)]
pub struct MoodSign;

/// The face of a client who asked to get off, for a short time above the empty seat.
#[derive(Component)]
pub struct AngryFace {
    seconds_left: f32,
}

/// Turns towards the camera.
#[derive(Component)]
pub(super) struct FacesCamera;

/// The two faces, shared by all clients.
#[derive(Resource)]
struct Faces {
    worried: Handle<Mesh>,
    angry: Handle<Mesh>,
    material: Handle<StandardMaterial>,
}

/// Gives each client a sign, and shows it while the client is not calm.
pub struct SignPlugin;

impl Plugin for SignPlugin {
    fn build(&self, app: &mut App) {
        app.add_message::<RideLost>()
            .init_resource::<Dashboard>()
            .add_systems(Startup, draw_faces)
            .add_systems(
                Update,
                ((give_signs, show_moods).chain(), (take_angry_faces, show_angry_faces).chain()),
            )
            .add_systems(PostUpdate, face_the_camera.before(TransformSystems::Propagate));
    }
}

fn draw_faces(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    commands.insert_resource(Faces {
        worried: meshes.add(worried_face()),
        angry: meshes.add(angry_face()),
        // Unlit, so it reads the same in the shade.
        material: materials.add(StandardMaterial { unlit: true, ..default() }),
    });
}

fn give_signs(mut commands: Commands, faces: Res<Faces>, clients: Query<Entity, Added<Client>>) {
    for client in &clients {
        commands.entity(client).insert_if_new(Visibility::default()).with_child((
            Name::new("Mood sign"),
            MoodSign,
            FacesCamera,
            Mesh3d(faces.worried.clone()),
            MeshMaterial3d(faces.material.clone()),
            Transform::from_xyz(0.0, ABOVE, 0.0),
            Visibility::Hidden,
        ));
    }
}

fn show_moods(
    dashboard: Res<Dashboard>,
    page: Option<Res<Page>>,
    clients: Query<(&Client, &Children)>,
    mut signs: Query<&mut Visibility, With<MoodSign>>,
) {
    let hidden = takes_pictures(page);
    for (client, children) in &clients {
        let wanted = match client.mood() {
            _ if hidden => Visibility::Hidden,
            Mood::Calm => Visibility::Hidden,
            Mood::Worried | Mood::WantsOff if dashboard.faces => Visibility::Inherited,
            Mood::Worried | Mood::WantsOff => Visibility::Hidden,
        };
        for child in children {
            if let Ok(mut shown) = signs.get_mut(*child) {
                shown.set_if_neq(wanted);
            }
        }
    }
}

/// A client who wants to get off is gone at once, so the angry face stays above the seat.
fn show_angry_faces(
    mut commands: Commands,
    mut lost: MessageReader<RideLost>,
    (faces, dashboard): (Res<Faces>, Res<Dashboard>),
    bike: Query<Entity, With<Bike>>,
) {
    if lost.read().count() == 0 || !dashboard.faces {
        return;
    }
    let Ok(bike) = bike.single() else { return };
    commands.entity(bike).insert_if_new(Visibility::default()).with_child((
        Name::new("Angry face"),
        AngryFace { seconds_left: ANGRY_SECONDS },
        FacesCamera,
        Visibility::default(),
        Mesh3d(faces.angry.clone()),
        MeshMaterial3d(faces.material.clone()),
        Transform::from_translation(client::seat() + Vec3::Y * ABOVE),
    ));
}

fn take_angry_faces(
    mut commands: Commands,
    time: Res<Time>,
    page: Option<Res<Page>>,
    mut faces: Query<(Entity, &mut AngryFace, &mut Visibility)>,
) {
    let shown = if takes_pictures(page) { Visibility::Hidden } else { Visibility::Inherited };
    for (entity, mut face, mut visibility) in &mut faces {
        visibility.set_if_neq(shown);
        face.seconds_left -= time.delta_secs();
        if face.seconds_left <= 0.0 {
            commands.entity(entity).despawn();
        }
    }
}

/// The faces are flat. The bike leans and turns under them.
fn face_the_camera(
    camera: Query<&Transform, (Eye, Without<FacesCamera>)>,
    parents: Query<&GlobalTransform>,
    mut signs: Query<(&mut Transform, &ChildOf), With<FacesCamera>>,
) {
    let Ok(camera) = camera.single() else { return };
    for (mut sign, parent) in &mut signs {
        let Ok(parent) = parents.get(parent.parent()) else { continue };
        sign.rotation = parent.rotation().inverse() * camera.rotation;
    }
}

fn worried_face() -> Mesh {
    let mut face = Drawing::default();
    face.outlined(&ring(MIDDLE, 12, |_| 29.0), 2.5, RIPE_PLANTAIN);
    for x in [22.0, 42.0] {
        face.fill(&ring(Vec2::new(x, 30.0), 8, |_| 4.0), CHARCOAL);
    }
    let mouth = [(20.0, 47.0), (26.0, 42.0), (32.0, 46.0), (38.0, 42.0), (44.0, 47.0)];
    for line in [&[(14.0, 23.0), (25.0, 17.0)][..], &[(39.0, 17.0), (50.0, 23.0)], &mouth] {
        face.line(&line.iter().copied().map(Vec2::from).collect::<Vec<_>>(), 4.0, CHARCOAL);
    }
    face.mesh()
}

fn angry_face() -> Mesh {
    let mut face = Drawing::default();
    let spikes = |corner| if corner % 2 == 0 { 30.5 } else { 23.5 };
    face.outlined(&ring(MIDDLE, 20, spikes), 2.25, BIKE_RED);
    // Smaller than on the worried face, to stay inside the spikes.
    let inside = |point: Vec2| point * 0.86 + Vec2::new(4.5, 5.5);
    for x in [22.0, 42.0] {
        face.fill(&ring(inside(Vec2::new(x, 31.0)), 8, |_| 3.8), CREAM);
    }
    for (from, to) in [((13.0, 20.0), (27.0, 27.0)), ((37.0, 27.0), (51.0, 20.0))] {
        face.line(&[from, to].map(|point| inside(Vec2::from(point))), 3.9, CREAM);
    }
    let mouth = [(25.0, 41.0), (39.0, 41.0), (43.0, 50.0), (21.0, 50.0)];
    face.fill(&mouth.map(|point| inside(Vec2::from(point))), CREAM);
    face.mesh()
}

/// Corners around `middle`, clockwise from the top.
pub(super) fn ring(middle: Vec2, corners: u8, radius: impl Fn(u8) -> f32) -> Vec<Vec2> {
    (0..corners)
        .map(|corner| {
            let turn = TAU * f32::from(corner) / f32::from(corners);
            middle + radius(corner) * Vec2::new(turn.sin(), -turn.cos())
        })
        .collect()
}

/// Flat shapes on top of each other. Every shape lists its corners clockwise.
#[derive(Default)]
pub(super) struct Drawing {
    positions: Vec<[f32; 3]>,
    colors: Vec<[f32; 4]>,
    layer: f32,
}

impl Drawing {
    /// Fills a shape that has no corner hidden from its middle, one layer above the last one.
    pub(super) fn fill(&mut self, corners: &[Vec2], color: Color) {
        let middle = corners.iter().sum::<Vec2>() / corners.len() as f32;
        let color = color.to_linear().to_f32_array();
        let place = |point: Vec2| {
            let from_middle = (point - MIDDLE) * HEIGHT / BOX;
            [from_middle.x, -from_middle.y, self.layer]
        };
        for (&corner, &next) in corners.iter().zip(corners.iter().cycle().skip(1)) {
            // The camera sees a triangle whose corners go the other way round.
            self.positions.extend([middle, next, corner].map(place));
            self.colors.extend([color; 3]);
        }
        self.layer += LAYER;
    }

    /// Fills a shape, with a dark edge this wide on both sides of its outline.
    pub(super) fn outlined(&mut self, corners: &[Vec2], edge: f32, color: Color) {
        self.fill(&grown(corners, edge), CHARCOAL);
        self.fill(&grown(corners, -edge), color);
    }

    pub(super) fn line(&mut self, points: &[Vec2], width: f32, color: Color) {
        for (&from, &to) in points.iter().zip(points.iter().skip(1)) {
            let side = outwards(from, to) * width / 2.0;
            self.fill(&[from + side, to + side, to - side, from - side], color);
        }
    }

    pub(super) fn mesh(self) -> Mesh {
        Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::default())
            .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, self.positions)
            .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, self.colors)
    }
}

/// The direction out of a clockwise shape, from its side between two corners.
fn outwards(from: Vec2, to: Vec2) -> Vec2 {
    let along = (to - from).normalize_or_zero();
    Vec2::new(along.y, -along.x)
}

/// A clockwise shape with each side moved out by this much.
fn grown(corners: &[Vec2], by: f32) -> Vec<Vec2> {
    let count = corners.len();
    (0..count)
        .map(|index| {
            let corner = corners[index];
            let before = outwards(corners[(index + count - 1) % count], corner);
            let after = outwards(corner, corners[(index + 1) % count]);
            corner + (before + after) * by / (1.0 + before.dot(after))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use bevy::{mesh::VertexAttributeValues, time::TimeUpdateStrategy};

    use super::*;

    fn corners(mesh: &Mesh) -> Vec<Vec3> {
        let Some(VertexAttributeValues::Float32x3(positions)) =
            mesh.attribute(Mesh::ATTRIBUTE_POSITION)
        else {
            return Vec::new();
        };
        positions.iter().copied().map(Vec3::from).collect()
    }

    /// How far the edge of a face goes in and out, in metres: the outline without the colour.
    fn depth_of_outline(mesh: &Mesh) -> f32 {
        let edge = corners(mesh).into_iter().filter(|corner| corner.z == 0.0);
        let far: Vec<_> = edge.map(Vec3::length).filter(|length| *length > HEIGHT / 4.0).collect();
        far.iter().copied().fold(0.0, f32::max) - far.iter().copied().fold(HEIGHT, f32::min)
    }

    /// The budget is 60,000 triangles for the whole street, and two clients can have a sign.
    #[test]
    fn a_face_takes_few_triangles() {
        for face in [worried_face(), angry_face()] {
            assert!((1..=100).contains(&(corners(&face).len() / 3)));
        }
    }

    /// The camera does not draw the back of a triangle.
    #[test]
    fn every_triangle_looks_at_the_camera() {
        for face in [worried_face(), angry_face()] {
            for corner in corners(&face).chunks(3) {
                assert!((corner[1] - corner[0]).cross(corner[2] - corner[0]).z > 0.0, "{corner:?}");
            }
        }
    }

    #[test]
    fn the_two_faces_differ_without_their_colour() {
        assert!(depth_of_outline(&worried_face()) < 0.01);
        assert!(depth_of_outline(&angry_face()) > 0.05);
    }

    #[test]
    fn a_face_is_as_high_as_the_sign() {
        for face in [worried_face(), angry_face()] {
            let top = corners(&face).iter().map(|corner| corner.y).fold(0.0, f32::max);
            assert!((HEIGHT * 0.45..=HEIGHT * 0.56).contains(&top), "{top}");
        }
    }

    fn app() -> App {
        let mut app = App::new();
        app.init_resource::<Assets<Mesh>>()
            .init_resource::<Assets<StandardMaterial>>()
            .add_plugins((MinimalPlugins, TransformPlugin, SignPlugin));
        app
    }

    #[test]
    fn a_sign_turns_towards_the_camera_on_a_bike_that_turns() {
        let mut app = app();
        let camera = Transform::from_xyz(3.0, 4.0, 5.0).looking_at(Vec3::ZERO, Vec3::Y);
        app.world_mut().spawn((Camera3d::default(), camera));
        app.world_mut()
            .spawn((Client::default(), Transform::from_rotation(Quat::from_rotation_y(1.0))));
        (0..3).for_each(|_| app.update());
        let world = app.world_mut();
        let sign = world.query_filtered::<&GlobalTransform, With<MoodSign>>().single(world);
        assert!(sign.is_ok_and(|sign| sign.rotation().angle_between(camera.rotation) < 0.01));
    }

    #[test]
    fn the_angry_face_stays_two_seconds_above_the_empty_seat() {
        let mut app = app();
        app.insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(100)));
        app.world_mut().spawn((Bike, Transform::default()));
        app.world_mut().write_message(RideLost);
        let mut shown = 0;
        for _ in 0..40 {
            app.update();
            let world = app.world_mut();
            shown += world.query::<&AngryFace>().iter(world).count();
        }
        assert!((19..=21).contains(&shown), "{shown}");
    }
}
