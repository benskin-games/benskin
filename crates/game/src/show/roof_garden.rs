//! Ferns, mushrooms and grass on the old roofs that have moss. `moss.wesl` paints the moss, and the
//! plants grow where it is thick.
//!
//! All plants on the roofs of one square of the map are one mesh, or each house would cost a draw call.
//! Another thread makes it long before the camera is close enough to see it.

use std::{collections::HashMap, sync::Arc};

use benskin_sim::{map::BuildingKind, quality::Level};
use bevy::{camera::visibility::VisibilityRange, light::NotShadowCaster, prelude::*};
use fastrand::Rng;

use crate::{
    flora::{Detail, OnRoof, PlantPaint, RoofNursery, RoofPlants},
    mirror::{Eye, not_mirrored},
    quality::{self, QualityChoice},
    soup::Top,
    town_look::Look,
    travel::{MapStage, OnEachMap},
    work::Work,
};

mod moss;

/// Side of a square of the map whose roofs share a mesh, in metres.
const SQUARE: f32 = 48.0;
/// A square is ready this long before its first plant shows, in metres.
const AHEAD: f32 = 45.0;
/// It goes this much later than it came, in metres.
const LATER: f32 = 20.0;
/// The time between two looks at the map, in seconds.
const EVERY: f32 = 0.25;
/// Plants grow where the moss is so far over the place where it begins.
const THICK: f32 = 0.06;
/// Mushrooms show up to this share of the distance of the ferns.
const SMALL: f32 = 0.45;

pub(crate) fn add_to(app: &mut App) {
    app.init_resource::<Roofs>()
        .init_resource::<Gardens>()
        .on_each_map(MapStage::Now, || forget)
        .add_systems(Update, (plant, show).chain());
}

/// Whether moss may grow on this look. Nobody cleans the roof of a home, a shop or a shed. A statue, a
/// machine and a tower of glass have no such roof.
pub(crate) fn has_an_old_roof(look: Look) -> bool {
    use BuildingKind as Kind;
    let Look::Building(kind, _) = look else { return false };
    matches!(
        kind,
        Kind::House
            | Kind::Villa
            | Kind::Kitchen
            | Kind::Shop
            | Kind::Bar
            | Kind::TwoStorey
            | Kind::Unfinished
            | Kind::Rooms
            | Kind::TradingHouse
            | Kind::Terrace
            | Kind::PoliceHut
            | Kind::Veranda
            | Kind::StiltHouse
            | Kind::MarketHall
            | Kind::ChiefHall
            | Kind::HillHouse
            | Kind::HillShed
            | Kind::RailwayStation
            | Kind::GoodsShed
            | Kind::CoveredMarket
            | Kind::TownHall
            | Kind::RoundChurch
            | Kind::MarketShed
            | Kind::Ward
            | Kind::Classrooms
            | Kind::PartsShop
            | Kind::MechanicShed
            | Kind::DockerBar
            | Kind::CattleShed
            | Kind::BananaShed
            | Kind::EarthHouse
    )
}

/// How far from the camera the ferns show, in metres, and how fine the plants are.
fn reach(level: Level) -> Option<(f32, Detail)> {
    match level {
        Level::Least | Level::Light => None,
        Level::Medium => Some((34.0, Detail::Some)),
        Level::Strong => Some((90.0, Detail::Good)),
        Level::Full => Some((150.0, Detail::Good)),
    }
}

/// The places on the roof of each look that is there.
#[derive(Resource, Default)]
pub(crate) struct Roofs(HashMap<Look, Arc<[Top]>>);

impl Roofs {
    pub(crate) fn know(&mut self, look: Look, tops: Vec<Top>) {
        if !tops.is_empty() {
            self.0.insert(look, tops.into());
        }
    }

    pub(crate) fn forget(&mut self, look: Look) {
        self.0.remove(&look);
    }
}

/// One roof on the map.
#[derive(Clone)]
struct Roof {
    tops: Arc<[Top]>,
    place: GlobalTransform,
}

/// The houses of a square whose roofs are there.
type Houses = Vec<(Entity, Look)>;

/// What grows in one square.
struct Garden {
    houses: Houses,
    shown: Option<Entity>,
}

/// The squares around the camera.
#[derive(Resource, Default)]
pub(crate) struct Gardens {
    level: Option<Level>,
    nursery: Option<Arc<RoofNursery>>,
    since_asked: f32,
    squares: HashMap<IVec2, Garden>,
    growing: Option<(IVec2, Houses, Work<Option<Mesh>>)>,
}

/// The plants of a square.
#[derive(Component)]
struct OnRoofs;

fn middle(square: IVec2) -> Vec2 {
    (square.as_vec2() + 0.5) * SQUARE
}

/// How far a square is from a place, in metres.
fn away(square: IVec2, from: Vec2) -> f32 {
    ((middle(square) - from).abs() - SQUARE / 2.0).max(Vec2::ZERO).length()
}

/// The plants of the last map left with it.
fn forget(mut gardens: ResMut<Gardens>) {
    *gardens = Gardens { level: gardens.level, nursery: gardens.nursery.take(), ..default() };
}

