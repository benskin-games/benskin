//! The meshes of the bikes that the other riders ride, made once from the file of the player's bike.

use std::{collections::HashMap, f32::consts::FRAC_PI_2};

use benskin_sim::traffic::Manner;
use bevy::{
    ecs::system::SystemParam,
    gltf::{Gltf, GltfMaterial, GltfMesh, GltfNode, GltfPrimitive},
    prelude::*,
};

use crate::{
    bike_view::BETWEEN_THE_AXLES,
    riders::load_behind,
    riders_view::{BIKE_COLORS, LIGHT},
    soup::{Soup, Spare},
    town_view::texel,
    view::CHARCOAL,
};

const BIKE: &str = "models/bike.glb";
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
const ON_LOW: [(&str, usize, Spare); 7] = [
    ("frame", 380, Spare::Curves),
    ("tank", 144, Spare::Small),
    ("seat", 134, Spare::Small),
    ("handlebar", 130, Spare::Curves),
    ("mudguard_front", 24, Spare::Curves),
    ("headlamp", 12, Spare::Curves),
    ("rack", 24, Spare::Curves),
];
/// The tyre and the rim of a wheel there: their radius and their width, in metres.
const TYRE: Vec2 = Vec2::new(WHEEL_RADIUS, 0.09);
const RIM: Vec2 = Vec2::new(0.24, 0.1);
const RIM_COLOR: Color = Color::srgb_u8(0x9f, 0xa8, 0xab);
/// How many sides such a wheel has.
const SIDES: u32 = 12;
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
    pub(super) wheel: Handle<Mesh>,
    /// Front and rear, in the space of the model.
    pub(super) axles: [Vec3; 2],
    pub(super) glass: Handle<Mesh>,
    pub(super) headlamp: Vec3,
    pub(super) painted: Handle<StandardMaterial>,
    pub(super) glowing: Handle<StandardMaterial>,
}

pub(super) fn load(mut commands: Commands, assets: Res<AssetServer>) {
    commands.insert_resource(Files { bike: assets.load(BIKE), mattress: assets.load(MATTRESS) });
}

/// What is needed to read the triangles of a file.
#[derive(SystemParam)]
pub(super) struct Shapes<'w> {
    files: Res<'w, Assets<Gltf>>,
    nodes: Res<'w, Assets<GltfNode>>,
    shapes: Res<'w, Assets<GltfMesh>>,
    meshes: Res<'w, Assets<Mesh>>,
    materials: Res<'w, Assets<GltfMaterial>>,
    images: Res<'w, Assets<Image>>,
}

impl Shapes<'_> {
    /// The parts of a file by their names, each where it is in the model.
    fn parts(&self, file: &Handle<Gltf>, paint: impl Fn([f32; 4]) -> [f32; 4]) -> Vec<Piece> {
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

    fn read(&self, shape: &GltfPrimitive, paint: impl Fn([f32; 4]) -> [f32; 4]) -> Option<Soup> {
        let texture = self.materials.get(shape.material.as_ref()?)?.base_color_texture.as_ref()?;
        let image = self.images.get(texture)?;
        Soup::read(self.meshes.get(&shape.mesh)?, |at| paint(texel(image, at)))
    }
}

/// A named part of a model.
struct Piece {
    name: String,
    soup: Soup,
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

fn is_yellow([red, green, blue, _]: [f32; 4]) -> bool {
    red > 0.2 && green > 0.3 * red && blue < 0.2 * red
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
    let is_wheel = |name: &str| WHEEL_PARTS.iter().any(|it| name.starts_with(it));
    let parts = shapes.parts(&files.bike, |color| color);
    let at = |name: &str| parts.iter().find(|it| it.name == name).map_or(Vec3::ZERO, |it| it.at);
    let axles = [at(FRONT_WHEEL), at(REAR_WHEEL[0])];
    let mut looks = HashMap::new();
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
            let meshes = [&whole, &simple].map(|bike| {
                let mut bike = bike.clone();
                if has_mattress {
                    bike.add(&mattress, on_the_rack());
                }
                assets.add(bike.mesh())
            });
            looks.insert(Paint { color, has_mattress }, meshes);
        }
    }
    let mut wheel = Soup::default();
    let rear = joined(&parts, |name| REAR_WHEEL.contains(&name));
    wheel.add(&rear, Transform::from_translation(-axles[1]));
    let headlamp = joined(&parts, |name| name == HEADLAMP).middle();
    commands.insert_resource(Bikes {
        looks,
        wheel: assets.add(wheel.mesh()),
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
        for color in BIKE_COLORS.into_iter().chain([CHARCOAL]) {
            assert!(!is_yellow(linear(color)));
        }
    }
}
