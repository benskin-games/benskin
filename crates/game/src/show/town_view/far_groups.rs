//! Joins the far looks of neighbouring parts of the town on a computer. There, the town shows so far
//! away that its parts alone would take many draw calls. A phone shows a few near parts only, and
//! leaves out each one that is behind the player. Near the player, a computer does the same.

use std::{collections::BTreeMap, sync::Arc};

use bevy::{ecs::system::SystemParam, light::NotShadowCaster, prelude::*};

use super::{
    built::BuiltThing,
    far::{FarTown, REGION, Region, far_range, middle_of},
    far_near::Nearer,
};
use crate::{
    finish::TownPaint,
    measured::measured,
    mirror::{Eye, only_mirrored},
    mirror_copies::{Mirrored, WaterCopy},
    quality::{self, QualityChoice},
    soup::Soup,
};

/// So many parts of the map, along each side, share one mesh.
const SIDE: i32 = 2;
/// A group shows as one mesh from this far on, in metres, and until it is this near. All of it shows
/// there without any fading, so nobody sees the change.
const JOINED: (f32, f32) = (300.0, 270.0);

/// From this height, a thing in a group is large enough for the water and for the mirrors of the bike, in
/// metres. A lower one is too small in them from [`JOINED`] on: see `mirror::SMALLEST`.
const TALL: f32 = 9.5;

/// The mesh of one part before anything in it broke.
#[derive(Component)]
pub(super) struct Whole(pub(super) Arc<Mesh>);

/// The height of the tallest thing in the mesh of a part, such as a house or a ship, in metres. The part
/// itself is higher on a slope. Poles and lamps are in no such mesh, so they never count.
#[derive(Component, Debug, Clone, Copy, PartialEq)]
pub(crate) struct Tallest(pub(crate) f32);

impl Tallest {
    pub(super) fn of<'a>(things: impl IntoIterator<Item = &'a BuiltThing>) -> Self {
        Self(things.into_iter().map(height).fold(0.0, f32::max))
    }
}

fn height(thing: &BuiltThing) -> f32 {
    thing.look.size().y * thing.place.scale.y
}

pub(super) fn is_tall(thing: &BuiltThing) -> bool {
    height(thing) > TALL
}

/// The tall things of a part in a mesh of their own. The water shows only these of a group, or one tower
/// would bring hundreds of low houses with it.
#[derive(Component, Default)]
pub(super) struct Tall(Option<Mesh>);

impl Tall {
    pub(super) fn of(things: &Soup) -> Self {
        Self((things.len() > 0).then(|| things.mesh_with_faces()))
    }
}

/// These parts of the town together, in one mesh.
#[derive(Component)]
pub(crate) struct Together(Vec<Entity>);

/// The shapes of the town as one sees them from afar, for whoever needs the outline of its houses.
#[derive(SystemParam)]
pub(crate) struct FarShapes<'w, 's>(Query<'w, 's, (&'static FarTown, &'static Whole)>);

impl FarShapes<'_, '_> {
    /// The parts that reach into the square of this half width around `middle`, each with its place.
    pub(crate) fn near(&self, middle: Vec2, half: f32) -> impl Iterator<Item = (Vec3, &Arc<Mesh>)> {
        let is_near = move |at: Vec3| (at.xz() - middle).abs().max_element() < half + REGION;
        self.0
            .iter()
            .map(|(town, whole)| (town.0, middle_of(town.0), whole))
            .filter(move |(region, at, _)| region.is_none() || is_near(*at))
            .map(|(_, at, whole)| (at, &whole.0))
    }
}

