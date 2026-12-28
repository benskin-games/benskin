//! The meshes of the bikes that the other riders ride, made from the files of the player's bike.

use std::{collections::HashMap, f32::consts::FRAC_PI_2};

use benskin_sim::{quality::Level, traffic::Manner};
use bevy::{
    ecs::system::SystemParam,
    gltf::{Gltf, GltfMaterial, GltfMesh, GltfNode, GltfPrimitive},
    prelude::*,
};

use crate::{
    bike_view::BETWEEN_THE_AXLES,
    quality::{self, QualityChoice},
    riders::load_behind,
    riders_view::{BIKE_COLORS, LIGHT},
    soup::{Soup, Spare},
    town_view::texel,
    view::CHARCOAL,
};

const BIKE: &str = "models/player-bike-light.glb";
/// The same bike with many more triangles, for riders right beside the player.
const FINE_BIKE: &str = "models/player-bike.glb";
const MATTRESS: &str = "models/prop-mattress.glb";
/// The two wheels turn: these parts are not in the mesh of the bike.
const WHEEL_PARTS: [&str; 2] = ["wheel_", "tyre_"];
const REAR_WHEEL: [&str; 2] = ["wheel_rear", "tyre_rear"];
const FRONT_WHEEL: &str = "wheel_front";
const HEADLAMP: &str = "headlamp_glass";
/// Nobody turns the bike over on its stand.
const STAND: &str = "stand";
/// Radius of a wheel, in metres.
pub(super) const WHEEL_RADIUS: f32 = 0.31;
/// Radius and thickness of the glass of the headlamp when it is lit, in metres.
const GLASS: Vec2 = Vec2::new(0.11, 0.03);

/// What the bike keeps at the lightest level: at most this many triangles of each part, and whether the
/// part keeps its curves. The other parts are small.
const ON_LOW: [(&str, usize, Spare); 11] = [
    ("frame", 285, Spare::Curves),
    ("engine", 180, Spare::Small),
    ("exhaust", 54, Spare::Curves),
    ("tank", 216, Spare::Small),
    ("seat", 174, Spare::Small),
    ("handlebar", 180, Spare::Curves),
    ("fork_lower", 36, Spare::Curves),
    ("mudguard_front", 36, Spare::Curves),
    ("mudguard_rear", 36, Spare::Curves),
    ("headlamp", 30, Spare::Curves),
    ("rack", 36, Spare::Curves),
];
/// The tyre and the rim of a wheel there: their radius and their width, in metres.
const TYRE: Vec2 = Vec2::new(WHEEL_RADIUS, 0.09);
const RIM: Vec2 = Vec2::new(0.24, 0.1);
const RIM_COLOR: Color = Color::srgb_u8(0x9f, 0xa8, 0xab);
/// How many sides such a wheel has.
const SIDES: u32 = 16;
/// Where a mattress lies: its lowest side, above the ground, in metres.
const RACK: f32 = 0.8;
/// Width and height of the mattress in its file, in metres.
const MATTRESS_IN_ITS_FILE: Vec2 = Vec2::new(1.432, 0.524);
/// Height of a mattress, in metres.
const MATTRESS_HEIGHT: f32 = 0.62;

#[derive(Resource)]
pub(super) struct Files {
    bike: Handle<Gltf>,
    mattress: Handle<Gltf>,
}

/// The file of the fine bike, and its paints that are still to make: one in each frame.
#[derive(Resource)]
pub(super) struct FineFile {
    bike: Handle<Gltf>,
    left: Vec<usize>,
}

/// The bikes with all their triangles, once a level that shows them has made them.
#[derive(Resource, Default)]
pub(super) struct FineBikes {
    pub(super) looks: HashMap<Paint, Handle<Mesh>>,
    pub(super) wheel: Handle<Mesh>,
}

/// The bike of the player, with a thief on it.
pub(crate) const STOLEN: Paint = Paint { color: BIKE_COLORS.len(), has_mattress: false };

/// One bike with or without a mattress, in one colour.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) struct Paint {
    pub(super) color: usize,
    pub(super) has_mattress: bool,
}

