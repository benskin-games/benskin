//! Brings each look when the player comes near the first thing that has it, and lets it go when they
//! are far from the last one. The nearest ones come first, a few at a time, so that a ride never stops.

use std::collections::{HashMap, HashSet};

use benskin_sim::quality::Platform;
use bevy::prelude::*;

use super::{
    Looks, New,
    beyond::{self, Beyond},
    built::{BuiltThing, all_things},
    facades::Facades,
    far::FarTowns,
    files::{Files, Shelf, are_settled, open},
    food,
    large::LargePictures,
    making::{Made, make},
    memory::holds_the_whole_map,
    mipmaps::Shrinking,
    near::{Need, Standing, needs, needs_beyond, standing_on},
    veil::Veil,
};
use crate::{
    finish::Finished,
    ground::{Shape, Town},
    mirror::Eye,
    quality::{self, QualityChoice},
    roof_garden::Roofs,
    town_detail::Better,
    town_look::Look,
    travel::{OfAMap, ThisMap},
    work::{self, Steps, Work},
};

/// How many looks load their files at the same time while the player sees the map.
const AT_ONCE: usize = 6;
/// The time between two looks at the map, in seconds. A bike goes 5 m meanwhile.
const EVERY: f32 = 0.25;

/// Looks that are made together.
type Batch = Steps<Vec<(Look, Made)>>;

/// The looks that are on their way.
#[derive(Resource, Default)]
pub struct Loading {
    pub(super) standing: Vec<Standing>,
    needs: HashMap<Look, Need>,
    files: HashMap<Look, Files>,
    making: Option<(HashSet<Look>, Batch)>,
    since_asked: f32,
    /// What the player sees first behind each gate, and the work that finds it.
    pub(super) beyond: Vec<Beyond>,
    pub(super) looking: Option<Work<Vec<Beyond>>>,
    /// Whether each part of the far town shows all that is there. `far.rs` sets it.
    pub(super) far_is_done: bool,
    /// Tests want every look, wherever the player is.
    pub(super) everything: bool,
}

impl Loading {
    /// Whether each part of the far town shows all that is there.
    pub(crate) fn far_is_done(&self) -> bool {
        self.far_is_done
    }

    /// Whether everything that the player needs here is there, also what still is far.
    #[must_use]
    pub fn is_done(&self) -> bool {
        !self.needs.is_empty() && self.files.is_empty() && self.making.is_none() && self.far_is_done
    }

    /// Whether the player sees something with this look first.
    pub(super) fn is_first(&self, look: Look) -> bool {
        self.needs.get(&look).is_some_and(|need| need.at_the_start)
    }

    /// The looks of what stands at most this far from a place.
    pub(super) fn looks_near(&self, at: Vec2, reach: f32) -> HashSet<Look> {
        let near = self.standing.iter().filter(|it| it.at.distance(at) < reach);
        near.map(|it| it.look).collect()
    }

    /// Whether everything that the player sees first is there.
    pub(super) fn has_the_first(&self, looks: &Looks) -> bool {
        let mut first = self.needs.iter().filter(|(_, need)| need.at_the_start);
        !self.needs.is_empty()
            && self.looking.is_none()
            && first.all(|(look, _)| looks.meshes.contains_key(look))
    }

    fn is_on_its_way(&self, look: Look) -> bool {
        self.files.contains_key(&look)
            || self.making.as_ref().is_some_and(|(looks, _)| looks.contains(&look))
    }
}

/// What stands on a map.
pub(super) struct Stands(Vec<BuiltThing>, Vec<Standing>);

impl OfAMap for Stands {
    fn of(town: &Town, shape: &Shape) -> Self {
        let things = all_things(town.0.shown(), shape);
        let standing = standing_on(town.0.shown(), &things);
        Self(things, standing)
    }
}

/// Lists what stands on the map that the player comes to.
pub(super) fn list(mut loading: ResMut<Loading>, map: ThisMap, mut far: ResMut<FarTowns>) {
    let Stands(things, standing) = map.part();
    loading.standing = standing;
    loading.needs.clear();
    loading.since_asked = f32::INFINITY;
    loading.beyond.clear();
    loading.looking = Some(beyond::look(&map.town));
    far.list(things);
}

