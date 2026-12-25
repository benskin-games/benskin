//! What the player sees of a visit to a bar: how the driver goes in, the room, and his glass. The
//! visit itself is in `play/bar.rs`.
//!
//! The room stands where the bar stands, on a layer of its own. While the camera shows that layer, it
//! draws nothing of the street.

use bevy::{
    app::AnimationSystems, camera::visibility::RenderLayers, prelude::*,
    transform::TransformSystems,
};

use crate::{
    bar::{AtTheBar, Stage},
    drunk::HowDrunk,
    mirror::{Eye, seen_by_the_player},
    quality::{self, QualityChoice},
    view,
};

pub(crate) mod film;
mod grip;
mod people;
mod room;
mod shapes;
mod surfaces;

use surfaces::Loading;

/// The layer of the room. The layers 0 to 3 are those of the street and its mirrors.
const LAYER: usize = 4;
/// The light that the walls send back, in candela per square metre.
const AROUND: f32 = 170.0;

/// The room with everything in it.
#[derive(Component)]
pub(crate) struct Room;

/// How long the visit has been at its stage.
#[derive(Resource, Default)]
pub(crate) struct Film {
    loading: Option<Loading>,
    /// Since he came in, or went out, in seconds.
    pub(crate) since: f32,
    was_inside: bool,
}

/// The dark sheet over the picture at a cut.
#[derive(Component)]
struct Dark;

/// Shows the visits. It needs `WalkingPlugin` for the people.
pub struct BarViewPlugin;

impl Plugin for BarViewPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Film>()
            .init_resource::<HowDrunk>()
            .add_message::<crate::bar::BarNews>()
            .add_systems(Startup, hang_the_sheet)
            .add_systems(
                Update,
                (
                    (
                        build,
                        people::refuse,
                        people::hand_the_glass.run_if(any_with_component::<Room>),
                    )
                        .chain()
                        .run_if(any_with_component::<AtTheBar>),
                    film.after(view::follow),
                    close,
                    // The parts of a model come later than the model.
                    keep_inside,
                ),
            )
            .add_systems(
                PostUpdate,
                people::raise_the_arm.after(AnimationSystems).before(TransformSystems::Propagate),
            );
    }
}

fn hang_the_sheet(mut commands: Commands) {
    let node = Node {
        position_type: PositionType::Absolute,
        width: percent(100),
        height: percent(100),
        ..default()
    };
    commands.spawn((
        Dark,
        Name::new("Dark"),
        node,
        GlobalZIndex(1),
        BackgroundColor(Color::NONE),
        Visibility::Hidden,
    ));
}

type Made<'w> =
    (ResMut<'w, Assets<Image>>, ResMut<'w, Assets<Mesh>>, ResMut<'w, Assets<StandardMaterial>>);

/// Builds the room once the photos of its walls are there: he needs some seconds to walk in.
fn build(
    mut commands: Commands,
    mut film: ResMut<Film>,
    visit: Single<&AtTheBar>,
    rooms: Query<(), With<Room>>,
    tier: Option<Res<QualityChoice>>,
    assets: Res<AssetServer>,
    (mut images, mut meshes, mut materials): Made,
) {
    if !rooms.is_empty() {
        return;
    }
    let level = quality::now(tier);
    let loading = film.loading.get_or_insert_with(|| Loading::start(level, &assets));
    let Some(surfaces) = loading.surfaces(&mut images, &assets) else { return };
    commands
        .spawn((Name::new("Inside the bar"), Room, visit.bar, Visibility::default()))
        .with_children(|room| {
            room::build(room, &surfaces, &assets, (&mut meshes, &mut materials));
            people::come(room);
        });
}

fn close(
    mut commands: Commands,
    visits: Query<(), With<AtTheBar>>,
    rooms: Query<Entity, With<Room>>,
    mut film: ResMut<Film>,
) {
    if visits.is_empty() && film.loading.is_some() {
        *film = Film::default();
        rooms.iter().for_each(|room| commands.entity(room).despawn());
    }
}

type OnTheStreet = (Or<(With<Mesh3d>, With<PointLight>)>, Without<RenderLayers>);

/// Puts everything of the room on its layer.
fn keep_inside(
    mut commands: Commands,
    rooms: Query<Entity, With<Room>>,
    children: Query<&Children>,
    things: Query<(), OnTheStreet>,
) {
    for room in &rooms {
        for thing in children.iter_descendants(room).filter(|&it| things.contains(it)) {
            commands.entity(thing).insert(RenderLayers::layer(LAYER));
        }
    }
}

type Seen = (Entity, &'static mut Transform, &'static mut Projection, &'static RenderLayers);

/// Takes the camera from the street, and gives it back.
fn film(
    mut commands: Commands,
    (time, drunk): (Res<Time>, Res<HowDrunk>),
    mut film: ResMut<Film>,
    visit: Option<Single<(&AtTheBar, &Transform), Without<Camera3d>>>,
    rooms: Query<(), With<Room>>,
    camera: Option<Single<Seen, Eye>>,
    mut sheet: Single<(&mut BackgroundColor, &mut Visibility), With<Dark>>,
) {
    let Some(camera) = camera else { return };
    let (camera, mut place, mut projection, layers) = camera.into_inner();
    let (visit, walker) = visit.map_or((None, None), |it| (Some(it.0), Some(it.1)));
    let is_inside = visit.is_some_and(AtTheBar::is_inside);
    film.since = if is_inside == film.was_inside { film.since + time.delta_secs() } else { 0.0 };
    film.was_inside = is_inside;
    let shows_the_room = is_inside && !rooms.is_empty();
    let room = RenderLayers::layer(LAYER);
    if shows_the_room != (*layers == room) {
        let mut camera = commands.entity(camera);
        if shows_the_room {
            let around = Color::srgb_u8(0xff, 0xd8, 0xb0);
            camera.insert((room, AmbientLight { color: around, brightness: AROUND, ..default() }));
        } else {
            camera.remove::<AmbientLight>().insert(seen_by_the_player());
        }
    }
    let mut dark = 0.0;
    if let (Some(visit), Some(walker)) = (visit, walker) {
        let before =
            (visit.bar.rotation.inverse() * (walker.translation - visit.bar.translation)).z;
        (*place, dark) = match visit.stage {
            Stage::Inside => (
                film::inside(&visit.bar, film.since, drunk.0.beers()),
                if rooms.is_empty() { 1.0 } else { film::dark_after(film.since) },
            ),
            Stage::Enters(_) => (film::outside(&visit.bar, before), film::dark_outside(before)),
            Stage::Leaves => (film::outside(&visit.bar, before), film::dark_after(film.since)),
        };
        if let Projection::Perspective(lens) = &mut *projection {
            lens.fov = film::field(lens.aspect_ratio);
        }
    } else if !drunk.0.is_sober() {
        let sways = film::sway(time.elapsed_secs(), drunk.0.beers());
        place.rotation *= Quat::from_rotation_z(sways);
    }
    let (color, seen) = &mut *sheet;
    color.set_if_neq(BackgroundColor(Color::BLACK.with_alpha(dark)));
    seen.set_if_neq(if dark > 0.0 { Visibility::Inherited } else { Visibility::Hidden });
}
