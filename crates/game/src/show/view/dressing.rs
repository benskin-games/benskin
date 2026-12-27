//! Gives the ground its meshes, near the player first.

use std::{
    collections::{BTreeMap, HashMap},
    sync::Arc,
};

use benskin_sim::map::Area;
use bevy::{camera::visibility::VisibilityRange, light::NotShadowCaster, prelude::*};

use super::{
    Earth,
    ahead::{Ahead, Detailed, Reach, has_its_shape},
    ground_mesh::{OUT_OF_SIGHT, far_mesh, piece_meshes},
    joined::{FarGround, Outline, joined},
    smooth_ground::{HillLook, KnownCorners, Square, hill_looks, level_mesh, off_the_hills},
};
use crate::{
    ground::{self, Ground, Piece, Shape, Stretch, Town, Yards},
    lingers::Lingers,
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
            Work::start(move || piece_meshes(&relief, piece))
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
        hanging: far_mesh(&shape.0, stretch).translated_by(Vec3::new(x, 0.0, z)),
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
fn show_on_a_hill(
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
    hanging: Mesh,
    part: Part,
}

/// The number of a part of the map along `x` and along `z`.
pub(super) type Part = (i32, i32);

/// The side of a part of the map, in metres: about four neighbourhoods. The camera leaves out the parts
/// that it does not see.
const FAR_PART: f32 = 680.0;

/// Stretches, each with a yes or no.
type Looks = Vec<(Entity, bool)>;

/// The ground of the last map, for a while after a ride over a gate.
type LastGround<'w, 's> = Query<'w, 's, (), With<Lingers>>;

/// What it still remembers, and the corners of the ground that it knows.
type Memory<'s> = (Local<'s, Looks>, Local<'s, BTreeMap<Part, Looks>>, Local<'s, KnownCorners>);

/// Shows the far look of a stretch until something shows its ruts and holes. The mesh is only made again
/// when that changes: it has few triangles.
pub(super) fn join_the_far_look(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    (earth, shape, town): (Res<Earth>, Res<Shape>, Res<Town>),
    stretches: Query<(Entity, &Stretch, &FarLook, Option<&Ahead>)>,
    dressed: Query<(), With<Dressed>>,
    (ground, last): (Query<(Entity, &FarGround)>, LastGround),
    (mut seen, mut before, mut known): Memory,
) {
    if shape.is_changed() {
        known.forget();
    }
    let is_far = |stretch: &Stretch, ahead| !has_its_shape(stretch, ahead, &dressed);
    // Asking which stretches lie beside each other takes long, so nothing asks while all stay as
    // they are.
    let same = stretches.iter().map(|(entity, it, _, ahead)| (entity, is_far(it, ahead)));
    if same.clone().eq(seen.iter().copied()) {
        return;
    }
    *seen = same.collect();
    let uneven = stretches.iter().filter(|(_, it, _, ahead)| it.is_main() || !is_far(it, *ahead));
    let uneven: Vec<Area> = uneven.map(|(_, it, ..)| it.area().grown(1.0)).collect();
    let mut now: BTreeMap<Part, Looks> = BTreeMap::new();
    for (entity, stretch, look, ahead) in &stretches {
        let part = now.entry(look.part).or_default();
        if is_far(stretch, ahead) {
            part.push((entity, uneven.iter().any(|area| area.overlaps(&stretch.area()))));
        }
    }
    before.retain(|part, _| now.contains_key(part));
    // While the ground of the last map stands in for this one, no frame has to make all parts.
    let most = if last.is_empty() { usize::MAX } else { 1 };
    let new = now.into_iter().filter(|(part, far)| before.get(part) != Some(far));
    let new: Vec<_> = new.collect();
    if new.len() > most {
        // The next frame asks again.
        seen.clear();
    }
    for (part, far) in new.into_iter().take(most) {
        let of = |hangs: bool| {
            let these = far.iter().filter(move |it| it.1 == hangs);
            these.filter_map(|&(stretch, _)| stretches.get(stretch).ok())
        };
        // Where all ground around is level too, no edge has to hang, and neighbours are one block.
        let mut level: Vec<_> =
            of(false).flat_map(|(_, it, ..)| it.pieces.iter().map(|piece| piece.middle)).collect();
        level.sort_by(|one, other| one.1.total_cmp(&other.1).then(one.0.total_cmp(&other.0)));
        let hills = hill_looks(&shape.0, town.0.shown(), &level, &mut known);
        let level = off_the_hills(town.0.shown(), &level);
        let level = (!level.is_empty()).then(|| level_mesh(&shape.0, &level, &mut known));
        let near = joined(of(true).map(|(_, _, look, _)| look.hanging.clone()).chain(level));
        // From very far, nobody sees an edge.
        let all = of(true).chain(of(false)).flat_map(|(_, it, ..)| &it.pieces);
        let squares = known.squares(&shape.0, all.flat_map(Piece::squares));
        for (old, _) in ground.iter().filter(|(_, ground)| ground.part == Some(part)) {
            commands.entity(old).despawn();
        }
        let areas = far.iter().filter_map(|&(it, _)| Some(stretches.get(it).ok()?.1.area()));
        if let Some(area) = areas.reduce(Area::with) {
            let mut look = commands.spawn((
                Name::new("Far ground"),
                FarGround { part: Some(part), area: Some(area), squares: Arc::new(squares) },
                Transform::default(),
                Visibility::default(),
            ));
            if let Some(near) = near {
                look.insert((
                    Mesh3d(meshes.add(near)),
                    MeshMaterial3d(earth.0.clone()),
                    NotShadowCaster,
                    not_mirrored(),
                ));
            }
            for hill in hills {
                show_on_a_hill(&mut look, &mut meshes, &earth, hill.middle, hill.looks);
            }
        }
        before.insert(part, far);
    }
}
