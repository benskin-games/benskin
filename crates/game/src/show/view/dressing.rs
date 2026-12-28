//! Gives the ground its meshes, near the player first.

use std::{collections::HashMap, sync::Arc};

use benskin_sim::map::Area;
use bevy::{camera::visibility::VisibilityRange, light::NotShadowCaster, prelude::*};

use super::{
    Earth,
    ahead::{Detailed, Reach},
    ground_mesh::{OUT_OF_SIGHT, far_mesh, piece_meshes},
    joined::{FarGround, Outline},
    smooth_ground::{HillLook, KnownCorners, Square, hill_looks, level_mesh, off_the_hills},
};
use crate::{
    ground::{self, Ground, Shape, Stretch, Town, Yards},
    measured::measured,
    mirror::{Eye, not_mirrored},
    quality::QualityChoice,
    travel::{OfAMap, ThisMap},
    work::Work,
};

/// From here on, the ground of a hill shows with fewer triangles, in metres from its middle.
pub(super) const HILL_NEAR: f32 = 250.0;

/// The meshes of a piece that another thread makes.
#[derive(Component)]
pub(super) struct Dressing(Option<Work<Vec<(Mesh, Detailed)>>>);

/// A piece that the camera can see.
#[derive(Component)]
pub(super) struct Dressed;

/// The meshes of the ground where a rider comes onto a map, by the middle of each piece: the first
/// frame there needs all of them.
#[derive(Resource, Default)]
pub(super) struct FirstGround(HashMap<Middle, Vec<(Mesh, Detailed)>>);

/// How much of the ground around the rider that is, in metres.
const FIRST: f32 = 45.0;

impl OfAMap for FirstGround {
    fn of(town: &Town, shape: &Shape) -> Self {
        let come_in = |at: &Area| {
            town.0.gates.iter().any(|gate| {
                let (x, z) = gate.comes_in();
                at.distance(x, z) < FIRST
            })
        };
        let stretches = ground::stretches(town.0.shown());
        let pieces = stretches.iter().flat_map(|it| &it.pieces);
        let first = pieces
            .filter(|piece| come_in(&piece.area()))
            .map(|&piece| (key(piece.middle), piece_meshes(&shape.0.within(&piece.area()), piece)));
        Self(first.collect())
    }
}

/// Keeps them until the ground asks for them.
pub(super) fn bring_the_first_ground(mut commands: Commands, map: ThisMap) {
    commands.insert_resource(map.ready_part::<FirstGround>().unwrap_or_default());
}

/// Starts to make the meshes of each new piece.
pub(super) fn prepare_the_ground(
    mut commands: Commands,
    (shape, mut first): (Res<Shape>, ResMut<FirstGround>),
    pieces: Query<(Entity, &Ground), Added<Ground>>,
) {
    for (entity, &Ground(piece)) in &pieces {
        let work = first.0.remove(&key(piece.middle)).map(Work::done).unwrap_or_else(|| {
            let relief = shape.0.within(&piece.area());
            Work::start(move || {
                let meshes = piece_meshes(&relief, piece).into_iter();
                meshes.map(|(mesh, detailed)| (measured(mesh), detailed)).collect()
            })
        });
        commands.entity(entity).insert(Dressing(Some(work)));
    }
}

/// Shows the pieces whose meshes are ready. The camera waits only for the ones next to it: the
/// others still look right from far. One piece in each frame, so that no frame is late.
pub(super) fn dress_the_ground(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    earth: Res<Earth>,
    choice: Option<Res<QualityChoice>>,
    camera: Single<&Transform, Eye>,
    mut pieces: Query<(Entity, &Ground, &mut Dressing)>,
) {
    let Vec3 { x, z, .. } = camera.translation;
    let reach = Reach::now(choice.as_deref());
    let mut left = 1;
    for (entity, ground, mut dressing) in &mut pieces {
        let urgent = ground.0.area().distance(x, z) < reach.near;
        if !urgent && (left == 0 || !dressing.0.as_ref().is_some_and(Work::is_ready)) {
            continue;
        }
        let Some(work) = dressing.0.take() else { continue };
        left -= i32::from(!urgent);
        let made = work.finish();
        let outline = made.iter().find(|it| it.1 == Detailed::Outline).map(|it| it.0.clone());
        let mut looks = made.into_iter().map(|(mesh, detailed)| {
            let material = MeshMaterial3d(earth.0.clone());
            let seen = (detailed, detailed.range(reach));
            (Mesh3d(meshes.add(mesh)), material, seen, NotShadowCaster, not_mirrored())
        });
        let mut piece = commands.entity(entity);
        piece.remove::<Dressing>().insert((Dressed, Visibility::default()));
        if let Some(outline) = outline {
            piece.insert(Outline(outline));
        }
        if let Some(own) = looks.next() {
            piece.insert(own);
        }
        for look in looks {
            piece.with_child(look);
        }
    }
}