/// The meshes of the bikes: they share one material.
#[derive(Resource)]
pub(crate) struct Bikes {
    /// Without its wheels, then all of it with few triangles.
    pub(super) looks: HashMap<Paint, [Handle<Mesh>; 2]>,
    /// The second look again, to join it with who sits on it.
    pub(super) simple: HashMap<Paint, Soup>,
    pub(super) wheel: Handle<Mesh>,
    /// Front and rear, in the space of the model.
    pub(super) axles: [Vec3; 2],
    pub(super) glass: Handle<Mesh>,
    pub(super) headlamp: Vec3,
    pub(crate) painted: Handle<StandardMaterial>,
    pub(super) glowing: Handle<StandardMaterial>,
}

#[cfg(test)]
impl Bikes {
    /// Only this look, for the tests.
    pub(super) fn with_one_look(paint: Paint, look: [Handle<Mesh>; 2]) -> Self {
        Self {
            looks: HashMap::from([(paint, look)]),
            simple: HashMap::new(),
            wheel: Handle::default(),
            axles: [Vec3::ZERO; 2],
            glass: Handle::default(),
            headlamp: Vec3::ZERO,
            painted: Handle::default(),
            glowing: Handle::default(),
        }
    }
}

pub(super) fn load(mut commands: Commands, assets: Res<AssetServer>) {
    commands.insert_resource(Files { bike: assets.load(BIKE), mattress: assets.load(MATTRESS) });
}

/// What is needed to read the triangles of a file.
#[derive(SystemParam)]
pub(crate) struct Shapes<'w> {
    files: Res<'w, Assets<Gltf>>,
    nodes: Res<'w, Assets<GltfNode>>,
    shapes: Res<'w, Assets<GltfMesh>>,
    meshes: Res<'w, Assets<Mesh>>,
    materials: Res<'w, Assets<GltfMaterial>>,
    images: Res<'w, Assets<Image>>,
}

impl Shapes<'_> {
    /// The parts of a file by their names, each where it is in the model.
    pub(crate) fn parts(
        &self,
        file: &Handle<Gltf>,
        paint: impl Fn([f32; 4]) -> [f32; 4],
    ) -> Vec<Piece> {
        let Some(file) = self.files.get(file) else { return Vec::new() };
        let nodes = || file.nodes.iter().filter_map(|it| self.nodes.get(it));
        let is_inside = |name: &str| {
            nodes().any(|it| {
                it.children.iter().any(|it| self.nodes.get(it).is_some_and(|it| it.name == name))
            })
        };
        let mut parts = Vec::new();
        let mut left: Vec<(&GltfNode, Transform)> =
            nodes().filter(|it| !is_inside(&it.name)).map(|it| (it, it.transform)).collect();
        while let Some((node, place)) = left.pop() {
            let children = node.children.iter().filter_map(|it| self.nodes.get(it));
            left.extend(children.map(|it| (it, place * it.transform)));
            let mut soup = Soup::default();
            let shapes = node.mesh.as_ref().and_then(|it| self.shapes.get(it));
            for shape in shapes.iter().flat_map(|it| &it.primitives) {
                if let Some(own) = self.read(shape, &paint) {
                    soup.add(&own, place);
                }
            }
            parts.push(Piece { name: node.name.clone(), soup, at: place.translation });
        }
        parts
    }

    /// The light copy of a model with one part. It has no picture of its own, so it takes its colours
    /// from the one of the whole model.
    pub(crate) fn light_copy(&self, light: &Handle<Gltf>, whole: &Handle<Gltf>) -> Option<Soup> {
        let shape =
            |file| self.shapes.get(self.files.get(file)?.meshes.first()?)?.primitives.first();
        let picture = self.materials.get(shape(whole)?.material.as_ref()?)?;
        let image = self.images.get(picture.base_color_texture.as_ref()?)?;
        Soup::read(self.meshes.get(&shape(light)?.mesh)?, |at| texel(image, at))
    }

    /// A mesh made of the first part of this file, in the colours of its picture.
    pub(super) fn painted_as_in(&self, file: &Handle<Gltf>, mesh: &Mesh) -> Option<Soup> {
        let shape = self.shapes.get(self.files.get(file)?.meshes.first()?)?.primitives.first()?;
        let picture = self.materials.get(shape.material.as_ref()?)?.base_color_texture.as_ref()?;
        let image = self.images.get(picture)?;
        Soup::read(mesh, |at| texel(image, at))
    }

    fn read(&self, shape: &GltfPrimitive, paint: impl Fn([f32; 4]) -> [f32; 4]) -> Option<Soup> {
        let texture = self.materials.get(shape.material.as_ref()?)?.base_color_texture.as_ref()?;
        let image = self.images.get(texture)?;
        Soup::read(self.meshes.get(&shape.mesh)?, |at| paint(texel(image, at)))
    }
}

