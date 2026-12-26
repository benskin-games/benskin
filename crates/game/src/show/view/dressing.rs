//! Gives the ground its meshes, near the player first.

use std::{collections::BTreeMap, sync::Arc};

use benskin_sim::map::Area;
use bevy::{camera::visibility::VisibilityRange, light::NotShadowCaster, prelude::*};

use super::{
    Earth,
    ahead::{Ahead, Detailed, Reach, has_its_shape},
    ground_mesh::{OUT_OF_SIGHT, far_mesh, hill_yards, level_mesh, piece_meshes, yards_mesh},
    joined::{FarGround, Outline},
};
use crate::{
    ground::{Ground, Shape, Stretch, Town, Yards},
    mirror::{Eye, not_mirrored},
    quality::QualityChoice,
    work::Work,
};

/// From here on, the yards of a hill show with fewer triangles, in metres from its middle.
pub(super) const HILL_NEAR: f32 = 250.0;

/// The meshes of a piece that another thread makes.
#[derive(Component)]
pub(super) struct Dressing(Option<Work<Vec<(Mesh, Detailed)>>>);

/// A piece that the camera can see.
#[derive(Component)]
pub(super) struct Dressed;

/// Starts to make the meshes of each new piece.
pub(super) fn prepare_the_ground(
    mut commands: Commands,
    shape: Res<Shape>,
    pieces: Query<(Entity, &Ground), Added<Ground>>,
) {
    for (entity, &Ground(piece)) in &pieces {
        let relief = shape.0.within(&piece.area());
        let work = Work::start(move || piece_meshes(&relief, piece));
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

/// The far look of each stretch, and the yards. They never go away.
pub(super) fn dress_the_map(
    mut commands: Commands,
    shape: Res<Shape>,
    mut meshes: ResMut<Assets<Mesh>>,
    earth: Res<Earth>,
    stretches: Query<(Entity, &Stretch)>,
    yards: Query<Entity, With<Yards>>,
    town: Res<Town>,
) {
    for (entity, stretch) in &stretches {
        let (x, z) = stretch.area().middle();
        let look = FarLook {
            hanging: far_mesh(&shape.0, stretch).translated_by(Vec3::new(x, 0.0, z)),
            part: (Vec2::new(x, z) / FAR_PART).round().as_ivec2().into(),
        };
        commands.entity(entity).insert(look);
    }
    for entity in &yards {
        let look = Mesh3d(meshes.add(yards_mesh(&shape.0, &town.0)));
        commands.entity(entity).insert((
            look,
            MeshMaterial3d(earth.0.clone()),
            NotShadowCaster,
            not_mirrored(),
        ));
        for ((x, z), [near, far]) in hill_yards(&shape.0, &town.0) {
            for (mesh, from, until) in [(near, 0.0, HILL_NEAR), (far, HILL_NEAR, OUT_OF_SIGHT)] {
                commands.entity(entity).with_child((
                    Name::new("Yards on a hill"),
                    Transform::from_xyz(x, 0.0, z),
                    VisibilityRange::abrupt(from, until),
                    Mesh3d(meshes.add(mesh)),
                    MeshMaterial3d(earth.0.clone()),
                    NotShadowCaster,
                    not_mirrored(),
                ));
            }
        }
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

/// Shows the far look of a stretch until something shows its ruts and holes. The mesh is only made again
/// when that changes: it has few triangles.
pub(super) fn join_the_far_look(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    (earth, shape): (Res<Earth>, Res<Shape>),
    stretches: Query<(Entity, &Stretch, &FarLook, Option<&Ahead>)>,
    dressed: Query<(), With<Dressed>>,
    ground: Query<(Entity, &FarGround)>,
    mut before: Local<BTreeMap<Part, Vec<(Entity, bool)>>>,
) {
    let is_far = |stretch: &Stretch, ahead| !has_its_shape(stretch, ahead, &dressed);
    let uneven = stretches.iter().filter(|(_, it, _, ahead)| it.is_main() || !is_far(it, *ahead));
    let uneven: Vec<Area> = uneven.map(|(_, it, ..)| it.area().grown(1.0)).collect();
    let mut now: BTreeMap<Part, Vec<(Entity, bool)>> = BTreeMap::new();
    for (entity, stretch, look, ahead) in &stretches {
        let part = now.entry(look.part).or_default();
        if is_far(stretch, ahead) {
            part.push((entity, uneven.iter().any(|area| area.overlaps(&stretch.area()))));
        }
    }
    for (&part, far) in now.iter().filter(|(part, far)| before.get(part) != Some(far)) {
        let of = |hangs: bool| {
            let these = far.iter().filter(move |it| it.1 == hangs);
            these.filter_map(|&(stretch, _)| stretches.get(stretch).ok())
        };
        // Where all ground around is level too, no edge has to hang, and neighbours are one block.
        let mut level: Vec<_> =
            of(false).flat_map(|(_, it, ..)| it.pieces.iter().map(|piece| piece.middle)).collect();
        level.sort_by(|one, other| one.1.total_cmp(&other.1).then(one.0.total_cmp(&other.0)));
        let level = (!level.is_empty()).then(|| level_mesh(&shape.0, &level));
        let joined = of(true).map(|(_, _, look, _)| look.hanging.clone()).chain(level).reduce(
            |mut all, look| {
                // All of them have the same attributes, so merging them cannot fail.
                let _ = all.merge(&look);
                all
            },
        );
        for (old, _) in ground.iter().filter(|(_, ground)| ground.part == part) {
            commands.entity(old).despawn();
        }
        let areas = far.iter().filter_map(|&(it, _)| Some(stretches.get(it).ok()?.1.area()));
        if let Some((joined, area)) = joined.zip(areas.reduce(Area::with)) {
            commands.spawn((
                Name::new("Far ground"),
                FarGround { part, area, mesh: Arc::new(joined.clone()) },
                Visibility::default(),
                Mesh3d(meshes.add(joined)),
                MeshMaterial3d(earth.0.clone()),
                NotShadowCaster,
                not_mirrored(),
            ));
        }
    }
    *before = now;
}
