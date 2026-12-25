//! The parts of the map whose far looks are one mesh.
//!
//! Each part joins the looks that are there. A plain house of the right size stands in for the others,
//! and the part is joined again once they came.

use std::{
    collections::{BTreeMap, HashMap, HashSet},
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
    loading::Loading,
    making::{FAR, PLAIN},
    near::{AHEAD, AT_THE_START},
    veil::Veil,
};
use crate::{
    finish::TownPaint,
    ground::Shape,
    mirror::Eye,
    quality::{self, QualityChoice},
    soup::Soup,
    town_look::Look,
    work::{self, Steps},
};

/// How far away the middle of such a part shows on the light levels, in metres. `town.rs` lets things
/// go at about the same distance.
pub(super) const FAR_WHEN_LIGHT: f32 = 220.0;
/// The same on the lowest level of a computer, in metres. From here, the haze of a dry day takes nine
/// tenths of what one sees, and each part costs a draw call.
const FAR_IN_THE_HAZE: f32 = 700.0;
/// Side of a part of the map whose far looks are one mesh, in metres.
const REGION: f32 = 130.0;
/// Other looks of the same part may come within this time, in seconds. Then it is joined only once.
const MORE_MAY_COME: f32 = 2.0;
/// The roof of what stands in for a house: its colour, and its share of the height.
const ROOF: (Color, f32) = (Color::srgb_u8(0x9a, 0x7d, 0x6c), 0.14);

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

/// Up to how far the middle of a part of the map shows on this level, in metres.
pub(super) fn far_until(level: Level) -> f32 {
    match level {
        Level::Least | Level::Light => FAR_WHEN_LIGHT,
        Level::Medium => FAR_IN_THE_HAZE,
        Level::Strong | Level::Full => OUT_OF_SIGHT,
    }
}

/// Up to how far the far looks of a part of the map show. The road out of it is too long to hide.
pub(super) fn far_range(far: &FarTown, level: Level) -> VisibilityRange {
    VisibilityRange::abrupt(0.0, far.0.map_or(OUT_OF_SIGHT, |_| far_until(level)))
}

/// One part of the map.
struct Part {
    things: Arc<Vec<BuiltThing>>,
    looks: HashSet<Look>,
    /// What shows it now, and the looks that no plain house stands in for there.
    shown: Option<(Entity, HashSet<Look>)>,
    /// When the last of its looks came, in seconds since the start.
    latest: f32,
}

/// The mesh of a part while it is joined.
struct Joining {
    region: Region,
    real: HashSet<Look>,
    steps: Steps<Mesh>,
}

/// The far town of this map, and the far looks that are there.
#[derive(Resource, Default)]
pub(super) struct FarTowns {
    parts: BTreeMap<Region, Part>,
    from_afar: HashMap<Look, Arc<Soup>>,
    joining: Option<Joining>,
}

impl Part {
    /// The looks that are there but not in its mesh, and whether some are still missing.
    fn news(&self, known: &HashMap<Look, Arc<Soup>>) -> (usize, bool) {
        let there = self.looks.iter().filter(|look| known.contains_key(look)).count();
        let real = self.shown.as_ref().map_or(0, |(_, real)| real.len());
        (there - real.min(there), there < self.looks.len())
    }
}

impl FarTowns {
    /// Forgets the last map and lists what people built on this one.
    pub(super) fn list(&mut self, map: &Map, shape: &Shape) {
        let mut parts: BTreeMap<Region, Vec<BuiltThing>> = BTreeMap::new();
        for thing in built_things(map, shape) {
            if thing.look.shows_from_afar() {
                parts.entry(thing.region).or_default().push(thing);
            }
        }
        let part = |things: Vec<BuiltThing>| Part {
            looks: things.iter().map(|thing| thing.look).collect(),
            things: Arc::new(things),
            shown: None,
            latest: 0.0,
        };
        self.parts = parts.into_iter().map(|(region, things)| (region, part(things))).collect();
        self.joining = None;
    }

    /// Takes in the far look of something. It stays, also when the rest of the look goes.
    pub(super) fn know(&mut self, look: Look, far: Soup, now: f32) {
        if self.from_afar.insert(look, Arc::new(far)).is_none() {
            for part in self.parts.values_mut().filter(|part| part.looks.contains(&look)) {
                part.latest = now;
            }
        }
    }

