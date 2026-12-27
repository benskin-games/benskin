//! What lies and stands around the line of a check, in one mesh made of the models of the game.

use std::collections::HashMap;

use benskin_sim::checkpoint::{Officer, PULLED_OVER};
use bevy::{gltf::Gltf, prelude::*};

use super::height;
use crate::{
    finish::Stuff,
    ground::Shape,
    officers,
    police::{BESIDE, Check},
    rider_models::Shapes,
    soup::{Skin, Soup, Spare},
    view::CREAM,
};

const CONE: &str = "prop-traffic-cone";
const PARASOL: &str = "prop-parasol-yellow";
const CHAIR: &str = "prop-chair-blue";
const TABLE: &str = "prop-plastic-table";
const BRANCH: &str = "prop-branch";
const PROPS: [&str; 5] = [CONE, PARASOL, CHAIR, TABLE, BRANCH];

/// The branch keeps its largest leaves, up to this many triangles.
const BRANCH_AT_MOST: usize = 760;

/// How long the branch on a boardwalk is, as a share of the whole one: it does not reach over the edges.
const SHORTER: f32 = 0.68;

/// Where the driver stops to talk: how wide and how long the place is, and how far before the line its
/// middle is, in metres.
const PLACE: Vec2 = Vec2::new(3.0, 3.5);
const BEFORE: f32 = 5.0;
/// How wide the lime around it is, and how far it reaches above and below the ground, in metres.
const LIME: Vec3 = Vec3::new(0.1, 0.03, 0.1);
/// Half the length and half the thickness of the rope across the road, in metres.
const ROPE: Vec2 = Vec2::new(4.0, 0.03);
/// The lime and the rope follow the ground in steps of about this length, in metres.
const STEP: f32 = 0.5;

/// The files of what stands around a check.
#[derive(Resource)]
struct Files(HashMap<String, Handle<Gltf>>);

/// The file of the light copy of a prop. The branch has none.
fn light(name: &str) -> String {
    format!("{name}-light")
}

/// This check has everything around its line.
#[derive(Component)]
struct Laid;

/// Lays out what is around each check.
pub(super) struct ScenePlugin;

impl Plugin for ScenePlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, load).add_systems(Update, lay);
    }
}

fn load(mut commands: Commands, assets: Res<AssetServer>) {
    let light = PROPS.into_iter().filter(|&name| name != BRANCH).map(light);
    let names = PROPS.into_iter().map(String::from).chain(light);
    let file = |name: String| (name.clone(), assets.load(format!("models/{name}.glb")));
    commands.insert_resource(Files(names.map(file).collect()));
}

fn lay(
    mut commands: Commands,
    assets: Res<AssetServer>,
    files: Res<Files>,
    shapes: Shapes,
    shape: Res<Shape>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    checks: Query<(Entity, &Check, &Transform), Without<Laid>>,
) {
    if checks.is_empty() {
        return;
    }
    let states =
        || files.0.iter().map(|(name, it)| (name, assets.recursive_dependency_load_state(it)));
    if !states().all(|(_, it)| it.is_loaded() || it.is_failed()) {
        return;
    }
    for (name, _) in states().filter(|(_, it)| it.is_failed()) {
        error!(
            "cannot load models/{name}.glb: a police check goes without it. Install the game again, or restore the file from git."
        );
    }
    let props = PROPS.into_iter().filter_map(|name| {
        let whole = files.0.get(name)?;
        let Some(light) = files.0.get(&light(name)) else {
            let mut branch = Soup::default();
            for part in shapes.parts(whole, |color| color) {
                branch.join(part.soup);
            }
            return Some((name, branch.simpler(BRANCH_AT_MOST, Spare::Small)));
        };
        Some((name, shapes.light_copy(light, whole)?))
    });
    let props = props.collect();
    for (entity, check, line) in &checks {
        let ground = |x: f32, z: f32| height(&shape, line, x, z);
        let scene = if check.is_on_planks() {
            on_planks(check.side(), &props, ground)
        } else {
            scene(check.officer(), check.side(), &props, ground)
        };
        let look = (Mesh3d(assets.add(scene.mesh())), MeshMaterial3d(materials.add(Color::WHITE)));
        commands.entity(entity).insert((Laid, look));
    }
}

