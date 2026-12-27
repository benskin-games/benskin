//! The models of the bridges.

use bevy::{ecs::system::SystemParam, prelude::*};

use crate::{
    ground::Span,
    town_look::{BridgeLook, Look},
};

/// Gives each bridge its model. The bridge itself keeps its size, so its model is a child.
pub(super) fn build(mut commands: Commands, bridges: Query<(Entity, &Span), Added<Span>>) {
    for (entity, Span(bridge, _)) in &bridges {
        let look = BridgeLook::of(bridge);
        let place = Transform::from_scale(look.stretched(bridge));
        commands.entity(entity).insert_if_new(Visibility::default()).with_child((
            Look::Bridge(look),
            place,
            Visibility::default(),
        ));
    }
}

/// Finds the bridge that a model belongs to.
#[derive(SystemParam)]
pub(super) struct Wholes<'w, 's> {
    parents: Query<'w, 's, &'static ChildOf>,
    bridges: Query<'w, 's, &'static Transform, With<Span>>,
}

impl Wholes<'_, '_> {
    /// Where the bridge of this model stands on the map. Nothing for everything else, which says so
    /// itself.
    pub(super) fn place_of(&self, model: Entity) -> Option<Vec3> {
        let bridge = self.parents.get(model).ok()?.parent();
        self.bridges.get(bridge).ok().map(|it| it.translation)
    }
}

#[cfg(test)]
mod tests {
    use bevy::ecs::system::RunSystemOnce;

    use super::*;
    use crate::street;

    #[test]
    fn the_model_of_a_bridge_stands_where_the_bridge_does() {
        let bridge = street::map().waters.bridges[0];
        let mut world = World::new();
        let span = Span(bridge, street::relief().deck(&bridge));
        let place = span.place();
        world.spawn((span, place));
        world.run_system_once(build).unwrap();
        let model = world.query_filtered::<Entity, With<Look>>().single(&world).unwrap();
        let found = world.run_system_once(move |wholes: Wholes| wholes.place_of(model)).unwrap();
        assert_eq!(found, Some(place.translation));
        assert!(place.translation.xz().length() > 100.0, "far from the origin of the map");
    }
}
