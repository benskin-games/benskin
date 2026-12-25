//! Joins the far looks of neighbouring parts of the town on a computer. There, the town shows so far
//! away that its parts alone would take many draw calls. A phone shows a few near parts only, and
//! leaves out each one that is behind the player.

use std::{collections::BTreeMap, sync::Arc};

use bevy::{light::NotShadowCaster, prelude::*};

use super::far::{FarTown, Region, far_range, middle_of};
use crate::{
    finish::TownPaint,
    quality::{self, QualityChoice},
};

/// So many parts of the map, along each side, share one mesh.
const SIDE: i32 = 2;

/// The mesh of one part before anything in it broke.
#[derive(Component)]
pub(super) struct Whole(pub(super) Arc<Mesh>);

/// These parts of the town together, in one mesh.
#[derive(Component)]
pub(super) struct Together(Vec<Entity>);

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
    let mut changed = false;
    for (old, Together(these)) in &shown {
        let stays = groups.iter().find(|(_, parts)| *parts == these).map(|(group, _)| *group);
        if let Some(group) = stays {
            groups.remove(&group);
        } else {
            commands.entity(old).despawn();
            changed = true;
            for &part in these {
                if let Ok((.., mut visibility)) = parts.get_mut(part) {
                    *visibility = Visibility::Inherited;
                }
            }
        }
    }
    if groups.is_empty() && !changed {
        return;
    }
    for (_, these) in groups {
        let of = |part: &Entity| Some((parts.get(*part).ok()?.1.0, &parts.get(*part).ok()?.2.0));
        let whole: Vec<(Region, &Arc<Mesh>)> = these.iter().filter_map(of).collect();
        let middle =
            whole.iter().map(|(region, _)| middle_of(*region)).sum::<Vec3>() / whole.len() as f32;
        let moved = whole
            .iter()
            .map(|(region, mesh)| Mesh::clone(mesh).translated_by(middle_of(*region) - middle));
        let joined = moved.reduce(|mut all, mesh| {
            // All of them have the same attributes, so this cannot fail.
            let _ = all.merge(&mesh);
            all
        });
        let (Some(joined), Some((region, _))) = (joined, whole.first()) else { continue };
        let town = FarTown(*region);
        for part in &these {
            if let Ok((.., mut visibility)) = parts.get_mut(*part) {
                *visibility = Visibility::Hidden;
            }
        }
        commands.spawn((
            Name::new("Far town together"),
            far_range(&town, level),
            (town, Together(these)),
            Transform::from_translation(middle),
            Mesh3d(meshes.add(joined)),
            MeshMaterial3d(paint.0.clone()),
            NotShadowCaster,
        ));
    }
}

#[cfg(test)]
mod tests {
    use benskin_sim::quality::{Platform, Quality};
    use bevy::ecs::system::RunSystemOnce;

    use super::*;

    /// The number of triangles on the screen, and of meshes that show them.
    fn shown(world: &mut World) -> (usize, usize) {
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
        let parts =
            [Some((0, 0)), Some((1, 1)), Some((-1, 0)), None].map(|it| part(&mut world, it));
        world.run_system_once(join_the_parts).unwrap();
        assert_eq!(shown(&mut world), (4 * 12, 3));
        // A part that is made again.
        world.despawn(parts[0]);
        part(&mut world, Some((0, 0)));
        world.run_system_once(join_the_parts).unwrap();
        assert_eq!(shown(&mut world), (4 * 12, 3));
        // Its neighbour goes, so it shows itself again.
        world.despawn(parts[1]);
        world.run_system_once(join_the_parts).unwrap();
        assert_eq!(shown(&mut world), (3 * 12, 3));
        part(&mut world, Some((1, 1)));
        world.run_system_once(join_the_parts).unwrap();
        world.resource_mut::<QualityChoice>().platform = Platform::Phone;
        world.run_system_once(join_the_parts).unwrap();
        assert_eq!(shown(&mut world), (4 * 12, 4));
    }
}