/// Everything around the line of a check, for a player who comes from `+z`. `side` is the side of
/// the officer: -1 or 1. Each piece stands on the ground below it.
fn scene(
    who: Officer,
    side: f32,
    props: &HashMap<&'static str, Soup>,
    ground: impl Fn(f32, f32) -> f32,
) -> Soup {
    let mut scene = place_to_talk(side, &ground);
    let mut put = |name: &str, x: f32, z: f32, turned: f32| {
        let place = Transform::from_xyz(x, ground(x, z), z);
        if let Some(prop) = props.get(name) {
            scene.add(prop, place.with_rotation(Quat::from_rotation_y(turned)));
        }
    };
    let at = side * BESIDE;
    match who {
        Officer::Honest => {
            for x in [-3.5, -1.2, 1.2, 3.5] {
                put(CONE, x, 0.0, x);
            }
        }
        Officer::Corrupt => {
            // He sits in the shade, beside the table where the money goes.
            put(CHAIR, at, officers::BEFORE, 0.0);
            put(PARASOL, at, 0.4, 0.3);
            put(TABLE, at - side * 1.1, officers::BEFORE, 0.0);
            scene.join(rope(&ground));
        }
        Officer::Impostor => put(BRANCH, 0.0, 0.0, 0.12 * side),
    }
    scene
}

/// A shorter branch across the planks. Nobody paints a place to talk there.
fn on_planks(
    side: f32,
    props: &HashMap<&'static str, Soup>,
    ground: impl Fn(f32, f32) -> f32,
) -> Soup {
    let mut scene = Soup::default();
    let place = Transform::from_xyz(0.0, ground(0.0, 0.0), 0.0)
        .with_rotation(Quat::from_rotation_y(0.12 * side))
        .with_scale(Vec3::splat(SHORTER));
    if let Some(branch) = props.get(BRANCH) {
        scene.add(branch, place);
    }
    scene
}

/// Places from one end to the other, in steps of about [`STEP`].
fn steps(from: Vec2, to: Vec2) -> impl Iterator<Item = Vec2> {
    let count = (from.distance(to) / STEP).ceil().max(1.0) as u16;
    (0..=count).map(move |step| from.lerp(to, f32::from(step) / f32::from(count)))
}

/// Whoever wants to talk stops here, beside the officer: lines of lime on the ground around the place.
fn place_to_talk(side: f32, ground: &impl Fn(f32, f32) -> f32) -> Soup {
    let near = side * PULLED_OVER;
    let far = near + side * PLACE.x;
    let (first, last) = (BEFORE - PLACE.y / 2.0, BEFORE + PLACE.y / 2.0);
    let corners = [(near, first), (near, last), (far, last), (far, first), (near, first)];
    let color = CREAM.to_linear().to_f32_array();
    let mut triangles = Vec::new();
    for pair in corners.map(Vec2::from).windows(2) {
        let across = (pair[1] - pair[0]).perp().normalize_or_zero() * LIME.x / 2.0;
        let places: Vec<Vec2> = steps(pair[0], pair[1]).collect();
        // Down one side of the line, over it, and down the other side.
        let rim = |at: Vec2| {
            [(-1.0, -LIME.z), (-1.0, LIME.y), (1.0, LIME.y), (1.0, -LIME.z)].map(|(aside, up)| {
                let at = at + across * aside;
                Vec3::new(at.x, ground(at.x, at.y) + up, at.y)
            })
        };
        for piece in places.windows(2) {
            let (here, next) = (rim(piece[0]), rim(piece[1]));
            for at in 0..3 {
                let (a, b, c, d) = (here[at], here[at + 1], next[at + 1], next[at]);
                triangles.extend([[a, b, c], [a, c, d]].map(|corners| (corners, color)));
            }
        }
    }
    Soup::flat(triangles)
}

/// A rope across the road.
fn rope(ground: &impl Fn(f32, f32) -> f32) -> Soup {
    let path = steps(Vec2::NEG_X * ROPE.x, Vec2::X * ROPE.x)
        .map(|at| (Vec3::new(at.x, ground(at.x, 0.0) + ROPE.y, 0.0), ROPE.y));
    Soup::tube(&path.collect::<Vec<_>>(), 6, Skin(CREAM, Stuff::Plain))
}

#[cfg(test)]
mod tests {
    use benskin_sim::spots::ON_PLANKS;
    use bevy::camera::primitives::MeshAabb;

    use super::*;

    /// A flat stand-in as long and as wide as the branch of `models/prop-branch.glb`.
    fn branch() -> Soup {
        let (x, z) = (2.645, 1.207);
        let [a, b, c, d] = [(-x, -z), (x, -z), (x, z), (-x, z)].map(|(x, z)| Vec3::new(x, 0.0, z));
        Soup::flat(vec![([a, c, b], [1.0; 4]), ([a, d, c], [1.0; 4])])
    }

    #[test]
    fn the_branch_on_a_boardwalk_stays_on_its_planks() {
        let props = HashMap::from([(BRANCH, branch())]);
        for side in [-1.0, 1.0] {
            let scene = on_planks(side, &props, |_, _| 0.0).mesh();
            let bounds = scene.get_aabb().unwrap();
            // Half the width of a wide boardwalk is 1.9 m.
            assert!(bounds.half_extents.x > ON_PLANKS && bounds.half_extents.x < 1.9, "{bounds:?}");
        }
    }
}
