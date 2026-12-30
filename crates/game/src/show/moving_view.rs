//! What the player sees of the things that people take along: beside someone who waits, on the rack
//! of the bike, and on the road. The load leans before something falls, and a pig throws itself about.

use std::f32::consts::FRAC_PI_2;

use benskin_sim::{bike_kind::BikeKind, moving::Piece};
use bevy::{platform::collections::HashMap, prelude::*};

use crate::{
    bike::{self, Fitted},
    bike_view::{BETWEEN_THE_AXLES, BikeLook},
    climbing::{Climbs, is_climbing},
    finish::{Finished, TownPaint},
    moving::{Moves, Pile},
    patch::HasPatch,
    quality::{self, QualityChoice},
    small::Small,
    walking::{Going, Keeps, Model, Variant},
};

mod packing;
mod shapes;
mod things;

use packing::{on_the_ground, side_by_side, stacked};
use shapes::Shape;
use things::{carrier, strips, thing};

/// The top of the rack, from the ground under the middle of the bike, in metres.
const RACK: Vec3 = Vec3::new(0.0, 0.85, 1.15 - BETWEEN_THE_AXLES);
/// The floor of a box, in the middle of the room behind the bench of the client.
const FLOOR: Vec3 = Vec3::new(0.0, 0.715, 1.755 - BETWEEN_THE_AXLES);
/// The walls of a box hold most of what a loose load does.
const BETWEEN_WALLS: f32 = 0.15;
/// Most luggage is about this long or longer, in metres.
const LONG: f32 = 0.7;
/// How far a loose load leans, in radians, and how far it swings while the bike rolls.
const LEANS: f32 = 0.2;
const SWINGS: f32 = 0.03;
const SWINGS_AT: f32 = 7.0;
/// Half the width on which the load stands, in metres: it leans over one of its edges.
const EDGE: f32 = 0.14;
/// A pig lies on its belly, this far above its feet, in metres. Its legs hang down on both sides.
const BELLY: f32 = 0.28;
/// The carrier fits between its legs, which are this far from its middle, in metres.
const TO_THE_SIDE: f32 = 0.05;
/// How far it throws itself around, in radians, and up, in metres.
const TURNS: f32 = 0.22;
const JUMPS: f32 = 0.05;

/// Shows what people take along.
pub struct MovingViewPlugin;

impl Plugin for MovingViewPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Meshes>().add_systems(Update, (show_piles, (load_up, sway).chain()));
    }
}

/// The meshes that someone needed so far.
#[derive(Resource, Default)]
struct Meshes(HashMap<Drawn, Handle<Mesh>>);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum Drawn {
    /// A thing, its colour and whether it has all its triangles.
    Thing(Piece, usize, bool),
    Strips(Piece),
    /// Whether it has all its triangles.
    Carrier(bool),
}

impl Drawn {
    fn shape(self) -> Shape {
        match self {
            Self::Thing(piece, number, fine) => thing(piece, number, fine),
            Self::Strips(piece) => strips(piece),
            Self::Carrier(fine) => carrier(fine),
        }
    }
}

type Painted = (Mesh3d, MeshMaterial3d<Finished>);

impl Meshes {
    fn painted(&mut self, what: Drawn, all: &mut Assets<Mesh>, paint: &TownPaint) -> Painted {
        let mesh = self.0.entry(what).or_insert_with(|| all.add(what.shape().mesh()));
        (Mesh3d(mesh.clone()), MeshMaterial3d(paint.0.clone()))
    }
}

fn show_piles(
    mut commands: Commands,
    tier: Option<Res<QualityChoice>>,
    paint: Res<TownPaint>,
    (mut known, mut meshes): (ResMut<Meshes>, ResMut<Assets<Mesh>>),
    piles: Query<(Entity, &Pile), Added<Pile>>,
) {
    let fine = !quality::now(tier).is_light();
    for (entity, pile) in &piles {
        let mut body = commands.entity(entity);
        for (piece, number, place) in on_the_ground(&pile.0) {
            if piece.is_alive() {
                let ahead = Transform::from_rotation(Model::Pig.ahead());
                body.insert(Going::default()).with_child((Model::Pig, Variant::default(), ahead));
                continue;
            }
            let look = known.painted(Drawn::Thing(piece, number, fine), &mut meshes, &paint);
            body.with_child((look, place, Small::luggage(LONG)));
        }
    }
}

/// Everything behind the seat: what is on it, and its bike.
#[derive(Component)]
struct Rack(Vec<Piece>, BikeKind);

/// What leans on the rack.
#[derive(Component)]
struct Load;

/// A pig on the rack.
#[derive(Component)]
struct Tied;

