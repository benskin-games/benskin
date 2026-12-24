//! The models of the other riders, on their bikes and with their loads. Their arms and their heads
//! show what they are about to do.
//!
//! The boxes of [`riders_view`](crate::riders_view) stand in for them until everything is loaded,
//! and far away on the lowest tier.

use std::{collections::HashMap, f32::consts::FRAC_PI_2};

use benskin_sim::{
    quality::Quality,
    traffic::{Manner, Side, Signals},
};
use bevy::{
    app::AnimationSystems,
    gltf::{Gltf, GltfMaterial, GltfMesh, GltfNode},
    prelude::*,
    transform::TransformSystems,
};

use crate::{
    bike,
    bike_view::BETWEEN_THE_AXLES,
    client::Passenger,
    quality::QualityChoice,
    riders::{OtherRider, load_behind},
    riders_view::{BIKE_COLORS, LIGHT, LOOKS_ASIDE, arm_up},
    soup::{Soup, Spare},
    town_view::texel,
    view::CHARCOAL,
    walking::{CARRIED, DrawnNear, Going, Keeps, Model, RIDE, STEER, Shown},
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
const WHEEL_RADIUS: f32 = 0.31;
/// Radius of the light that says "I keep my line", in metres.
const GLOW: f32 = 0.16;

/// What the bike keeps on the lowest tier: at most this many triangles of each part, and whether the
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
/// How near a rider is on the lowest tier before their model shows, in metres.
const NEAR: f32 = 10.0;
/// The same with a goat, which is a second model.
const NEAR_WITH_A_GOAT: f32 = 6.0;

/// The middle of the clip [`STEER`], where the handlebar is straight, in seconds.
const STRAIGHT: f32 = 0.5;
/// Who sits behind a rider with three clients, and how far behind the middle of the bike, in metres.
const CLIENTS: [(Passenger, f32); 3] =
    [(Passenger::LateStudent, 0.46), (Passenger::Grandfather, 0.74), (Passenger::GoatOwner, 1.0)];
/// Height of the feet of a goat on a lap, above the ground, in metres.
const LAP: f32 = 0.72;
/// Where a mattress lies: its lowest side, above the ground, in metres.
const RACK: f32 = 0.8;
/// Width and height of the mattress in its file, in metres.
const MATTRESS_IN_ITS_FILE: Vec2 = Vec2::new(1.432, 0.524);
/// Height of a mattress, in metres.
const MATTRESS_HEIGHT: f32 = 0.62;

/// How fast an arm rises and a head turns, per second.
const SIGNALS: f32 = 10.0;
/// How far an arm that is up leans to its side.
const UP_LEANS: f32 = 0.2;

/// Who rides one of the other moto-taxis.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum RiderKind {
    /// In the shirt of a football team.
    Football,
    /// The rival, always faster.
    Rival,
    /// A woman.
    Woman,
    /// An old man who rode all his life.
    Elder,
}

impl RiderKind {
    /// Every kind.
    pub const ALL: [Self; 4] = [Self::Football, Self::Rival, Self::Woman, Self::Elder];

    /// The rider with this number. The same rider has another colour of bike four numbers later.
    fn of(number: u32) -> Self {
        let number = number as usize;
        Self::ALL[(number + number / BIKE_COLORS.len()) % Self::ALL.len()]
    }

    pub(crate) fn name(self) -> &'static str {
        match self {
            Self::Football => "rider-football",
            Self::Rival => "rider-rival",
            Self::Woman => "rider-woman",
            Self::Elder => "rider-elder",
        }
    }
}

/// Shows the models of the other riders. It needs `WalkingPlugin` and `RidersViewPlugin`.
pub struct RiderModelsPlugin;

impl Plugin for RiderModelsPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, load)
            .add_systems(
                Update,
                (
                    build_bikes.run_if(resource_exists::<Files>),
                    (dress, choose_the_bike).chain().run_if(resource_exists::<Bikes>),
                    find_the_limbs,
                    turn_wheels,
                    shine,
                ),
            )
            .add_systems(
                PostUpdate,
                signal.after(AnimationSystems).before(TransformSystems::Propagate),
            );
    }
}

#[derive(Resource)]
struct Files {
    bike: Handle<Gltf>,
    mattress: Handle<Gltf>,
}