/// A stretch or a piece, by the bits of its middle. No two of them have the same one.
type Middle = [u32; 2];

fn key((x, z): (f32, f32)) -> Middle {
    [x.to_bits(), z.to_bits()]
}

fn middle_of(stretch: &Stretch) -> Middle {
    key(stretch.area().middle())
}

fn far_look(shape: &Shape, stretch: &Stretch) -> FarLook {
    let (x, z) = stretch.area().middle();
    FarLook {
        hanging: Arc::new(far_mesh(&shape.0, stretch).translated_by(Vec3::new(x, 0.0, z))),
        part: (Vec2::new(x, z) / FAR_PART).round().as_ivec2().into(),
    }
}

/// How the whole ground of a map looks from far: each stretch, the level yards, and those on hills.
pub(super) struct FarGrounds {
    stretches: HashMap<Middle, FarLook>,
    level: (Mesh, Vec<Square>),
    hills: Vec<HillLook>,
}

impl OfAMap for FarGrounds {
    fn of(town: &Town, shape: &Shape) -> Self {
        let yards = ground::yards(town.0.shown());
        let stretches = ground::stretches(town.0.shown());
        let looks = stretches.iter().map(|it| (middle_of(it), far_look(shape, it)));
        let mut known = KnownCorners::default();
        let level = off_the_hills(town.0.shown(), &yards);
        let squares = known.squares(&shape.0, level.iter().copied());
        Self {
            stretches: looks.collect(),
            level: (level_mesh(&shape.0, &level, &mut known), squares),
            hills: hill_looks(&shape.0, town.0.shown(), &yards, &mut known),
        }
    }
}

/// The far look of each stretch, and the yards. They never go away.
pub(super) fn dress_the_map(
    mut commands: Commands,
    (map, shape): (ThisMap, Res<Shape>),
    mut meshes: ResMut<Assets<Mesh>>,
    earth: Res<Earth>,
    stretches: Query<(Entity, &Stretch)>,
    yards: Query<Entity, With<Yards>>,
) {
    let FarGrounds { stretches: mut looks, level: (level, squares), hills } = map.part();
    for (entity, stretch) in &stretches {
        let look = looks.remove(&middle_of(stretch));
        commands.entity(entity).insert(look.unwrap_or_else(|| far_look(&shape, stretch)));
    }
    if let Some(entity) = yards.iter().next() {
        commands.entity(entity).insert((
            FarGround { part: None, area: None, squares: Arc::new(squares) },
            Mesh3d(meshes.add(level)),
            Visibility::default(),
            MeshMaterial3d(earth.0.clone()),
            NotShadowCaster,
            not_mirrored(),
        ));
        for hill in hills {
            let area = Some(Area::around(hill.middle, (0.0, 0.0)));
            let squares = Arc::new(hill.squares);
            let mut look = commands.spawn((
                Name::new("Yards on a hill"),
                FarGround { part: None, area, squares },
                Transform::default(),
                Visibility::default(),
            ));
            show_on_a_hill(&mut look, &mut meshes, &earth, hill.middle, hill.looks);
        }
    }
}

/// Shows ground on a hill with its shape from near, and with fewer triangles from far.
pub(super) fn show_on_a_hill(
    parent: &mut EntityCommands,
    meshes: &mut Assets<Mesh>,
    earth: &Earth,
    (x, z): (f32, f32),
    [near, far]: [Mesh; 2],
) {
    for (mesh, from, until) in [(near, 0.0, HILL_NEAR), (far, HILL_NEAR, OUT_OF_SIGHT)] {
        parent.with_child((
            Name::new("Ground on a hill"),
            Transform::from_xyz(x, 0.0, z),
            VisibilityRange::abrupt(from, until),
            Mesh3d(meshes.add(mesh)),
            MeshMaterial3d(earth.0.clone()),
            NotShadowCaster,
            not_mirrored(),
        ));
    }
}

/// A stretch as it looks from far, where it is on the map, and the part of the map that it is in.
#[derive(Component)]
pub(super) struct FarLook {
    /// With an edge that hangs all around it.
    pub(super) hanging: Arc<Mesh>,
    pub(super) part: Part,
}

/// The number of a part of the map along `x` and along `z`.
pub(super) type Part = (i32, i32);

/// The side of a part of the map, in metres: about four neighbourhoods. The camera leaves out the parts
/// that it does not see.
const FAR_PART: f32 = 680.0;
