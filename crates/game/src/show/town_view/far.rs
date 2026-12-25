//! The parts of the map whose far looks are one mesh.

use std::{
    collections::{BTreeMap, HashMap},
    sync::Arc,
};

use benskin_sim::{
    map::{Map, STRIP},
    quality::Level,
};
use bevy::{camera::visibility::VisibilityRange, light::NotShadowCaster, prelude::*};

use super::{
    OUT_OF_SIGHT,
    built::{BuiltThing, boxed, built_things},
    making::{FAR, PLAIN},
};
use crate::{
    finish::{Finished, TownPaint},
    ground::{Shape, Town},
    quality::{self, QualityChoice},
    soup::Soup,
    town_look::Look,
    work::Work,
};

/// How far away the middle of such a part shows on the light levels, in metres. `town.rs` lets things
/// go at about the same distance.
pub(super) const FAR_WHEN_LIGHT: f32 = 220.0;
/// The same on the lowest level of a computer, in metres. From here, the haze of a dry day takes nine
/// tenths of what one sees, and each part costs a draw call.
const FAR_IN_THE_HAZE: f32 = 700.0;
/// Side of a part of the map whose far looks are one mesh, in metres.
const REGION: f32 = 130.0;

/// The far looks of all that people built in one part of the map.
#[derive(Component)]
pub struct FarTown(pub(crate) Region);

/// A part of the map: a square, or all of the road out of the centre, where little stands.
pub(crate) type Region = Option<(i32, i32)>;

pub(super) fn region(map: &Map, at: Vec3) -> Region {
    let part = (at.xz() / REGION).round().as_ivec2();
    let is_beside_the_road_out = at.x.abs() <= STRIP && !map.is_in_a_zone(at.x, at.z);
    (!is_beside_the_road_out).then_some((part.x, part.y))
}

/// Where the mesh of a part of the map has its origin.
pub(super) fn middle_of(region: Region) -> Vec3 {
    region.map_or(Vec3::ZERO, |(x, z)| Vec3::new(x as f32, 0.0, z as f32) * REGION)
}

/// Up to how far the far looks of a part of the map show. The road out of it is too long to hide.
pub(super) fn far_range(far: &FarTown, level: Level) -> VisibilityRange {
    let until = match level {
        _ if far.0.is_none() => OUT_OF_SIGHT,
        Level::Least | Level::Light => FAR_WHEN_LIGHT,
        Level::Medium => FAR_IN_THE_HAZE,
        Level::Strong | Level::Full => OUT_OF_SIGHT,
    };
    VisibilityRange::abrupt(0.0, until)
}

/// The far look of each thing that shows from afar.
pub(super) type FromAfar = Arc<HashMap<Look, Soup>>;

/// The far looks of all these things, one mesh for each part of the map.
pub(super) fn join(built: &[BuiltThing], from_afar: &HashMap<Look, Soup>) -> Vec<(Region, Mesh)> {
    let mut regions: BTreeMap<Region, Soup> = BTreeMap::new();
    for BuiltThing { look, place, region, coat } in built {
        let Some(far) = from_afar.get(look) else { continue };
        let place = place.with_translation(place.translation - middle_of(*region));
        let painted = coat.map(|coat| {
            let mut boxes = look.frame();
            coat.paint(&mut boxes);
            boxed(&boxes, PLAIN.to_linear().to_f32_array())
                .simpler_inside(look.most_from_afar()[1], FAR)
        });
        regions.entry(*region).or_default().add(painted.as_ref().unwrap_or(far), place);
    }
    regions.iter().map(|(&region, soup)| (region, soup.mesh())).collect()
}

/// Shows the far looks of a map.
pub(super) fn spawn(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    (far, paint): (Vec<(Region, Mesh)>, &Handle<Finished>),
    level: Level,
) {
    for (region, mesh) in far {
        let far = FarTown(region);
        commands.spawn((
            Name::new("Far town"),
            far_range(&far, level),
            far,
            Transform::from_translation(middle_of(region)),
            Mesh3d(meshes.add(mesh)),
            MeshMaterial3d(paint.clone()),
            // Shadows only reach things that show a nearer look.
            NotShadowCaster,
        ));
    }
}

/// The far looks of the map that the player just came to, while another thread joins them. The
/// ones of the first map come with the models.
#[derive(Resource)]
pub(super) struct NextFar {
    pub(super) from_afar: FromAfar,
    joining: Option<Work<Vec<(Region, Mesh)>>>,
}

impl NextFar {
    pub(super) fn new(from_afar: FromAfar) -> Self {
        Self { from_afar, joining: None }
    }
}

/// Starts to join the far looks of the map that the player came to.
pub(super) fn join_the_next(next: Option<ResMut<NextFar>>, (town, shape): (Res<Town>, Res<Shape>)) {
    let Some(mut next) = next else { return };
    let from_afar = Arc::clone(&next.from_afar);
    let built = built_things(&town.0, &shape);
    next.joining = Some(Work::start(move || join(&built, &from_afar)));
}

pub(super) fn show_the_next(
    mut commands: Commands,
    mut next: ResMut<NextFar>,
    mut meshes: ResMut<Assets<Mesh>>,
    paint: Res<TownPaint>,
    choice: Option<Res<QualityChoice>>,
) {
    if next.bypass_change_detection().joining.as_ref().is_some_and(Work::is_ready)
        && let Some(work) = next.joining.take()
    {
        spawn(&mut commands, &mut meshes, (work.finish(), &paint.0), quality::now(choice));
    }
}