/// One bike with or without a mattress, in one colour.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq, Hash)]
struct Paint {
    color: usize,
    has_mattress: bool,
}

/// The meshes of the bikes: they share one material.
#[derive(Resource)]
struct Bikes {
    /// Without its wheels, then all of it with few triangles.
    looks: HashMap<Paint, [Handle<Mesh>; 2]>,
    wheel: Handle<Mesh>,
    /// Front and rear, in the space of the model.
    axles: [Vec3; 2],
    glow: Handle<Mesh>,
    headlamp: Vec3,
    painted: Handle<StandardMaterial>,
    glowing: Handle<StandardMaterial>,
}

fn load(mut commands: Commands, assets: Res<AssetServer>) {
    commands.insert_resource(Files { bike: assets.load(BIKE), mattress: assets.load(MATTRESS) });
}

/// What is needed to read the triangles of a file.
#[derive(bevy::ecs::system::SystemParam)]
struct Shapes<'w> {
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

    fn read(
        &self,
        shape: &bevy::gltf::GltfPrimitive,
        paint: impl Fn([f32; 4]) -> [f32; 4],
    ) -> Option<Soup> {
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

/// The bike for the lowest tier, with its wheels.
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
fn build_bikes(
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
        glow: assets.add(Circle::new(GLOW).into()),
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

/// The bike of a rider, below the model of the rider.
#[derive(Component)]
struct Ridden(Paint);

/// A wheel that turns.
#[derive(Component)]
struct Wheel;

/// The light in front of the headlamp.
#[derive(Component)]
struct Glow;

/// This rider has their models.
#[derive(Component)]
struct Dressed;

/// On the lowest tier, the models of this rider show up to this distance, in metres. Three clients
/// are three more people: too many triangles for a slow phone.
fn near(manner: Manner) -> f32 {
    match manner {
        Manner::ThreeClients => 0.0,
        Manner::WithGoat => NEAR_WITH_A_GOAT,
        Manner::WithMattress | Manner::Ordinary | Manner::Hurried => NEAR,
    }
}

type HasBoxes = (With<Going>, Without<Dressed>);

fn dress(
    mut commands: Commands,
    bikes: Res<Bikes>,
    riders: Query<(Entity, &OtherRider), HasBoxes>,
) {
    for (entity, rider) in &riders {
        let color = rider.number() as usize % BIKE_COLORS.len();
        let paint = Paint { color, has_mattress: rider.manner() == Manner::WithMattress };
        let Some([whole, _]) = bikes.looks.get(&paint) else { continue };
        let ground = Transform::from_xyz(0.0, -bike::SIZE.y / 2.0, -BETWEEN_THE_AXLES);
        let who = Model::Rider(RiderKind::of(rider.number()));
        // The model of the rider looks towards `z`, and that of the bike towards `-x`.
        let bike = Transform::from_rotation(Quat::from_rotation_y(FRAC_PI_2));
        let look =
            |mesh: &Handle<Mesh>| (Mesh3d(mesh.clone()), MeshMaterial3d(bikes.painted.clone()));
        let wheel = |at| (Wheel, look(&bikes.wheel), Transform::from_translation(at));
        let glow = (
            Glow,
            Mesh3d(bikes.glow.clone()),
            MeshMaterial3d(bikes.glowing.clone()),
            Transform::from_translation(bikes.headlamp - Vec3::X * 0.06)
                .with_rotation(Quat::from_rotation_y(-FRAC_PI_2)),
            Visibility::Hidden,
        );
        let ridden = (
            Ridden(paint),
            look(whole),
            bike,
            children![wheel(bikes.axles[0]), wheel(bikes.axles[1]), glow],
        );
        // Hidden until everyone on this bike is there.
        let shown = |model: Model, clip, at, place: Transform| {
            (model, Keeps { clip, at }, place, Visibility::Hidden)
        };
        let ahead = ground.with_rotation(who.ahead());
        let mut body = commands.entity(entity);
        body.insert((Dressed, DrawnNear(near(rider.manner()))))
            .with_child((shown(who, STEER, Some(STRAIGHT), ahead), children![ridden]));
        match rider.manner() {
            Manner::ThreeClients => {
                for (client, behind) in CLIENTS {
                    let seat = ahead.with_translation(ground.translation + Vec3::Z * behind);
                    body.with_child(shown(Model::Passenger(client), RIDE, Some(0.0), seat));
                }
            }
            Manner::WithGoat => {
                let lap = Vec3::new(0.0, ground.translation.y + LAP, load_behind(Manner::WithGoat));
                let across = Transform::from_translation(lap)
                    .with_rotation(Quat::from_rotation_y(FRAC_PI_2));
                body.with_child(shown(Model::Goat, CARRIED, None, across));
            }
            Manner::WithMattress | Manner::Ordinary | Manner::Hurried => {}
        }
    }
}

/// The lowest tier shows bikes with fewer triangles, in one piece with their wheels.
fn choose_the_bike(
    tier: Option<Res<QualityChoice>>,
    bikes: Res<Bikes>,
    mut ridden: Query<(&Ridden, &mut Mesh3d, &Children)>,
    mut wheels: Query<&mut Visibility, With<Wheel>>,
) {
    let is_low = tier.is_some_and(|tier| tier.0 == Quality::Low);
    for (ridden, mut mesh, children) in &mut ridden {
        let Some(looks) = bikes.looks.get(&ridden.0) else { continue };
        let look = &looks[usize::from(is_low)];
        if mesh.0 != *look {
            mesh.0 = look.clone();
        }
        let seen = if is_low { Visibility::Hidden } else { Visibility::Inherited };
        for &child in children {
            if let Ok(mut wheel) = wheels.get_mut(child) {
                wheel.set_if_neq(seen);
            }
        }
    }
}

/// The wheels turn as far as the bike went.
fn turn_wheels(
    riders: Query<&Going>,
    parents: Query<&ChildOf>,
    mut wheels: Query<(Entity, &InheritedVisibility, &mut Transform), With<Wheel>>,
) {
    for (wheel, _, mut place) in wheels.iter_mut().filter(|it| it.1.get()) {
        let Some(going) = parents.iter_ancestors(wheel).find_map(|it| riders.get(it).ok()) else {
            continue;
        };
        place.rotation = Quat::from_rotation_z(going.way / WHEEL_RADIUS);
    }
}

fn shine(
    riders: Query<&OtherRider>,
    parents: Query<&ChildOf>,
    mut glows: Query<(Entity, &mut Visibility), With<Glow>>,
) {
    for (glow, mut look) in &mut glows {
        let shines = parents.iter_ancestors(glow).find_map(|it| riders.get(it).ok());
        let shines = shines.is_some_and(|rider| rider.signals().light);
        look.set_if_neq(if shines { Visibility::Inherited } else { Visibility::Hidden });
    }
}

/// The bones that show a signal, and how far each one is on its way.
#[derive(Component, Debug, Clone, Copy)]
struct Limbs {
    /// The upper and the lower arm, left then right.
    arms: [[Entity; 2]; 2],
    head: Entity,
    shows: Shows,
}

/// How far the signals of a rider are on their way: from 0, on the handlebar, to 1.
#[derive(Debug, Default, Clone, Copy, PartialEq)]
struct Shows {
    /// Left, then right.
    out: [f32; 2],
    up: [f32; 2],
    /// How far the head is turned to the left, in radians.
    head: f32,
}

impl Shows {
    fn of(signals: Signals) -> Self {
        let on = |shown: Option<Side>| {
            [Side::Left, Side::Right].map(|side| if shown == Some(side) { 1.0 } else { 0.0 })
        };
        let head = match signals.head {
            None => 0.0,
            Some(Side::Left) => LOOKS_ASIDE,
            Some(Side::Right) => -LOOKS_ASIDE,
        };
        Self { out: on(signals.arm_out), up: on(arm_up(signals)), head }
    }

    /// A little nearer to `goal`.
    fn towards(self, goal: Self, blend: f32) -> Self {
        let near = |from: f32, to: f32| from + (to - from) * blend;
        let both = |from: [f32; 2], to: [f32; 2]| [near(from[0], to[0]), near(from[1], to[1])];
        Self {
            out: both(self.out, goal.out),
            up: both(self.up, goal.up),
            head: near(self.head, goal.head),
        }
    }
}

/// Where an arm points in the space of the model, which looks towards `z`, so its left is at `x`.
/// The number is how much of the way there it is.
fn arm_points(shows: Shows, arm: usize) -> (Vec3, f32) {
    let aside = if arm == 0 { Vec3::X } else { Vec3::NEG_X };
    let (out, up) = (shows.out[arm], shows.up[arm]);
    let way = aside * out + (Vec3::Y + aside * UP_LEANS).normalize() * up;
    (way.normalize_or(aside), (out + up).min(1.0))
}

fn find_the_limbs(
    mut commands: Commands,
    shown: Query<(Entity, &Model), Added<Shown>>,
    children: Query<&Children>,
    names: Query<&Name>,
) {
    for (model, kind) in &shown {
        if !matches!(kind, Model::Rider(_)) {
            continue;
        }
        let bone = |name: &str| {
            let name = format!("mixamorig:{name}");
            children
                .iter_descendants(model)
                .find(|&part| names.get(part).is_ok_and(|it| it.as_str() == name))
        };
        let arm =
            |side: &str| Some([bone(&format!("{side}Arm"))?, bone(&format!("{side}ForeArm"))?]);
        let (Some(left), Some(right), Some(head)) = (arm("Left"), arm("Right"), bone("Head"))
        else {
            error!("{} has no arms or no head: this rider shows no signal", kind.name());
            continue;
        };
        commands.entity(model).insert(Limbs { arms: [left, right], head, shows: Shows::default() });
    }
}

/// Takes the arms off the handlebar and turns the head, after the clip put them there.
fn signal(
    time: Res<Time>,
    riders: Query<&OtherRider>,
    mut models: Query<(Entity, &ChildOf, &InheritedVisibility, &mut Limbs)>,
    parents: Query<&ChildOf>,
    mut bones: Query<&mut Transform>,
) {
    let blend = 1.0 - (-SIGNALS * time.delta_secs()).exp();
    for (model, rider, visible, mut limbs) in &mut models {
        let Ok(rider) = riders.get(rider.parent()) else { continue };
        limbs.shows = limbs.shows.towards(Shows::of(rider.signals()), blend);
        if !visible.get() {
            continue;
        }
        let shows = limbs.shows;
        let mut turn = |bone: Entity, turned: &dyn Fn(Quat) -> Quat| {
            // The turn of what holds this bone, seen from the model.
            let holder = parents
                .iter_ancestors(bone)
                .take_while(|&part| part != model)
                .filter_map(|part| bones.get(part).ok())
                .fold(Quat::IDENTITY, |turn, part| part.rotation * turn);
            if let Ok(mut bone) = bones.get_mut(bone) {
                bone.rotation = holder.inverse() * turned(holder * bone.rotation);
            }
        };
        for (at, arm) in limbs.arms.iter().enumerate() {
            let (way, how_much) = arm_points(shows, at);
            if how_much < 0.01 {
                continue;
            }
            for &bone in arm {
                // Each bone lies along its own `y`.
                turn(bone, &|now| {
                    let there = Quat::from_rotation_arc(now * Vec3::Y, way);
                    Quat::IDENTITY.slerp(there, how_much) * now
                });
            }
        }
        if shows.head.abs() > 0.01 {
            turn(limbs.head, &|now| Quat::from_rotation_y(shows.head) * now);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn neighbours_differ_in_their_look() {
        for number in 0..16 {
            assert_ne!(RiderKind::of(number), RiderKind::of(number + 1));
        }
    }

    #[test]
    fn a_rider_with_the_same_colour_of_bike_is_someone_else() {
        for number in 0..4 {
            assert_ne!(RiderKind::of(number), RiderKind::of(number + 4));
        }
    }

    #[test]
    fn an_arm_out_points_to_its_side_and_an_arm_up_points_up() {
        let signals = Signals { arm_out: Some(Side::Left), arm_up: true, head: None, light: false };
        let shows = Shows::of(signals);
        assert_eq!(arm_points(shows, 0), (Vec3::X, 1.0));
        let (right, _) = arm_points(shows, 1);
        assert!(right.y > 0.9 && right.x < 0.0, "{right}");
    }

    #[test]
    fn without_a_signal_both_hands_stay_on_the_handlebar() {
        let shows = Shows::of(Signals::default());
        assert_eq!([0, 1].map(|arm| arm_points(shows, arm).1), [0.0, 0.0]);
    }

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