    /// Whether something here may show its own look. Before that, what stands in for it would show too.
    pub(super) fn makes_room(&self, look: Look, region: Region) -> bool {
        self.parts.get(&region).is_none_or(|part| {
            !part.looks.contains(&look)
                || part.shown.as_ref().is_some_and(|(_, real)| real.contains(&look))
        })
    }

    /// Whether the parts around the player show all that is there.
    pub(super) fn has_the_nearest(&self, eye: Vec2) -> bool {
        self.parts
            .iter()
            .filter(|(region, _)| away(**region, eye) < AT_THE_START)
            .all(|(_, part)| part.shown.is_some() && part.news(&self.from_afar).0 == 0)
    }

    /// Whether every part shows all that is there.
    fn is_done(&self, level: Level, eye: Vec2) -> bool {
        self.joining.is_none() && self.next(level, eye, f32::INFINITY).is_none()
    }

    /// The nearest part that has something new to show.
    fn next(&self, level: Level, eye: Vec2, now: f32) -> Option<Region> {
        let has_news = |(region, part): &(&Region, &Part)| {
            if away(**region, eye) > far_until(level) + AHEAD {
                return false;
            }
            let (new, more_come) = part.news(&self.from_afar);
            let may_wait = more_come && now - part.latest < MORE_MAY_COME;
            part.shown.is_none() || (new > 0 && !may_wait)
        };
        let parts = self.parts.iter().filter(has_news);
        let next =
            parts.min_by(|(one, _), (other, _)| away(**one, eye).total_cmp(&away(**other, eye)));
        next.map(|(region, _)| *region)
    }
}

/// How far the middle of a part is from here. The road out is always near.
fn away(region: Region, eye: Vec2) -> f32 {
    region.map_or(0.0, |_| middle_of(region).xz().distance(eye))
}

/// Joins the next part, and shows it in the place of its older mesh.
pub(super) fn join(
    mut commands: Commands,
    (mut far, mut loading): (ResMut<FarTowns>, ResMut<Loading>),
    mut meshes: ResMut<Assets<Mesh>>,
    (paint, mut veil): (Res<TownPaint>, ResMut<Veil>),
    (time, choice): (Res<Time<Real>>, Option<Res<QualityChoice>>),
    camera: Query<&GlobalTransform, Eye>,
) {
    let level = quality::now(choice);
    let eye = camera.iter().next().map_or(Vec2::ZERO, |eye| eye.translation().xz());
    let far = &mut *far;
    if let Some(Joining { region, steps, .. }) = &mut far.joining
        && let Some(mesh) = veil.go_on(steps)
        && let region = *region
        && let Some(Joining { real, .. }) = far.joining.take()
        && let Some(part) = far.parts.get_mut(&region)
    {
        let town = FarTown(region);
        let shown = commands.spawn((
            Name::new("Far town"),
            far_range(&town, level),
            town,
            Transform::from_translation(middle_of(region)),
            Mesh3d(meshes.add(mesh)),
            MeshMaterial3d(paint.0.clone()),
            // Shadows only reach things that show a nearer look.
            NotShadowCaster,
        ));
        if let Some((old, _)) = part.shown.replace((shown.id(), real)) {
            commands.entity(old).despawn();
        }
    }
    if far.joining.is_none()
        && let Some(region) = far.next(level, eye, time.elapsed_secs())
        && let Some(part) = far.parts.get(&region)
    {
        let known =
            part.looks.iter().filter_map(|look| Some((*look, far.from_afar.get(look)?.clone())));
        let known: HashMap<Look, Arc<Soup>> = known.collect();
        let real = known.keys().copied().collect();
        let steps = Steps::start(joined(part.things.clone(), known));
        far.joining = Some(Joining { region, real, steps });
    }
    loading.far_is_done = far.is_done(level, eye);
}

/// The far looks of all these things in one mesh.
async fn joined(things: Arc<Vec<BuiltThing>>, known: HashMap<Look, Arc<Soup>>) -> Mesh {
    let mut all = Soup::default();
    let mut plain: HashMap<Look, Soup> = HashMap::new();
    for BuiltThing { look, place, region, coat } in things.iter() {
        work::pause().await;
        let place = place.with_translation(place.translation - middle_of(*region));
        let painted = coat.filter(|_| known.contains_key(look)).map(|coat| {
            let mut boxes = look.frame();
            coat.paint(&mut boxes);
            boxed(&boxes, PLAIN.to_linear().to_f32_array()).simpler(look.most_from_afar()[1], FAR)
        });
        let far = match (&painted, known.get(look)) {
            (Some(painted), _) => painted,
            (None, Some(far)) => far,
            (None, None) => plain.entry(*look).or_insert_with(|| stand_in(*look)),
        };
        all.add(far, place);
    }
    work::pause().await;
    all.mesh()
}