/// Starts to load what the player needs next, and lets go of what is far behind.
pub(super) fn ask(
    (time, assets): (Res<Time<Real>>, Res<AssetServer>),
    mut loading: ResMut<Loading>,
    (mut looks, mut better, mut roofs): (ResMut<Looks>, ResMut<Better>, ResMut<Roofs>),
    (choice, veil): (Option<Res<QualityChoice>>, Res<Veil>),
    camera: Query<&GlobalTransform, Eye>,
    waiting: Query<&Look, New<super::Dressed>>,
) {
    let has_changed = choice.as_ref().is_some_and(|choice| choice.is_changed());
    loading.since_asked += time.delta_secs();
    if loading.since_asked > EVERY || has_changed {
        loading.since_asked = 0.0;
        let platform = choice.as_ref().map_or_else(Platform::of_this_build, |it| it.platform);
        let level = quality::now(choice);
        let eye = camera.iter().next().map_or(Vec2::ZERO, |eye| eye.translation().xz());
        let mut needs = needs(&loading.standing, eye, level);
        for look in &waiting {
            // Such as a car that comes from somewhere else.
            needs.entry(look.on(level)).or_insert(Need::NOW);
        }
        if holds_the_whole_map(platform) {
            // The nearest still come first.
            needs.values_mut().for_each(Need::keep);
        }
        for (look, need) in needs_beyond(&loading.beyond, eye, level) {
            needs.entry(look).or_insert(need).and(need);
        }
        if loading.everything {
            needs.extend(Look::all().map(|look| (look, Need::FIRST)));
        }
        let left: Vec<Look> = looks
            .meshes
            .keys()
            .filter(|look| needs.get(look).is_none_or(|need| !need.stays()))
            .copied()
            .collect();
        for look in left {
            looks.forget(look);
            better.forget(look);
            roofs.forget(look);
        }
        loading.needs = needs;
    }
    let mut next: Vec<(Look, Need)> = loading
        .needs
        .iter()
        .filter(|(look, need)| {
            need.loads() && !looks.meshes.contains_key(look) && !loading.is_on_its_way(**look)
        })
        .map(|(&look, &need)| (look, need))
        .collect();
    if next.is_empty() {
        return;
    }
    next.sort_by(|(_, one), (_, other)| one.turn.total_cmp(&other.turn));
    let is_first = |need: &Need| veil.is_closed() && need.at_the_start;
    let room = AT_ONCE.saturating_sub(loading.files.len());
    let first = next.iter().filter(|(_, need)| is_first(need)).count();
    next.sort_by_key(|(_, need)| !is_first(need));
    for (look, _) in next.into_iter().take(first.max(room)) {
        loading.files.insert(look, open(look, &assets));
    }
}

/// Starts to make the nearest look whose files are there. Behind the veil, all the first ones at once.
pub(super) fn read(
    (assets, colours): (Res<AssetServer>, Res<food::Colours>),
    (mut loading, veil): (ResMut<Loading>, Res<Veil>),
    mut shelf: Shelf,
) {
    if !colours.are_known() || loading.making.is_some() || loading.files.is_empty() {
        return;
    }
    let Loading { files, needs, making, .. } = &mut *loading;
    let is_first = |look: &Look| needs.get(look).is_some_and(|need| need.at_the_start);
    let is_there = |look: &Look| are_settled(&files[look], &assets);
    let batch: Vec<Look> = if veil.is_closed() && files.keys().any(is_first) {
        let first: Vec<Look> = files.keys().copied().filter(is_first).collect();
        if !first.iter().all(is_there) {
            return;
        }
        first
    } else {
        let turn = |look: &Look| needs.get(look).map_or(f32::INFINITY, |need| need.turn);
        let there = files.keys().copied().filter(is_there);
        there.min_by(|one, other| turn(one).total_cmp(&turn(other))).into_iter().collect()
    };
    let raw: Vec<_> = batch
        .iter()
        .filter_map(|look| Some((*look, shelf.read(*look, &files.remove(look)?))))
        .collect();
    if !raw.is_empty() {
        *making = Some((batch.into_iter().collect(), Steps::start(make_all(raw))));
    }
}

async fn make_all(raw: Vec<(Look, super::files::Raw)>) -> Vec<(Look, Made)> {
    #[cfg(not(target_arch = "wasm32"))]
    if raw.len() > 1 {
        let raw: Vec<_> =
            raw.into_iter().map(|(look, raw)| (look, std::sync::Mutex::new(Some(raw)))).collect();
        return work::on_all_cores(&raw, |(look, raw)| {
            let raw = raw.lock().ok().and_then(|mut raw| raw.take()).unwrap_or_default();
            (*look, work::now(make(*look, raw)))
        });
    }
    let mut made = Vec::with_capacity(raw.len());
    for (look, raw) in raw {
        made.push((look, make(look, raw).await));
        work::pause().await;
    }
    made
}

/// Works on, and puts what is made where `dress` finds it.
pub(super) fn take(
    time: Res<Time<Real>>,
    (mut loading, mut veil): (ResMut<Loading>, ResMut<Veil>),
    (mut looks, mut roofs): (ResMut<Looks>, ResMut<Roofs>),
    (mut better, mut far, mut facades): (ResMut<Better>, ResMut<FarTowns>, ResMut<Facades>),
    (mut meshes, mut materials): (ResMut<Assets<Mesh>>, ResMut<Assets<StandardMaterial>>),
    mut finished: ResMut<Assets<Finished>>,
    (mut shrinking, mut large): (ResMut<Shrinking>, ResMut<LargePictures>),
) {
    let Some((_, steps)) = &mut loading.making else { return };
    let Some(done) = veil.go_on(steps) else { return };
    loading.making = None;
    for (look, mut made) in done {
        roofs.know(look, std::mem::take(&mut made.tops));
        if let Some(source) = made.source.take() {
            better.know(look, source);
        }
        if let Some(facade) = made.facade.take() {
            let spots = facades.hang(facade.patches);
            let shapes = [made.middle.as_mut(), Some(&mut made.far)];
            for (mesh, shape) in made.meshes[1..].iter_mut().zip(shapes) {
                if let Some(shape) = shape {
                    shape.wear(&facade.sides, &spots);
                    *mesh = shape.mesh_with_faces();
                }
            }
        }
        if look.plain().shows_from_afar() && !look.stands_alone() {
            loading.far_is_done = false;
            far.know(look.plain(), std::mem::take(&mut made.far), time.elapsed_secs());
        }
        let small = made.paint.as_ref().and_then(|paint| paint.base_color_texture.clone());
        if let Some((model, small)) = look.large_picture().zip(small) {
            let turn = loading.needs.get(&look).map_or(f32::INFINITY, |need| need.turn);
            large.ask(model, small, turn);
        }
        looks.know(look, made, (&mut meshes, &mut materials, &mut finished), &mut shrinking);
    }
}
