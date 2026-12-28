//! The trees of the forest further away: pictures of themselves, in a few meshes around the camera.

use std::{array, sync::Arc};

use benskin_sim::{
    forest::{Forest, Tree},
    quality::Level,
    relief::Relief,
};
use bevy::{light::NotShadowCaster, prelude::*};

use super::{SQUARE, Trees, Wood, always_dithered, area_of, portraits_show, reach};
use crate::{
    flora::{Net, PlantPaint, Thicket, holds},
    ground::{Shape, Town},
    measured::measured,
    mirror::{Eye, not_mirrored},
    quality::{self, QualityChoice},
    work::Work,
};

/// The meshes, one for each corner of the sky. The engine leaves out those behind the camera.
const PARTS: usize = 4;
/// The next pictures grow when the camera is this far from the middle of the last ones, in metres.
const STARTS: f32 = 10.0;
/// They are right for a camera up to this far from their middle.
const MARGIN: f32 = 30.0;

/// The pictures around the camera. Their middle is a place of the country.
#[derive(Resource, Default)]
pub(super) struct Afar {
    level: Option<Level>,
    middle: Option<Vec2>,
    growing: Option<Work<[Option<Mesh>; PARTS]>>,
    pub(super) here: Vec<Entity>,
}

/// The pictures around this place of the country, seen from there.
pub(super) fn pictures(
    forest: &Forest,
    relief: &Relief,
    level: Level,
    (net, at): (Net, Vec2),
) -> [Thicket; PARTS] {
    let mut parts: [Thicket; PARTS] = array::from_fn(|_| Thicket::default());
    let far = reach(level) + MARGIN;
    let around = (far / SQUARE).ceil() as i32;
    let (column, row) = ((at.x / SQUARE).round() as i32, (at.y / SQUARE).round() as i32);
    let span = portraits_show(level);
    let squares = (-around..=around)
        .flat_map(|dx| (-around..=around).map(move |dz| area_of((column + dx, row + dz))));
    for area in squares.filter(|area| area.distance(at.x, at.y) < far) {
        let on_map = net.part(&area);
        let ground = relief.within(&on_map).smooth();
        for tree in forest.trees(&on_map) {
            let place = net.out(tree.at.into());
            let away = place - at;
            if holds(&area, place) && span.may_show(away.length(), MARGIN) {
                let part = usize::from(away.x > 0.0) + 2 * usize::from(away.y > 0.0);
                let height = ground.lifted(tree.at.0, tree.at.1) + ground.bed(tree.at.0, tree.at.1);
                let tree = Tree { turn: net.turned(tree.turn), ..tree };
                parts[part].portrait(&tree, Vec3::new(away.x, height, away.y), span);
            }
        }
    }
    parts
}

/// Starts the next pictures when the camera has moved.
pub(super) fn grow(
    wood: Res<Wood>,
    (shape, town): (Res<Shape>, Res<Town>),
    choice: Option<Res<QualityChoice>>,
    camera: Single<&Transform, Eye>,
    mut afar: ResMut<Afar>,
) {
    let net = Net::over(town.0.region);
    let (level, at) = (quality::now(choice), net.out(camera.translation.xz()));
    let is_other = afar.level != Some(level);
    let is_far = afar.middle.is_none_or(|it| it.distance(at) > STARTS);
    if afar.growing.is_some() || !(is_other || is_far) {
        return;
    }
    (afar.level, afar.middle) = (Some(level), Some(at));
    let (forest, relief): (_, Arc<Relief>) = (wood.forest.clone(), shape.0.clone().into());
    afar.growing = Some(Work::start(move || {
        pictures(&forest, &relief, level, (net, at)).map(|it| it.mesh().map(measured))
    }));
}

/// Shows the next pictures in the place of the last ones.
pub(super) fn show(
    mut commands: Commands,
    (paint, town): (Res<PlantPaint>, Res<Town>),
    mut meshes: ResMut<Assets<Mesh>>,
    mut afar: ResMut<Afar>,
) {
    let Some(work) = afar.growing.take_if(|it| it.is_ready()) else { return };
    let Some(middle) = afar.middle else { return };
    for old in std::mem::take(&mut afar.here) {
        commands.entity(old).despawn();
    }
    for mesh in work.finish().into_iter().flatten() {
        let pictures = commands.spawn((
            Name::new("Forest far away"),
            Trees,
            Mesh3d(meshes.add(mesh)),
            MeshMaterial3d(paint.portraits.clone()),
            Net::over(town.0.region).place(middle),
            always_dithered(),
            not_mirrored(),
            NotShadowCaster,
        ));
        afar.here.push(pictures.id());
    }
}