/// A named part of a model.
pub(crate) struct Piece {
    pub(crate) name: String,
    pub(crate) soup: Soup,
    at: Vec3,
}

/// All parts together, but only those that `keeps` wants.
fn joined(parts: &[Piece], keeps: impl Fn(&str) -> bool) -> Soup {
    let mut all = Soup::default();
    for part in parts.iter().filter(|it| keeps(&it.name)) {
        all.add(&part.soup, Transform::IDENTITY);
    }
    all
}

/// The bike for the lightest level, with its wheels.
fn simple_bike(parts: &[Piece], axles: [Vec3; 2]) -> Soup {
    let mut bike = Soup::default();
    for (part, most, spare) in ON_LOW {
        bike.add(&joined(parts, |name| name == part).simpler(most, spare), Transform::IDENTITY);
    }
    for (Vec2 { x: radius, y: width }, color) in [(TYRE, CHARCOAL), (RIM, RIM_COLOR)] {
        let round = Cylinder::new(radius, width).mesh().resolution(SIDES).build();
        let color = color.to_linear().to_f32_array();
        for axle in axles {
            // A cylinder stands on its end.
            let place =
                Transform::from_translation(axle).with_rotation(Quat::from_rotation_x(FRAC_PI_2));
            if let Some(round) = Soup::read(&round, |_| color) {
                bike.add(&round, place);
            }
        }
    }
    bike
}

/// Also where another part keeps the light away. The orange of the indicators has more blue in it.
fn is_yellow([red, green, blue, _]: [f32; 4]) -> bool {
    red > 0.06 && green > 0.3 * red && blue < 0.1 * red
}

fn is_wheel(name: &str) -> bool {
    WHEEL_PARTS.iter().any(|it| name.starts_with(it))
}

/// The rear wheel, seen from its axle.
fn wheel_of(parts: &[Piece]) -> Soup {
    let axle = parts.iter().find(|it| it.name == REAR_WHEEL[0]).map_or(Vec3::ZERO, |it| it.at);
    let mut wheel = Soup::default();
    let rear = joined(parts, |name| REAR_WHEEL.contains(&name));
    wheel.add(&rear, Transform::from_translation(-axle));
    wheel
}

/// Opens the fine bike the first time that a level shows it.
pub(super) fn open_the_fine_bike(
    mut commands: Commands,
    assets: Res<AssetServer>,
    tier: Option<Res<QualityChoice>>,
) {
    if quality::now(tier) == Level::Full {
        let left = (0..=STOLEN.color).collect();
        commands.insert_resource(FineFile { bike: assets.load(FINE_BIKE), left });
        commands.init_resource::<FineBikes>();
    }
}

/// Paints the fine bike, once its file is there.
pub(super) fn build_fine_bikes(
    mut commands: Commands,
    assets: Res<AssetServer>,
    mut file: ResMut<FineFile>,
    mut fine: ResMut<FineBikes>,
    shapes: Shapes,
) {
    let state = assets.recursive_dependency_load_state(&file.bike);
    if state.is_failed() {
        error!(
            "cannot load {FINE_BIKE}: the other riders keep simpler bikes. Install the game again, or restore the file from git."
        );
        file.left.clear();
    }
    if !state.is_loaded() {
        return;
    }
    let Some(color) = file.left.pop() else {
        // The meshes hold all of it now.
        commands.remove_resource::<FineFile>();
        return;
    };
    let paint = BIKE_COLORS.get(color).map(|it| it.to_linear().to_f32_array());
    let painted = |own| paint.filter(|_| is_yellow(own)).unwrap_or(own);
    let parts = shapes.parts(&file.bike, painted);
    if fine.looks.is_empty() {
        fine.wheel = assets.add(wheel_of(&parts).mesh());
    }
    let whole = joined(&parts, |name| !is_wheel(name) && name != STAND);
    fine.looks.insert(Paint { color, has_mattress: false }, assets.add(whole.mesh()));
}

