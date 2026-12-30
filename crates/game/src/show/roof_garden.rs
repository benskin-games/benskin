//! Ferns, mushrooms and grass on the old roofs that have moss. `moss.wesl` paints the moss, and the
//! plants grow where it is thick.
//!
//! All plants on the roofs of one square of the map are one mesh, or each house would cost a draw call.
//! Another thread makes it long before the camera is close enough to see it.

use std::{
    collections::{HashMap, HashSet},
    sync::Arc,
};

use benskin_sim::{map::BuildingKind, quality::Level};
use bevy::{
    camera::visibility::VisibilityRange, light::NotShadowCaster, prelude::*, shape::Aabb3d,
};
use fastrand::Rng;

use crate::{
    flora::{Detail, Net, OnRoof, PlantPaint, RoofNursery, RoofPlants, Span},
    ground::Town,
    measured::measured,
    mirror::{Eye, not_mirrored},
    quality::{self, QualityChoice},
    soup::Top,
    town_look::Look,
    travel::{Journey, MapStage, OnEachMap, Over, RidesOver, rides_over},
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
/// So long after a ride over a gate, all houses of the next map are there, in seconds.
const SETTLED: f32 = 15.0;
/// Plants grow where the moss is so far over the place where it begins.
const THICK: f32 = 0.06;
/// The camera moves on after a square was looked at, by less than this until the picture is drawn, in metres.
const BESIDE_THE_EYE: f32 = 3.0;
/// Mushrooms show up to this share of the distance of the ferns.
const SMALL: f32 = 0.45;

pub(crate) fn add_to(app: &mut App) {
    app.init_resource::<Roofs>()
        .init_resource::<Gardens>()
        .on_each_map(MapStage::Now, || forget)
        .add_systems(RidesOver, keep)
        .add_systems(Update, (plant, show, leave_out).chain());
}

/// Whether moss may grow on this look. Nobody cleans the roof of a home, a shop or a shed. A statue, a
/// machine, a tower of glass and the parasols before a bar have no such roof.
pub(crate) fn has_an_old_roof(look: Look) -> bool {
    use BuildingKind as Kind;
    let Look::Building(kind, _) = look.plain() else { return false };
    // The moss of a detailed model comes from the roof of the plain one. One with a picture gives none.
    if look != look.plain() && look.plain().is_textured() {
        return false;
    }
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

/// A house, by its look and its place in the country, in metres: the same one on both maps of a gate.
type House = (IVec2, Look);

/// One roof, on the metres of the country.
#[derive(Clone)]
struct Roof {
    house: IVec2,
    tops: Arc<[Top]>,
    /// Seen from the middle of its square.
    place: GlobalTransform,
}

/// The houses of a square whose roofs are there.
type Houses = Vec<House>;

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
    /// How long the player has been on this map, in seconds.
    since_here: f32,
    squares: HashMap<IVec2, Garden>,
    growing: Option<(IVec2, Houses, Work<Option<Mesh>>)>,
}

/// The plants of a square, in the box around them as its mesh has it, and how far away the last of them goes.
#[derive(Component)]
struct OnRoofs {
    around: Aabb3d,
    until: f32,
}

impl OnRoofs {
    /// Whether the shader could still show one of them to a camera here, on the metres of the mesh.
    fn may_show(&self, eye: Vec3) -> bool {
        let nearest = self.around.closest_point(eye);
        Vec3::from(nearest).xz().distance(eye.xz()) < self.until + BESIDE_THE_EYE
    }
}

fn middle(square: IVec2) -> Vec2 {
    (square.as_vec2() + 0.5) * SQUARE
}

/// How far a square is from a place, in metres.
fn away(square: IVec2, from: Vec2) -> f32 {
    ((middle(square) - from).abs() - SQUARE / 2.0).max(Vec2::ZERO).length()
}

/// A place of the map as the mesh of a square has it, on the metres of the country.
fn in_the_square(net: Net, square: IVec2, place: &GlobalTransform) -> GlobalTransform {
    let onto_the_map = net.place(middle(square)).compute_affine();
    GlobalTransform::from(onto_the_map.inverse() * place.affine())
}

/// The plants of the last map left with it. After a ride over a gate they stay, for the same houses stand
/// on both maps.
fn forget(mut gardens: ResMut<Gardens>, journey: Option<Res<Journey>>) {
    gardens.since_here = 0.0;
    if rides_over(journey) {
        return;
    }
    *gardens = Gardens { level: gardens.level, nursery: gardens.nursery.take(), ..default() };
}

fn keep(over: Res<Over>, gardens: Res<Gardens>) {
    gardens.squares.values().filter_map(|it| it.shown).for_each(|it| over.keep(it));
}

/// Lets go of the squares behind the camera, and starts on the nearest one that lacks a roof.
fn plant(
    mut commands: Commands,
    (time, choice): (Res<Time<Real>>, Option<Res<QualityChoice>>),
    (roofs, town, mut gardens): (Res<Roofs>, Option<Res<Town>>, ResMut<Gardens>),
    camera: Query<&GlobalTransform, Eye>,
    looks: Query<(&Look, &GlobalTransform)>,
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
    gardens.since_here += time.delta_secs();
    let (Some((reach, _)), Some(nursery)) = (reach(level), &gardens.nursery) else { return };
    if gardens.growing.is_some() || gardens.since_asked < EVERY {
        return;
    }
    gardens.since_asked = 0.0;
    let Some(net) = town.map(|town| Net::over(town.0.region)) else { return };
    let Some(eye) = camera.iter().next().map(|it| net.out(it.translation().xz())) else { return };
    let mut standing: HashSet<House> = HashSet::new();
    let mut there: HashMap<IVec2, Vec<(House, Roof)>> = HashMap::new();
    for (look, place) in &looks {
        let look = look.on(level);
        if !has_an_old_roof(look) {
            continue;
        }
        let at = net.out(place.translation().xz());
        let square = (at / SQUARE).floor().as_ivec2();
        if away(square, eye) > reach + AHEAD + LATER {
            continue;
        }
        let house = (at.round().as_ivec2(), look);
        standing.insert(house);
        if away(square, eye) < reach + AHEAD
            && let Some(tops) = roofs.0.get(&look)
        {
            let place = in_the_square(net, square, place);
            let roof = Roof { house: house.0, tops: tops.clone(), place };
            there.entry(square).or_default().push((house, roof));
        }
    }
    let is_settled = gardens.since_here > SETTLED;
    let has_lost_one =
        |garden: &Garden| is_settled && garden.houses.iter().any(|house| !standing.contains(house));
    gardens.squares.retain(|square, garden| {
        // A square that lost a house grows again, if it has another one.
        let is_empty = has_lost_one(garden) && !there.contains_key(square);
        let stays = away(*square, eye) < reach + AHEAD + LATER && !is_empty;
        if let Some(entity) = garden.shown.filter(|_| !stays) {
            commands.entity(entity).despawn();
        }
        stays
    });
    let lacks = |square: &IVec2, houses: &[(House, Roof)]| {
        gardens.squares.get(square).is_none_or(|garden| {
            has_lost_one(garden) || houses.iter().any(|(it, _)| !garden.houses.contains(it))
        })
    };
    let next = there
        .into_iter()
        .filter(|(square, houses)| lacks(square, houses))
        .min_by(|(one, _), (other, _)| away(*one, eye).total_cmp(&away(*other, eye)));
    let Some((square, houses)) = next else { return };
    let (names, roofs): (Houses, Vec<Roof>) = houses.into_iter().unzip();
    let nursery = nursery.clone();
    let work =
        Work::start(move || grown(&roofs, middle(square), reach, &nursery).mesh().map(measured));
    gardens.growing = Some((square, names, work));
}

/// The plants on these roofs, seen from the middle of their square.
fn grown(roofs: &[Roof], middle: Vec2, reach: f32, nursery: &RoofNursery) -> RoofPlants {
    let mut plants = RoofPlants::default();
    for Roof { house, tops, place } in roofs {
        // Far from the seed of the next house, or both would have the same plants.
        let [x, z] = house.to_array().map(|it| u64::from(it.cast_unsigned()));
        let of_house = Rng::with_seed(x << 32 | z).u64(..);
        for (number, top) in tops.iter().enumerate() {
            let at = place.transform_point(top.at);
            // The same plants come again when the player does.
            let mut rng = Rng::with_seed(of_house ^ number as u64);
            rng.u64(..);
            let aside = Vec2::new(rng.f32() - 0.5, rng.f32() - 0.5) * 0.2;
            let thick = moss::thick(middle + at.xz() + aside);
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
            plants.add(kind, (at, normal), until, nursery, &mut rng);
        }
    }
    plants
}

/// Hands the plants of a square to the graphics chip, in the place of the ones before.
fn show(
    mut commands: Commands,
    mut gardens: ResMut<Gardens>,
    (paint, town, mut meshes): (Res<PlantPaint>, Res<Town>, ResMut<Assets<Mesh>>),
) {
    let Some((square, houses, work)) = gardens.growing.take_if(|it| it.2.is_ready()) else {
        return;
    };
    let until = gardens.level.and_then(reach).map_or(0.0, |(reach, _)| Span::new(0.0, reach).end());
    let shown = work.finish().and_then(|mesh| {
        let plants = (
            Name::new("Plants on roofs"),
            OnRoofs { around: mesh.final_aabb?, until },
            Mesh3d(meshes.add(mesh)),
            MeshMaterial3d(paint.leaves.clone()),
            Net::over(town.0.region).place(middle(square)),
            // The shader decides for each plant how far it shows.
            VisibilityRange { start_margin: 0.0..0.0, end_margin: 1e6..2e6, use_aabb: false },
            not_mirrored(),
            NotShadowCaster,
        );
        Some(commands.spawn(plants).id())
    });
    let before = gardens.squares.insert(square, Garden { houses, shown });
    if let Some(entity) = before.and_then(|it| it.shown) {
        commands.entity(entity).despawn();
    }
}

/// The shader hides each plant that is far away. Where all of a square are, the graphics chip need not work
/// out their corners at all.
fn leave_out(
    eyes: Query<&GlobalTransform, Eye>,
    mut squares: Query<(&OnRoofs, &GlobalTransform, &mut Visibility)>,
) {
    let Some(eye) = eyes.iter().next() else { return };
    for (plants, place, mut visibility) in &mut squares {
        let eye = place.affine().inverse().transform_point3(eye.translation());
        let right = if plants.may_show(eye) { Visibility::Inherited } else { Visibility::Hidden };
        visibility.set_if_neq(right);
    }
}

#[cfg(test)]
mod tests;