type TheBike = (Entity, &'static ChildOf);

fn load_up(
    mut commands: Commands,
    tier: Option<Res<QualityChoice>>,
    paint: Res<TownPaint>,
    (mut known, mut meshes): (ResMut<Meshes>, ResMut<Assets<Mesh>>),
    (movers, climbers): (Query<(Entity, &Moves)>, Query<&Climbs>),
    (bikes, fitted): (Query<TheBike, With<BikeLook>>, Query<&Fitted>),
    racks: Query<(Entity, &Rack)>,
) {
    // The things stay on the ground until the client sits.
    let mover = movers.iter().next().filter(|&(client, _)| !is_climbing(&climbers, client));
    let wanted = mover.map(|(_, moves)| moves.on_the_rack());
    let shown = racks.iter().next();
    let bike = bikes.single().ok();
    let kind = bike::kind_of(bike.and_then(|(_, holder)| fitted.get(holder.parent()).ok()));
    if shown.map(|(_, rack)| (rack.0.as_slice(), rack.1)) == wanted.map(|it| (it, kind)) {
        return;
    }
    if let Some((rack, _)) = shown {
        commands.entity(rack).despawn();
    }
    let (Some(pieces), Some((bike, _))) = (wanted, bike) else { return };
    let fine = !quality::now(tier).is_light();
    let mut painted = |what| known.painted(what, &mut meshes, &paint);
    let in_a_box = kind.has_a_box();
    let there = if in_a_box { FLOOR } else { RACK + Vec3::Z * kind.longer() };
    let rack = (Name::new("Rack"), Rack(pieces.to_vec(), kind), ChildOf(bike));
    let mut rack =
        commands.spawn((rack, Transform::from_translation(there), Visibility::default()));
    if !in_a_box {
        rack.insert(painted(Drawn::Carrier(fine)));
    }
    let rack = rack.id();
    let load = (Load, ChildOf(rack), Transform::default(), Visibility::default());
    let load = commands.spawn(load).id();
    let all = if in_a_box { side_by_side(pieces) } else { stacked(pieces) };
    for (piece, number, place) in all {
        // Walls hold what stands in a box.
        let strips = (!in_a_box).then(|| painted(Drawn::Strips(piece)));
        let thing = if piece.is_alive() {
            // It lies across the bike, and a body without a speed of its own never walks.
            let belly = if in_a_box { 0.0 } else { BELLY };
            let lies = Transform::from_xyz(-TO_THE_SIDE, place.translation.y - belly, 0.0);
            commands
                .spawn((Going::default(), ChildOf(load), lies, Visibility::default()))
                .with_child((
                    (Model::Pig, Variant::default(), Tied, HasPatch),
                    Keeps { clip: CALM, at: None },
                    Transform::from_rotation(Quat::from_rotation_y(FRAC_PI_2) * Model::Pig.ahead()),
                ))
                .id()
        } else {
            let look = painted(Drawn::Thing(piece, number, fine));
            commands.spawn((look, place, ChildOf(load))).id()
        };
        if let Some(strips) = strips {
            commands.entity(thing).with_child(strips);
        }
    }
}

/// The clips of a pig that lies still, and of one that struggles.
const CALM: &str = "idle";
const KICKS: &str = "run";

/// Where the load is on a rack whose ropes are this loose, `swing` being where an animal throws
/// itself. It never sinks into the rack.
fn leaning(loose: f32, swing: f32, seconds: f32) -> Transform {
    let angle = loose * (LEANS + SWINGS * (seconds * SWINGS_AT).sin());
    let up = angle.sin().abs() * EDGE + swing.abs() * JUMPS;
    let turned = Quat::from_rotation_y(swing * TURNS) * Quat::from_rotation_z(angle);
    Transform::from_xyz(0.0, up, 0.0).with_rotation(turned)
}

fn sway(
    time: Res<Time>,
    movers: Query<&Moves>,
    mut loads: Query<(&mut Transform, &ChildOf), With<Load>>,
    racks: Query<&Rack>,
    mut pigs: Query<&mut Keeps, With<Tied>>,
) {
    let Some(moves) = movers.iter().next() else { return };
    let swing = moves.swing();
    for (mut load, rack) in &mut loads {
        let in_a_box = racks.get(rack.parent()).is_ok_and(|rack| rack.1.has_a_box());
        let free = if in_a_box { BETWEEN_WALLS } else { 1.0 };
        load.set_if_neq(leaning(free * moves.loose(), free * swing, time.elapsed_secs()));
    }
    let clip = if swing == 0.0 { CALM } else { KICKS };
    for mut pig in pigs.iter_mut().filter(|pig| pig.clip != clip) {
        pig.clip = clip;
    }
}