type Parts<'w, 's> = Query<
    'w,
    's,
    (Entity, &'static FarTown, &'static Whole, &'static mut Visibility),
    Without<Together>,
>;

/// Which group a part belongs to. The road out of the centre stays alone.
fn group(region: Region) -> Option<(i32, i32)> {
    region.map(|(x, z)| (x.div_euclid(SIDE), z.div_euclid(SIDE)))
}

/// Makes the groups again whose parts are new. The old mesh of a part has gone in the same frame, so
/// nothing shows twice and nothing is missing.
pub(super) fn join_the_parts(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    (paint, choice): (Res<TownPaint>, Option<Res<QualityChoice>>),
    mut parts: Parts,
    shown: Query<(Entity, &Together)>,
    heights: Query<&Tallest>,
    tall: Query<(&FarTown, &Tall)>,
) {
    let level = quality::now(choice);
    let mut groups: BTreeMap<(i32, i32), Vec<Entity>> = BTreeMap::new();
    if !level.is_light() {
        for (part, town, ..) in &parts {
            if let Some(group) = group(town.0) {
                groups.entry(group).or_default().push(part);
            }
        }
    }
    groups.values_mut().for_each(|parts| parts.sort_unstable());
    groups.retain(|_, parts| parts.len() > 1);
    for (old, Together(these)) in &shown {
        let stays = groups.iter().find(|(_, parts)| *parts == these).map(|(group, _)| *group);
        if let Some(group) = stays {
            groups.remove(&group);
        } else {
            commands.entity(old).despawn();
            for &part in these {
                show(&mut parts, part, true);
            }
        }
    }
    for (_, these) in groups {
        let of = |part: &Entity| Some((parts.get(*part).ok()?.1.0, &parts.get(*part).ok()?.2.0));
        let whole: Vec<(Region, &Arc<Mesh>)> = these.iter().filter_map(of).collect();
        let middle =
            whole.iter().map(|(region, _)| middle_of(*region)).sum::<Vec3>() / whole.len() as f32;
        let joined = in_one(whole.iter().map(|(region, mesh)| (*region, &***mesh)), middle);
        let (Some(joined), Some((region, _))) = (joined, whole.first()) else { continue };
        let tall = tall.iter_many(&these).flatten();
        let tall = in_one(tall.filter_map(|(town, tall)| Some((town.0, tall.0.as_ref()?))), middle);
        let town = FarTown(*region);
        let tallest = heights.iter_many(&these).flatten().map(|it| it.0).fold(0.0, f32::max);
        let range = far_range(&town, level);
        let mut group = commands.spawn((
            Name::new("Far town together"),
            range.clone(),
            (town, Tallest(tallest), Together(these)),
            Transform::from_translation(middle),
            Mesh3d(meshes.add(joined)),
            MeshMaterial3d(paint.0.clone()),
            NotShadowCaster,
            Visibility::Hidden,
        ));
        if let Some(tall) = tall {
            let look = (Mesh3d(meshes.add(tall)), MeshMaterial3d(paint.0.clone()), NotShadowCaster);
            let copy = (Name::new("Tall houses in the water"), WaterCopy, only_mirrored());
            let copy = group.commands().spawn((copy, range, Tallest(tallest), look)).id();
            group.add_child(copy).insert(Mirrored(Some(copy)));
        }
    }
}

/// These meshes in one, around this middle.
fn in_one<'a>(parts: impl Iterator<Item = (Region, &'a Mesh)>, middle: Vec3) -> Option<Mesh> {
    let moved = parts.map(|(region, mesh)| mesh.clone().translated_by(middle_of(region) - middle));
    let joined = moved.reduce(|mut all, mesh| {
        // All of them have the same attributes, so this cannot fail.
        let _ = all.merge(&mesh);
        all
    });
    joined.map(measured)
}

fn show(parts: &mut Parts, part: Entity, is_shown: bool) {
    if let Ok((.., mut visibility)) = parts.get_mut(part) {
        visibility.set_if_neq(shown(is_shown));
    }
}

pub(super) fn shown(is_shown: bool) -> Visibility {
    if is_shown { Visibility::Inherited } else { Visibility::Hidden }
}

/// Shows each group as one mesh, or as its parts when it is near. A part whose houses are there as models shows
/// another mesh.
pub(super) fn show_the_far_groups(
    eye: Query<&GlobalTransform, Eye>,
    mut groups: Query<(&Together, &Transform, &mut Visibility)>,
    mut parts: Parts,
    nearer: Query<(Entity, &Nearer)>,
) {
    let Some(eye) = eye.iter().next().map(GlobalTransform::translation) else { return };
    let is_near = |part: Entity| nearer.get(part).is_ok_and(|(_, it)| it.is_near);
    for (Together(these), middle, mut visibility) in &mut groups {
        let is_joined = *visibility != Visibility::Hidden;
        let from = if is_joined { JOINED.1 } else { JOINED.0 };
        let has_a_near_one = these.iter().any(|&part| is_near(part));
        let is_joined = !has_a_near_one && middle.translation.distance(eye) > from;
        visibility.set_if_neq(shown(is_joined));
        for &part in these {
            show(&mut parts, part, !is_joined && !is_near(part));
        }
    }
}

#[cfg(test)]
mod tests {
    use benskin_sim::{
        map::BuildingKind,
        quality::{Platform, Quality},
    };
    use bevy::ecs::system::RunSystemOnce;

    use super::*;
    use crate::town_look::Look;

    #[test]
    fn the_tallest_house_counts_and_not_the_slope_under_it() {
        let house = Look::Building(BuildingKind::House, 0);
        let on_the_slope = |height: f32| BuiltThing {
            look: house,
            place: Transform::from_xyz(0.0, height, 0.0).with_scale(Vec3::splat(1.5)),
            region: Some((0, 0)),
            coat: None,
        };
        let tallest = Tallest::of(&[on_the_slope(0.0), on_the_slope(40.0)]);
        assert_eq!(tallest, Tallest(house.size().y * 1.5));
        assert_eq!(Tallest::of(&[]), Tallest(0.0));
    }