/// What stands in for something whose files are not there yet: its frame, or a plain house with a roof.
fn stand_in(look: Look) -> Soup {
    let frame = look.frame();
    let walls = PLAIN.to_linear().to_f32_array();
    if !frame.is_empty() {
        return boxed(&frame, walls);
    }
    let size = look.size();
    if size.y < 2.0 {
        return Soup::boxed(Vec3::Y * size.y / 2.0, size, walls);
    }
    let (color, share) = ROOF;
    let (roof, wall) = (size.y * share, size.y * (1.0 - share));
    let inside = Vec3::new(0.9, 1.0, 0.9);
    let mut house = Soup::boxed(Vec3::Y * wall / 2.0, size.with_y(wall) * inside, walls);
    let roof = Soup::boxed(
        Vec3::Y * (wall + roof / 2.0),
        size.with_y(roof),
        color.to_linear().to_f32_array(),
    );
    house.add(&roof, Transform::IDENTITY);
    house
}

#[cfg(test)]
mod tests {
    use benskin_sim::map::BuildingKind;

    use super::*;

    const HOUSE: Look = Look::Building(BuildingKind::House, 0);
    const SHOP: Look = Look::Building(BuildingKind::Shop, 0);
    const HERE: Region = Some((0, 0));

    fn town() -> FarTowns {
        let part = |looks: &[Look]| Part {
            things: Arc::default(),
            looks: looks.iter().copied().collect(),
            shown: None,
            latest: 0.0,
        };
        let parts = BTreeMap::from([(HERE, part(&[HOUSE, SHOP])), (Some((9, 0)), part(&[HOUSE]))]);
        FarTowns { parts, ..default() }
    }

    fn show(far: &mut FarTowns, looks: &[Look]) {
        let part = far.parts.get_mut(&HERE).unwrap();
        part.shown = Some((Entity::PLACEHOLDER, looks.iter().copied().collect()));
    }

    #[test]
    fn the_nearest_part_comes_first_and_a_phone_leaves_the_far_ones() {
        let mut far = town();
        assert_eq!(far.next(Level::Strong, Vec2::ZERO, 0.0), Some(HERE));
        show(&mut far, &[]);
        assert_eq!(far.next(Level::Strong, Vec2::ZERO, 0.0), Some(Some((9, 0))));
        assert_eq!(far.next(Level::Light, Vec2::ZERO, 0.0), None);
    }

    #[test]
    fn a_part_waits_a_little_for_its_other_looks() {
        let mut far = town();
        show(&mut far, &[]);
        far.know(HOUSE, Soup::default(), 10.0);
        assert_eq!(far.next(Level::Light, Vec2::ZERO, 10.5), None);
        assert_eq!(far.next(Level::Light, Vec2::ZERO, 13.0), Some(HERE));
        far.know(SHOP, Soup::default(), 10.6);
        assert_eq!(far.next(Level::Light, Vec2::ZERO, 10.7), Some(HERE));
    }

    #[test]
    fn a_house_shows_its_look_only_where_no_plain_one_stands() {
        let mut far = town();
        assert!(!far.makes_room(HOUSE, HERE));
        show(&mut far, &[HOUSE]);
        assert!(far.makes_room(HOUSE, HERE) && !far.makes_room(SHOP, HERE));
        // Nothing of the far town stands there.
        assert!(far.makes_room(SHOP, Some((4, 4))));
    }

    #[test]
    fn a_plain_house_is_as_large_as_the_real_one() {
        let (low, high) = {
            let house = stand_in(HOUSE).mesh();
            let corners = house.attribute(Mesh::ATTRIBUTE_POSITION).unwrap().as_float3().unwrap();
            let corners = || corners.iter().copied().map(Vec3::from);
            (corners().fold(Vec3::MAX, Vec3::min), corners().fold(Vec3::MIN, Vec3::max))
        };
        assert!((high - low).abs_diff_eq(HOUSE.size(), 0.01));
    }
}
