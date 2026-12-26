//! The water shows the bikes of the other riders with fewer triangles, on the level with simple copies.
//! It is the bike that the game shows from far: one piece with its wheels.

use bevy::{light::NotShadowCaster, prelude::*};

use super::{Ridden, Wheel, bikes::Bikes};
use crate::{
    mirror::{Mirror, only_mirrored},
    mirror_copies::{Mirrored, WaterCopy},
};

/// Gives each bike its copy.
pub(super) fn show(
    mut commands: Commands,
    mirror: Option<Res<Mirror>>,
    bikes: Res<Bikes>,
    ridden: Query<(Entity, &Ridden, &Children), Without<Mirrored>>,
    wheels: Query<(), With<Wheel>>,
) {
    if !mirror.is_some_and(|it| it.is_on && it.shows_copies) {
        return;
    }
    for (bike, paint, parts) in &ridden {
        let Some([_, simple]) = bikes.looks.get(&paint.0) else { continue };
        let copy = commands.spawn((
            Name::new("Copy in the water"),
            WaterCopy,
            only_mirrored(),
            Mesh3d(simple.clone()),
            MeshMaterial3d(bikes.painted.clone()),
            NotShadowCaster,
            ChildOf(bike),
        ));
        let mirrored = Mirrored(Some(copy.id()));
        commands.entity(bike).insert(mirrored);
        // The copy has wheels of its own.
        for wheel in parts.iter().filter(|&it| wheels.contains(it)) {
            commands.entity(wheel).insert(mirrored);
        }
    }
}

#[cfg(test)]
mod tests {
    use bevy::ecs::system::RunSystemOnce;

    use super::*;
    use crate::rider_models::bikes::STOLEN;

    #[test]
    fn a_bike_and_its_wheels_share_one_simple_copy_in_the_water() {
        let mut world = World::new();
        world.insert_resource(Mirror { is_on: true, shows_copies: true, ..default() });
        let mut meshes = Assets::<Mesh>::default();
        let [whole, simple] = [2.0, 1.0].map(|size| meshes.add(Cuboid::from_length(size)));
        world.insert_resource(Bikes::with_one_look(STOLEN, [whole, simple.clone()]));
        let bike = world.spawn(Ridden(STOLEN)).id();
        let wheel = world.spawn((Wheel, ChildOf(bike))).id();
        let lamp = world.spawn(ChildOf(bike)).id();
        world.run_system_once(show).unwrap();
        let copy = world.get::<Mirrored>(bike).unwrap().0.unwrap();
        assert_eq!(world.get::<Mesh3d>(copy).unwrap().0, simple);
        assert_eq!(world.get::<Mirrored>(wheel), Some(&Mirrored(Some(copy))));
        assert_eq!(world.get::<Mirrored>(lamp), None);
    }
}
