//! Draws ground that is some way off with fewer calls. The graphics chip draws each mesh by itself, and a
//! phone can pay for only a hundred of them. The joined meshes have the same corners as the ones whose
//! place they take, so nobody sees the change.

use std::{collections::BTreeSet, sync::Arc};

use benskin_sim::map::Area;
use bevy::{light::NotShadowCaster, prelude::*};

use super::{
    Earth,
    ahead::Reach,
    dressing::Part,
    smooth_ground::{Square, from_far},
};
use crate::{
    ground,
    measured::measured,
    mirror::{Eye, not_mirrored},
    quality::QualityChoice,
    work::Work,
};

/// Every mesh of a piece shows its far look for sure from this much further on, in metres: the camera
/// moves on after this module has looked.
const FOR_SURE: f32 = 3.0;
/// A piece leaves the joined mesh this much later, in metres, so that it does not come and go.
const STAYS: f32 = 1.5;
/// Parts of the map this far away are one mesh, in metres. Nothing changes there: roads get their shape
/// much nearer.
const DISTANT: f32 = 300.0;
/// Such a part stays in that mesh until it is this near. Then another thread has made the next one.
const STILL_DISTANT: f32 = 280.0;

/// The far look of a piece of ground, around its middle.
#[derive(Component)]
pub(super) struct Outline(pub(super) Mesh);

/// The far looks of all pieces that are far enough, and which ones they are.
#[derive(Component)]
pub(super) struct Outlines(Vec<Entity>);

/// The far look of one part of the map, with its corners where they are on the map.
#[derive(Component)]
pub(super) struct FarGround {
    /// The part of the map whose stretches it shows. Yards have none, for they never change.
    pub(super) part: Option<Part>,
    /// How far it reaches. Without an area, it looks the same from near.
    pub(super) area: Option<Area>,
    /// The more of them are in one mesh, the fewer triangles it has.
    pub(super) squares: Arc<Vec<Square>>,
}

/// The parts of the map that are far away, in one mesh, and which ones they are.
#[derive(Component)]
pub(super) struct Distant(BTreeSet<Entity>);

/// The parts whose mesh another thread makes.
#[derive(Resource, Default)]
pub(super) struct Making(pub(super) Option<(BTreeSet<Entity>, Work<Mesh>)>);

/// All of them have the same attributes, so merging them cannot fail.
pub(super) fn joined(meshes: impl Iterator<Item = Mesh>) -> Option<Mesh> {
    let joined = meshes.reduce(|mut all, mesh| {
        let _ = all.merge(&mesh);
        all
    });
    joined.map(measured)
}

fn look(mesh: Handle<Mesh>, earth: &Earth) -> impl Bundle {
    let material = MeshMaterial3d(earth.0.clone());
    (Mesh3d(mesh), material, NotShadowCaster, not_mirrored())
}

fn show(shown: &mut Mut<Visibility>, is_shown: bool) {
    shown.set_if_neq(if is_shown { Visibility::Inherited } else { Visibility::Hidden });
}

/// Shows one mesh for all the pieces that the camera sees with their far look only.
pub(super) fn join_the_outlines(
    mut commands: Commands,
    (mut meshes, earth): (ResMut<Assets<Mesh>>, Res<Earth>),
    choice: Option<Res<QualityChoice>>,
    camera: Single<&Transform, Eye>,
    mut pieces: Query<(Entity, &Outline, &Transform, &mut Visibility), Without<Camera3d>>,
    shown: Query<(Entity, &Outlines)>,
) {
    let from = Reach::now(choice.as_deref()).shape + FOR_SURE;
    let before = shown.iter().next().map_or(&[][..], |(_, it)| &it.0);
    let is_far = |entity: Entity, at: &Transform| {
        let from = if before.contains(&entity) { from - STAYS } else { from };
        camera.translation.distance(at.translation) > from
    };
    let far: Vec<Entity> =
        pieces.iter().filter(|it| is_far(it.0, it.2)).map(|(entity, ..)| entity).collect();
    if far == before {
        return;
    }
    for (old, _) in &shown {
        commands.entity(old).despawn();
    }
    for (entity, .., mut visibility) in &mut pieces {
        show(&mut visibility, !far.contains(&entity));
    }
    let these = far.iter().filter_map(|&it| pieces.get(it).ok());
    let mesh = joined(these.map(|(_, it, at, _)| it.0.clone().translated_by(at.translation)));
    if let Some(mesh) = mesh {
        let look = look(meshes.add(mesh), &earth);
        commands.spawn((Name::new("Ground some way off"), Outlines(far), look));
    }
}

/// Shows one mesh for all parts of the map that are far away. Another thread makes it, and until then
/// each part shows its own.
pub(super) fn join_the_distance(
    mut commands: Commands,
    (mut meshes, earth): (ResMut<Assets<Mesh>>, Res<Earth>),
    camera: Single<&Transform, Eye>,
    mut parts: Query<(Entity, &FarGround, &mut Visibility), Without<Camera3d>>,
    shown: Query<(Entity, &Distant)>,
    mut making: ResMut<Making>,
) {
    let Vec3 { x, z, .. } = camera.translation;
    let is_far = |entity: Entity, from: f32| {
        let away = |it: &FarGround| it.area.is_none_or(|area| area.distance(x, z) > from);
        parts.get(entity).is_ok_and(|(_, it, _)| away(it))
    };
    let all_far = |these: &BTreeSet<Entity>| these.iter().all(|&it| is_far(it, STILL_DISTANT));
    // A part that is made again is another entity, so an old mesh never shows beside a new one.
    let old = shown.iter().next();
    let mut now = old.filter(|(_, it)| all_far(&it.0)).map(|(_, it)| it.0.clone());
    let mut next = None;
    if making.0.as_ref().is_some_and(|(_, work)| work.is_ready())
        && let Some((these, work)) = making.0.take()
        && all_far(&these)
    {
        next = Some(work.finish());
        now = Some(these);
    }
    if (next.is_some() || now.is_none())
        && let Some((old, _)) = old
    {
        commands.entity(old).despawn();
    }
    let here = now.unwrap_or_default();
    let wanted: BTreeSet<Entity> = parts
        .iter()
        .map(|(entity, ..)| entity)
        .filter(|&it| is_far(it, if here.contains(&it) { STILL_DISTANT } else { DISTANT }))
        .collect();
    if making.0.is_none() && wanted != here && wanted.len() > 1 {
        let these = wanted.iter().filter_map(|&it| parts.get(it).ok());
        let these: Vec<_> = these.map(|(_, it, _)| it.squares.clone()).collect();
        let work = Work::start(move || {
            measured(from_far(these.iter().flat_map(|it| it.iter()), ground::DISTANT_BULGE))
        });
        making.0 = Some((wanted, work));
    }
    for (entity, _, mut visibility) in &mut parts {
        show(&mut visibility, !here.contains(&entity));
    }
    if let Some(mesh) = next {
        let look = look(meshes.add(mesh), &earth);
        commands.spawn((Name::new("Distant ground"), Distant(here), look));
    }
}
