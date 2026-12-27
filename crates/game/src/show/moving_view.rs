//! What the player sees of the things that people take along: beside someone who waits, on the rack
//! of the bike, and on the road. The load leans before something falls, and a pig throws itself about.

use std::f32::consts::FRAC_PI_2;

use benskin_sim::moving::Piece;
use bevy::{platform::collections::HashMap, prelude::*};

use crate::{
    bike::{self, Fitted},
    bike_view::{BETWEEN_THE_AXLES, BikeLook},
    climbing::{Climbs, is_climbing},
    finish::{Finished, TownPaint},
    moving::{Moves, Pile},
    patch::HasPatch,
    quality::{self, QualityChoice},
    walking::{Going, Keeps, Model, Variant},
};

mod shapes;
mod things;

use shapes::Shape;
use things::{carrier, height, strips, thing};

/// The top of the rack, from the ground under the middle of the bike, in metres.
const RACK: Vec3 = Vec3::new(0.0, 0.85, 1.15 - BETWEEN_THE_AXLES);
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

/// The things from the bottom to the top, each with its colour and its height above the first one.
fn stacked(pieces: &[Piece]) -> impl Iterator<Item = (Piece, usize, f32)> + '_ {
    pieces.iter().enumerate().scan(0.0, |top, (number, &piece)| {
        let at = *top;
        *top += height(piece);
        Some((piece, number, at))
    })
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
        for (piece, number, at) in stacked(&pile.0) {
            if piece.is_alive() {
                let ahead = Transform::from_rotation(Model::Pig.ahead());
                body.insert(Going::default()).with_child((Model::Pig, Variant::default(), ahead));
                continue;
            }
            let look = known.painted(Drawn::Thing(piece, number, fine), &mut meshes, &paint);
            body.with_child((look, place(number, at)));
        }
    }
}

/// Nobody piles things up quite straight.
fn place(number: usize, at: f32) -> Transform {
    let turned = [0.03, -0.06, 0.05, -0.03][number % 4];
    Transform::from_xyz(0.0, at, 0.0).with_rotation(Quat::from_rotation_y(turned))
}

/// Everything behind the seat: what is on it, and how much longer its bike is.
#[derive(Component)]
struct Rack(Vec<Piece>, f32);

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
    let longer = kind.longer();
    if shown.map(|(_, rack)| (rack.0.as_slice(), rack.1)) == wanted.map(|it| (it, longer)) {
        return;
    }
    if let Some((rack, _)) = shown {
        commands.entity(rack).despawn();
    }
    let (Some(pieces), Some((bike, _))) = (wanted, bike) else { return };
    let fine = !quality::now(tier).is_light();
    let mut painted = |what| known.painted(what, &mut meshes, &paint);
    let rack = (Name::new("Rack"), Rack(pieces.to_vec(), longer), ChildOf(bike));
    let there = Transform::from_translation(RACK + Vec3::Z * longer);
    let rack = commands.spawn((rack, painted(Drawn::Carrier(fine)), there));
    let rack = rack.id();
    let load = (Load, ChildOf(rack), Transform::default(), Visibility::default());
    let load = commands.spawn(load).id();
    for (piece, number, at) in stacked(pieces) {
        let strips = painted(Drawn::Strips(piece));
        if piece.is_alive() {
            // It lies across the bike, and a body without a speed of its own never walks.
            let lies = Transform::from_xyz(-TO_THE_SIDE, at - BELLY, 0.0);
            commands
                .spawn((Going::default(), ChildOf(load), lies, Visibility::default()))
                .with_child((
                    (Model::Pig, Variant::default(), Tied, HasPatch),
                    Keeps { clip: CALM, at: None },
                    Transform::from_rotation(Quat::from_rotation_y(FRAC_PI_2) * Model::Pig.ahead()),
                ))
                .with_child(strips);
        } else {
            let look = painted(Drawn::Thing(piece, number, fine));
            commands.spawn((look, place(number, at), ChildOf(load))).with_child(strips);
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
    mut loads: Query<&mut Transform, With<Load>>,
    mut pigs: Query<&mut Keeps, With<Tied>>,
) {
    let Some(moves) = movers.iter().next() else { return };
    let swing = moves.swing();
    for mut load in &mut loads {
        load.set_if_neq(leaning(moves.loose(), swing, time.elapsed_secs()));
    }
    let clip = if swing == 0.0 { CALM } else { KICKS };
    for mut pig in pigs.iter_mut().filter(|pig| pig.clip != clip) {
        pig.clip = clip;
    }
}
