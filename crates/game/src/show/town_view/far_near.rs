//! Close to the player, the far looks of the houses go. They are plain boxes inside the models, and a detailed
//! model has windows and galleries that lie deeper than the walls of its box: the box would hide them.
//!
//! Each part of the map then shows another mesh, with only what may not be there as a model yet.

use benskin_sim::quality::Level;
use bevy::{light::NotShadowCaster, prelude::*};

use super::{
    Dressed,
    built::BuiltThing,
    far::{FarTown, far_range, middle_of},
    far_groups::{Tallest, shown},
    ranges::fade,
};
use crate::{
    finish::TownPaint,
    mirror::Eye,
    quality::{self, QualityChoice},
    town::{Built, HOUSES_EXIST, Things},
    town_look::Look,
};

/// A part of the map loses its houses when its middle is this near to the player, and has them again from the
/// second distance on, in metres. All of it is then closer than [`HOUSES_EXIST`].
const NEAR: (f32, f32) = (280.0, 300.0);
/// A lower building is gone earlier, in metres: see `Thing::band` in `town.rs`.
const HIGH: f32 = 2.5;

/// Whether the far looks are made with a second mesh on this level. Below it, the plain models show, and their
/// boxes hide nothing.
pub(super) fn is_split(level: Level) -> bool {
    level == Level::Full
}

/// Whether this is a house that stands there as a model wherever its part of the map is near.
pub(super) fn is_a_house(look: Look) -> bool {
    let shows_until = || fade(look.on(Level::Full).reach(Level::Full).middle).start;
    matches!(look, Look::Building(..)) && look.size().y > HIGH && shows_until() >= HOUSES_EXIST
}

/// What a part of the map shows close to the player in the place of its own mesh, and whether it does now.
#[derive(Component)]
pub(super) struct Nearer {
    pub(super) without_houses: Option<Entity>,
    pub(super) is_near: bool,
}

impl Nearer {
    /// Shows this mesh in the place of the whole one, now or later. Without a mesh, only houses stand there.
    pub(super) fn spawn(
        commands: &mut Commands,
        (town, level): (FarTown, Level),
        things: &[BuiltThing],
        mesh: Option<Handle<Mesh>>,
        (paint, is_near): (&TownPaint, bool),
    ) -> Self {
        let others = things.iter().filter(|it| !is_a_house(it.look));
        let without_houses = mesh.map(|mesh| {
            let look = (Mesh3d(mesh), MeshMaterial3d(paint.0.clone()), NotShadowCaster);
            let place = Transform::from_translation(middle_of(town.0));
            let range = far_range(&town, level);
            let name = Name::new("Far town without its houses");
            let tallest = Tallest::of(others);
            commands.spawn((name, town, range, tallest, place, look, shown(is_near))).id()
        });
        Self { without_houses, is_near }
    }

    pub(super) fn despawn(&self, commands: &mut Commands) {
        if let Some(mesh) = self.without_houses {
            commands.entity(mesh).despawn();
        }
    }
}

type NewHouse = (With<Built>, Without<Dressed>);

/// Lets the houses of each part go once all of them are there as models.
pub(super) fn leave_out_the_houses(
    eye: Query<&GlobalTransform, Eye>,
    choice: Option<Res<QualityChoice>>,
    things: Option<Res<Things>>,
    new: Query<(), NewHouse>,
    mut parts: Query<(&FarTown, &mut Nearer, &mut Visibility)>,
    mut others: Query<&mut Visibility, Without<Nearer>>,
) {
    let Some(eye) = eye.iter().next().map(GlobalTransform::translation) else { return };
    let is_split = is_split(quality::now(choice));
    let are_there = things.is_some_and(|it| it.complete.is_some()) && new.is_empty();
    for (town, mut part, mut whole) in &mut parts {
        // The road out of the centre is too long to be near.
        let away = town.0.map_or(f32::INFINITY, |_| middle_of(town.0).xz().distance(eye.xz()));
        let is_near =
            is_split && if part.is_near { away < NEAR.1 } else { away < NEAR.0 && are_there };
        if is_near || part.is_near {
            // While it is not near, its group says whether it shows.
            whole.set_if_neq(shown(!is_near));
        }
        if part.is_near != is_near {
            part.is_near = is_near;
            if let Some(mut mesh) = part.without_houses.and_then(|it| others.get_mut(it).ok()) {
                *mesh = shown(is_near);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use benskin_sim::{
        map::{BuildingKind, Map},
        quality::{Platform, Quality},
        region::Region,
    };
    use bevy::ecs::system::RunSystemOnce;

    use super::*;
    use crate::street;

    #[test]
    fn what_goes_near_the_player_exists_there_and_shows_its_model() {
        let mut count = 0;
        for region in Region::ALL {
            for it in Map::of(region, street::SEED).buildings() {
                let look = Look::of(it.kind, it.variant);
                if is_a_house(look) {
                    count += 1;
                    assert!(
                        it.height >= 2.0,
                        "{look:?} is gone before its part of the map is near"
                    );
                }
            }
        }
        assert!(count > 1_000, "{count} houses");
        assert!(is_a_house(Look::Building(BuildingKind::Mosque, 0)));
        assert!(is_a_house(Look::Building(BuildingKind::TallBuilding, 0)));
        // The corner of a part of the map is farther away than its middle.
        assert!(NEAR.1 + super::super::near::HALF_A_REGION < HOUSES_EXIST);
    }

    /// Whether the whole part shows, and whether what is no house does.
    fn shows(world: &mut World, part: Entity, others: Entity) -> [bool; 2] {
        world.run_system_once(leave_out_the_houses).unwrap();
        [part, others].map(|it| *world.get::<Visibility>(it).unwrap() != Visibility::Hidden)
    }

    #[test]
    fn a_part_loses_its_houses_near_the_player_once_their_models_are_there() {
        let mut world = World::new();
        world.insert_resource(QualityChoice { tier: Quality::High, platform: Platform::Computer });
        world.init_resource::<Things>();
        let at = |x| GlobalTransform::from_xyz(x, 4.0, 0.0);
        let camera = world.spawn((Camera3d::default(), at(100.0))).id();
        let others = world.spawn(Visibility::Hidden).id();
        let nearer = Nearer { without_houses: Some(others), is_near: false };
        let part = world.spawn((FarTown(Some((0, 0))), nearer, Visibility::default())).id();
        assert_eq!(shows(&mut world, part, others), [true, false], "nothing exists yet");
        world.resource_mut::<Things>().complete = Some((Vec2::ZERO, false));
        let house = world.spawn(Built(BuildingKind::House)).id();
        assert_eq!(shows(&mut world, part, others), [true, false], "a house has no model yet");
        world.entity_mut(house).insert(Dressed);
        assert_eq!(shows(&mut world, part, others), [false, true]);
        // A new house far ahead changes nothing here.
        world.spawn(Built(BuildingKind::House));
        world.entity_mut(camera).insert(at(290.0));
        assert_eq!(shows(&mut world, part, others), [false, true]);
        world.entity_mut(camera).insert(at(310.0));
        assert_eq!(shows(&mut world, part, others), [true, false]);
        world.entity_mut(camera).insert(at(100.0));
        world.entity_mut(house).insert(Dressed);
        world.resource_mut::<QualityChoice>().tier = Quality::Medium;
        assert_eq!(shows(&mut world, part, others), [true, false], "plain models hide the boxes");
    }
}
