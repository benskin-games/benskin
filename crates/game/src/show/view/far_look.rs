//! The ground of the streets as it looks from far, one mesh for each part of the map. A stretch that gets its ruts
//! and holes leaves that mesh, so the mesh is made again. Another thread does it, so that no frame waits.

use std::{collections::BTreeMap, sync::Arc};

use benskin_sim::{
    map::{Area, Map},
    relief::Relief,
};
use bevy::{light::NotShadowCaster, prelude::*};

use super::{
    Earth,
    ahead::{Ahead, has_its_shape},
    dressing::{Dressed, FarLook, Part, show_on_a_hill},
    joined::{FarGround, joined},
    smooth_ground::{HillLook, KnownCorners, Square, hill_looks, level_mesh, off_the_hills},
};
use crate::{
    ground::{Piece, Shape, Stretch, Town},
    lingers::Lingers,
    mirror::not_mirrored,
    work::Work,
};

/// Stretches, each with a yes or no.
type Looks = Vec<(Entity, bool)>;

/// The ground of the last map, for a while after a ride over a gate.
type LastGround<'w, 's> = Query<'w, 's, (), With<Lingers>>;

type Stretches<'w, 's> =
    Query<'w, 's, (Entity, &'static Stretch, &'static FarLook, Option<&'static Ahead>)>;

/// Shows this stretch until the mesh of its part has it.
#[derive(Component)]
pub(super) struct StandsIn(pub(super) Entity);

/// What is known about the ground of this map.
#[derive(Resource, Default)]
pub(super) struct Memory {
    /// Every stretch, and whether it shows from far only.
    seen: Looks,
    /// For each part of the map, the stretches that its mesh has to show, and whether they need a hanging edge.
    wanted: BTreeMap<Part, Looks>,
    /// The same for the mesh that is there.
    shown: BTreeMap<Part, Looks>,
    /// The ground and its map, for the other thread.
    here: Option<Arc<(Relief, Map)>>,
    known: KnownCorners,
    making: Option<Making>,
}

/// The mesh that another thread makes.
struct Making {
    part: Part,
    far: Looks,
    /// It gives back what it learned about the corners.
    work: Work<(Made, KnownCorners)>,
}

/// A stretch that a mesh has to show.
struct Far {
    pieces: Vec<Piece>,
    area: Area,
    /// Its look with a hanging edge, if it needs one.
    hanging: Option<Arc<Mesh>>,
}

/// How a part of the map looks from far.
struct Made {
    near: Option<Mesh>,
    hills: Vec<HillLook>,
    squares: Vec<Square>,
    area: Option<Area>,
}

impl Made {
    fn of(relief: &Relief, map: &Map, far: &[Far], known: &mut KnownCorners) -> Self {
        // Where all ground around is level too, no edge has to hang, and neighbours are one block.
        let level = far.iter().filter(|it| it.hanging.is_none());
        let mut level: Vec<_> = level.flat_map(|it| it.pieces.iter().map(|it| it.middle)).collect();
        level.sort_by(|one, other| one.1.total_cmp(&other.1).then(one.0.total_cmp(&other.0)));
        let hills = hill_looks(relief, map, &level, known);
        let level = off_the_hills(map, &level);
        let level = (!level.is_empty()).then(|| level_mesh(relief, &level, known));
        let hanging = || far.iter().filter_map(|it| it.hanging.as_deref());
        let near = joined(hanging().cloned().chain(level));
        // From very far, nobody sees an edge.
        let (one, other): (Vec<_>, Vec<_>) = far.iter().partition(|it| it.hanging.is_some());
        let all = one.into_iter().chain(other).flat_map(|it| &it.pieces);
        let squares = known.squares(relief, all.flat_map(Piece::squares));
        Self { near, hills, squares, area: far.iter().map(|it| it.area).reduce(Area::with) }
    }

    fn show(self, part: Part, commands: &mut Commands, meshes: &mut Assets<Mesh>, earth: &Earth) {
        let Self { near, hills, squares, area: Some(area) } = self else { return };
        let mut look = commands.spawn((
            Name::new("Far ground"),
            FarGround { part: Some(part), area: Some(area), squares: Arc::new(squares) },
            Transform::default(),
            Visibility::default(),
        ));
        if let Some(near) = near {
            look.insert(plain(meshes.add(near), earth));
        }
        for hill in hills {
            show_on_a_hill(&mut look, meshes, earth, hill.middle, hill.looks);
        }
    }
}

fn plain(mesh: Handle<Mesh>, earth: &Earth) -> impl Bundle {
    (Mesh3d(mesh), MeshMaterial3d(earth.0.clone()), NotShadowCaster, not_mirrored())
}

impl Memory {
    /// Whether another thread makes a mesh. Until it is there, the old mesh and the ruts of a stretch can both show.
    #[cfg(test)]
    pub(super) fn is_making(&self) -> bool {
        self.making.is_some()
    }

    /// Lists what each part has to show, when that changed.
    fn look_around(&mut self, stretches: &Stretches, dressed: &Query<(), With<Dressed>>) -> bool {
        let is_far = |stretch: &Stretch, ahead| !has_its_shape(stretch, ahead, dressed);
        // Asking which stretches lie beside each other takes long, so nothing asks while all stay as
        // they are.
        let same = stretches.iter().map(|(entity, it, _, ahead)| (entity, is_far(it, ahead)));
        if same.clone().eq(self.seen.iter().copied()) {
            return false;
        }
        self.seen = same.collect();
        let uneven =
            stretches.iter().filter(|(_, it, _, ahead)| it.is_main() || !is_far(it, *ahead));
        let uneven: Vec<Area> = uneven.map(|(_, it, ..)| it.area().grown(1.0)).collect();
        self.wanted.clear();
        for (entity, stretch, look, ahead) in stretches {
            let part = self.wanted.entry(look.part).or_default();
            if is_far(stretch, ahead) {
                part.push((entity, uneven.iter().any(|area| area.overlaps(&stretch.area()))));
            }
        }
        let wanted = &self.wanted;
        self.shown.retain(|part, _| wanted.contains_key(part));
        true
    }

    /// The parts whose mesh is another one than it has to be.
    fn old_parts(&self) -> Vec<Part> {
        let is_old = |(part, far): &(&Part, &Looks)| self.shown.get(*part) != Some(*far);
        self.wanted.iter().filter(is_old).map(|(part, _)| *part).collect()
    }

    /// The stretches that lost their ruts, and that the mesh of their part does not have yet.
    fn missing(&self) -> Vec<Entity> {
        let has = |looks: &Looks, stretch| looks.iter().any(|it| it.0 == stretch);
        let parts = self.wanted.iter().filter_map(|(part, far)| Some((self.shown.get(part)?, far)));
        let missing = parts.flat_map(|(shown, far)| {
            far.iter().map(|it| it.0).filter(move |&stretch| !has(shown, stretch))
        });
        missing.collect()
    }
}

/// Shows the far look of a stretch until something shows its ruts and holes. The mesh is only made again
/// when that changes: it has few triangles.
pub(super) fn join_the_far_look(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    (earth, shape, town): (Res<Earth>, Res<Shape>, Res<Town>),
    (stretches, dressed): (Stretches, Query<(), With<Dressed>>),
    ground: Query<(Entity, &FarGround)>,
    (stand_ins, last): (Query<(Entity, &StandsIn)>, LastGround),
    mut memory: ResMut<Memory>,
) {
    let memory = &mut *memory;
    if shape.is_changed() {
        *memory = Memory::default();
    }
    if town.is_changed() {
        memory.here = None;
    }
    let mut is_new = memory.look_around(&stretches, &dressed);
    let mut replace = |commands: &mut Commands, part: Part, made: Made| {
        for (old, _) in ground.iter().filter(|(_, ground)| ground.part == Some(part)) {
            commands.entity(old).despawn();
        }
        made.show(part, commands, &mut meshes, &earth);
    };
    if let Some(Making { part, far, work }) = memory.making.take_if(|it| it.work.is_ready()) {
        let (made, known) = work.finish();
        memory.known = known;
        replace(&mut commands, part, made);
        memory.shown.insert(part, far);
        is_new = true;
    }
    if !is_new && memory.making.is_none() && memory.old_parts().is_empty() {
        return;
    }
    let far_of = |looks: &Looks| -> Vec<Far> {
        let far = |&(stretch, hangs): &(Entity, bool)| {
            let (_, it, look, _) = stretches.get(stretch).ok()?;
            let hanging = hangs.then(|| look.hanging.clone());
            Some(Far { pieces: it.pieces.clone(), area: it.area(), hanging })
        };
        looks.iter().filter_map(far).collect()
    };
    let old = memory.old_parts();
    // Nothing shows a new part yet, so it cannot wait for the other thread. While the ground of the last map stands
    // in for this one, no frame has to make all parts.
    let most = if last.is_empty() { usize::MAX } else { 1 };
    let new = old.iter().filter(|part| !memory.shown.contains_key(*part)).copied();
    for part in new.take(most).collect::<Vec<_>>() {
        let Some(looks) = memory.wanted.get(&part).cloned() else { continue };
        let made = Made::of(&shape.0, town.0.shown(), &far_of(&looks), &mut memory.known);
        replace(&mut commands, part, made);
        memory.shown.insert(part, looks);
    }
    let changed = old.into_iter().find(|part| memory.shown.get(part) != memory.wanted.get(part));
    if memory.making.is_none()
        && let Some(part) = changed.filter(|part| memory.shown.contains_key(part))
        && let Some(looks) = memory.wanted.get(&part).cloned()
    {
        let here = memory
            .here
            .get_or_insert_with(|| Arc::new((shape.0.clone(), town.0.shown().clone())))
            .clone();
        let (far, mut known) = (far_of(&looks), std::mem::take(&mut memory.known));
        let work = Work::start(move || {
            let made = Made::of(&here.0, &here.1, &far, &mut known);
            (made, known)
        });
        memory.making = Some(Making { part, far: looks, work });
    }
    // Otherwise one would look through the ground there.
    let missing = memory.missing();
    for (look, _) in stand_ins.iter().filter(|(_, it)| !missing.contains(&it.0)) {
        commands.entity(look).despawn();
    }
    for stretch in missing {
        if !stand_ins.iter().any(|(_, it)| it.0 == stretch)
            && let Ok((_, _, look, _)) = stretches.get(stretch)
        {
            let look = plain(meshes.add(Mesh::clone(&look.hanging)), &earth);
            commands.spawn((Name::new("Far ground for now"), StandsIn(stretch), look));
        }
    }
}