/// Lets go of the squares behind the camera, and starts on the nearest one that lacks a roof.
fn plant(
    mut commands: Commands,
    (time, choice): (Res<Time<Real>>, Option<Res<QualityChoice>>),
    (roofs, mut gardens): (Res<Roofs>, ResMut<Gardens>),
    camera: Query<&GlobalTransform, Eye>,
    looks: Query<(Entity, &Look, &GlobalTransform)>,
) {
    let gardens = &mut *gardens;
    let level = quality::now(choice);
    if gardens.level != Some(level) {
        let before = std::mem::take(gardens);
        for entity in before.squares.into_values().filter_map(|it| it.shown) {
            commands.entity(entity).despawn();
        }
        gardens.level = Some(level);
        gardens.nursery = reach(level).map(|(_, detail)| Arc::new(RoofNursery::of(detail)));
    }
    gardens.since_asked += time.delta_secs();
    let (Some((reach, _)), Some(nursery)) = (reach(level), &gardens.nursery) else { return };
    if gardens.growing.is_some() || gardens.since_asked < EVERY {
        return;
    }
    gardens.since_asked = 0.0;
    let Some(eye) = camera.iter().next().map(|it| it.translation().xz()) else { return };
    gardens.squares.retain(|square, garden| {
        let stays = away(*square, eye) < reach + AHEAD + LATER;
        if let Some(entity) = garden.shown.filter(|_| !stays) {
            commands.entity(entity).despawn();
        }
        stays
    });
    let mut there: HashMap<IVec2, Vec<(Entity, Look, Roof)>> = HashMap::new();
    for (entity, look, place) in &looks {
        let square = (place.translation().xz() / SQUARE).floor().as_ivec2();
        let look = look.on(level);
        if has_an_old_roof(look)
            && away(square, eye) < reach + AHEAD
            && let Some(tops) = roofs.0.get(&look)
        {
            let roof = Roof { tops: tops.clone(), place: *place };
            there.entry(square).or_default().push((entity, look, roof));
        }
    }
    let lacks = |square: &IVec2, houses: &[(Entity, Look, Roof)]| {
        gardens.squares.get(square).is_none_or(|garden| {
            let known = garden.houses.iter().copied();
            !known.eq(houses.iter().map(|(entity, look, _)| (*entity, *look)))
        })
    };
    let mut there: Vec<_> = there.into_iter().collect();
    there.iter_mut().for_each(|(_, houses)| houses.sort_by_key(|it| it.0));
    let next = there
        .into_iter()
        .filter(|(square, houses)| lacks(square, houses))
        .min_by(|(one, _), (other, _)| away(*one, eye).total_cmp(&away(*other, eye)));
    let Some((square, houses)) = next else { return };
    let (names, roofs): (Houses, Vec<Roof>) =
        houses.into_iter().map(|(entity, look, roof)| ((entity, look), roof)).unzip();
    let nursery = nursery.clone();
    let work = Work::start(move || grown(&roofs, middle(square), reach, &nursery).mesh());
    gardens.growing = Some((square, names, work));
}

/// The plants on these roofs, seen from the middle of their square.
fn grown(roofs: &[Roof], middle: Vec2, reach: f32, nursery: &RoofNursery) -> RoofPlants {
    let mut plants = RoofPlants::default();
    for Roof { tops, place } in roofs {
        for top in tops.iter() {
            let at = place.transform_point(top.at);
            // The same plants come again when the player does.
            let [x, z] = [at.x, at.z].map(|it| (it * 100.0).round() as i32);
            let seed = u64::from(x.cast_unsigned()) << 32 | u64::from(z.cast_unsigned());
            let mut rng = Rng::with_seed(seed ^ 0x6d05);
            rng.u64(..);
            let aside = Vec2::new(rng.f32() - 0.5, rng.f32() - 0.5) * 0.2;
            let thick = moss::thick(at.xz() + aside);
            if thick < THICK {
                continue;
            }
            let normal = place.rotation() * top.normal;
            // Along the slope of the roof.
            let down = -(normal.x * aside.x + normal.z * aside.y) / normal.y;
            let at = at + Vec3::new(aside.x, down, aside.y);
            let is_deep = thick > 3.0 * THICK;
            let kind = match rng.f32() {
                it if it < 0.016 || (is_deep && it < 0.045) => OnRoof::Fern,
                it if it < 0.049 => OnRoof::Mushrooms,
                it if it < 0.09 => OnRoof::Grass,
                _ => continue,
            };
            let until = if kind == OnRoof::Mushrooms { SMALL * reach } else { reach };
            let foot = at - Vec3::new(middle.x, 0.0, middle.y);
            plants.add(kind, (foot, normal), until, nursery, &mut rng);
        }
    }
    plants
}

/// Hands the plants of a square to the graphics chip, in the place of the ones before.
fn show(
    mut commands: Commands,
    mut gardens: ResMut<Gardens>,
    (paint, mut meshes): (Res<PlantPaint>, ResMut<Assets<Mesh>>),
) {
    let Some((square, houses, work)) = gardens.growing.take_if(|it| it.2.is_ready()) else {
        return;
    };
    let at = middle(square);
    let shown = work.finish().map(|mesh| {
        let plants = (
            Name::new("Plants on roofs"),
            OnRoofs,
            Mesh3d(meshes.add(mesh)),
            MeshMaterial3d(paint.leaves.clone()),
            Transform::from_xyz(at.x, 0.0, at.y),
            // The shader decides for each plant how far it shows.
            VisibilityRange { start_margin: 0.0..0.0, end_margin: 1e6..2e6, use_aabb: false },
            not_mirrored(),
            NotShadowCaster,
        );
        commands.spawn(plants).id()
    });
    let before = gardens.squares.insert(square, Garden { houses, shown });
    if let Some(entity) = before.and_then(|it| it.shown) {
        commands.entity(entity).despawn();
    }
}

#[cfg(test)]
mod tests;