/// Once both files are there: makes the bikes of all colours.
pub(super) fn build_bikes(
    mut commands: Commands,
    assets: Res<AssetServer>,
    files: Res<Files>,
    shapes: Shapes,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let state = [&files.bike, &files.mattress].map(|it| assets.recursive_dependency_load_state(it));
    if state.iter().any(|it| it.is_failed()) {
        error!(
            "cannot load {BIKE} or {MATTRESS}: boxes stand in for the other riders. Install the game again, or restore the file from git."
        );
        commands.remove_resource::<Files>();
        return;
    }
    if !state.iter().all(|it| it.is_loaded()) {
        return;
    }
    commands.remove_resource::<Files>();
    let mattress = joined(&shapes.parts(&files.mattress, |color| color), |_| true);
    let parts = shapes.parts(&files.bike, |color| color);
    let at = |name: &str| parts.iter().find(|it| it.name == name).map_or(Vec3::ZERO, |it| it.at);
    let axles = [at(FRONT_WHEEL), at(REAR_WHEEL[0])];
    let mut looks = HashMap::new();
    let mut simple_ones = HashMap::new();
    let own =
        [&joined(&parts, |name| !is_wheel(name) && name != STAND), &simple_bike(&parts, axles)];
    looks.insert(STOLEN, own.map(|bike| assets.add(bike.mesh())));
    for (color, paint) in BIKE_COLORS.iter().enumerate() {
        let paint = paint.to_linear().to_f32_array();
        // The player's bike is the only yellow one.
        let parts = shapes.parts(&files.bike, |color| if is_yellow(color) { paint } else { color });
        let whole = joined(&parts, |name| !is_wheel(name) && name != STAND);
        let simple = simple_bike(&parts, axles);
        for has_mattress in [false, true] {
            let paint = Paint { color, has_mattress };
            let both = [&whole, &simple].map(|bike| {
                let mut bike = bike.clone();
                if has_mattress {
                    bike.add(&mattress, on_the_rack());
                }
                bike
            });
            looks.insert(paint, both.each_ref().map(|bike| assets.add(bike.mesh())));
            let [_, simple] = both;
            simple_ones.insert(paint, simple);
        }
    }
    let headlamp = joined(&parts, |name| name == HEADLAMP).middle();
    commands.insert_resource(Bikes {
        looks,
        simple: simple_ones,
        wheel: assets.add(wheel_of(&parts).mesh()),
        axles,
        // Ahead is `-z`, as for its glow.
        glass: assets.add(
            Mesh::from(Cylinder::new(GLASS.x, GLASS.y))
                .rotated_by(Quat::from_rotation_x(FRAC_PI_2)),
        ),
        headlamp,
        painted: materials.add(Color::WHITE),
        glowing: materials.add(StandardMaterial { base_color: LIGHT, unlit: true, ..default() }),
    });
}

/// Where a mattress lies in the space of the bike's model, which looks towards `-x`.
fn on_the_rack() -> Transform {
    let wide = 2.0 * Manner::WithMattress.half_width() / MATTRESS_IN_ITS_FILE.x;
    let behind = load_behind(Manner::WithMattress) + BETWEEN_THE_AXLES;
    Transform::from_xyz(behind, RACK, 0.0)
        .with_rotation(Quat::from_rotation_y(FRAC_PI_2))
        .with_scale(Vec3::new(wide, MATTRESS_HEIGHT / MATTRESS_IN_ITS_FILE.y, 1.0))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_mattress_is_as_wide_as_what_it_touches() {
        let place = on_the_rack();
        let half = place.transform_point(Vec3::X * MATTRESS_IN_ITS_FILE.x / 2.0).z.abs();
        assert!((half - Manner::WithMattress.half_width()).abs() < 1e-3, "{half} m");
    }

    #[test]
    fn only_the_paint_of_the_player_counts_as_yellow() {
        let linear = |color: Color| color.to_linear().to_f32_array();
        assert!(is_yellow(linear(crate::view::RIPE_PLANTAIN)));
        // The last one is the orange of the indicators.
        let orange = Color::srgb_u8(0xff, 0xc8, 0x70);
        for color in BIKE_COLORS.into_iter().chain([CHARCOAL, orange]) {
            assert!(!is_yellow(linear(color)));
        }
    }
}