    /// The number of triangles on the screen, and of meshes that show them.
    fn counts(world: &mut World) -> (usize, usize) {
        world.run_system_once(join_the_parts).unwrap();
        world.run_system_once(show_the_far_groups).unwrap();
        let mut all = world.query_filtered::<(&Mesh3d, &Visibility), With<FarTown>>();
        let meshes = world.resource::<Assets<Mesh>>();
        let shown = all.iter(world).filter(|(_, it)| **it != Visibility::Hidden);
        let counts = shown.map(|(mesh, _)| meshes.get(&mesh.0).unwrap().indices().unwrap().len());
        counts.fold((0, 0), |(all, meshes), it| (all + it / 3, meshes + 1))
    }

    fn part(world: &mut World, region: Region) -> Entity {
        let mesh = Mesh::from(Cuboid::from_length(5.0));
        let shown = Mesh3d(world.resource_mut::<Assets<Mesh>>().add(mesh.clone()));
        let place = Transform::from_translation(middle_of(region));
        world
            .spawn((FarTown(region), Whole(Arc::new(mesh)), shown, place, Visibility::default()))
            .id()
    }

    #[test]
    fn neighbours_share_a_mesh_on_a_computer_and_all_shows_once() {
        let mut world = World::new();
        world.init_resource::<Assets<Mesh>>();
        world.insert_resource(TownPaint(Handle::default()));
        let computer = QualityChoice { tier: Quality::Low, platform: Platform::Computer };
        world.insert_resource(computer);
        let far = GlobalTransform::from_xyz(900.0, 4.0, 0.0);
        let camera = world.spawn((Camera3d::default(), far)).id();
        let parts =
            [Some((0, 0)), Some((1, 1)), Some((-1, 0)), None].map(|it| part(&mut world, it));
        assert_eq!(counts(&mut world), (4 * 12, 3));
        // Near the player, each part can stay out of the picture alone.
        let near = GlobalTransform::from_xyz(65.0, 4.0, 65.0);
        world.entity_mut(camera).insert(near);
        assert_eq!(counts(&mut world), (4 * 12, 4));
        world.entity_mut(camera).insert(far);
        // A part that is made again.
        world.despawn(parts[0]);
        part(&mut world, Some((0, 0)));
        assert_eq!(counts(&mut world), (4 * 12, 3));
        // Its neighbour goes, so it shows itself again.
        world.despawn(parts[1]);
        assert_eq!(counts(&mut world), (3 * 12, 3));
        part(&mut world, Some((1, 1)));
        world.run_system_once(join_the_parts).unwrap();
        world.resource_mut::<QualityChoice>().platform = Platform::Phone;
        assert_eq!(counts(&mut world), (4 * 12, 4));
    }

    #[test]
    fn the_water_shows_only_the_tall_houses_of_a_group() {
        let mut world = World::new();
        world.init_resource::<Assets<Mesh>>();
        world.insert_resource(TownPaint(Handle::default()));
        let computer = QualityChoice { tier: Quality::Low, platform: Platform::Computer };
        world.insert_resource(computer);
        let [low, high] = [Some((0, 0)), Some((1, 0))].map(|it| part(&mut world, it));
        let tower = Mesh::from(Cuboid::new(9.0, 58.0, 9.0));
        world.entity_mut(low).insert((Tallest(5.0), Tall::default()));
        world.entity_mut(high).insert((Tallest(58.0), Tall(Some(tower))));
        world.run_system_once(join_the_parts).unwrap();
        let mut groups = world.query_filtered::<(&Mesh3d, &Mirrored), With<Together>>();
        let (all, copy) = groups.single(&world).unwrap();
        let copy = copy.0.unwrap();
        let triangles = |mesh: &Mesh3d| {
            let mesh = world.resource::<Assets<Mesh>>().get(&mesh.0).unwrap();
            mesh.indices().unwrap().len() / 3
        };
        assert_eq!((triangles(all), triangles(world.get(copy).unwrap())), (2 * 12, 12));
        assert_eq!(world.get(copy), Some(&Tallest(58.0)));
        assert_eq!(world.get(copy), Some(&only_mirrored()));
    }

    #[test]
    fn a_shade_asks_only_for_the_houses_near_it() {
        let mut world = World::new();
        for region in [None, Some((0, 0)), Some((3, 0)), Some((20, 0))] {
            world.spawn((FarTown(region), Whole(Arc::new(Cuboid::default().mesh().build()))));
        }
        let count = |shapes: FarShapes| shapes.near(Vec2::ZERO, 300.0).count();
        // The road out of the centre is always near.
        assert_eq!(world.run_system_once(count).unwrap(), 3);
    }
}
