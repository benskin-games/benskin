//! The parts of the next map that take long to make. Another thread makes them while the player rides
//! to the gate, so that the change of map itself fits into a frame.
//!
//! A part depends on nothing but its map and the shape of its ground. Whoever builds something from it
//! asks [`ThisMap`], which makes the part on the spot when nobody made it before, as at the start.

use std::{
    any::{Any, TypeId},
    collections::HashMap,
    sync::{Mutex, PoisonError},
};

use benskin_sim::{theft::place::Places, townsfolk::Haunts};
use bevy::{ecs::system::SystemParam, prelude::*};

use crate::{
    ground::{Shape, Town},
    street,
};

/// Something that takes long to make from a map.
pub(crate) trait OfAMap: Send + 'static {
    /// This part of the map.
    fn of(town: &Town, shape: &Shape) -> Self;
}

// A rule makes these from the map alone.
impl OfAMap for Haunts {
    fn of(town: &Town, _: &Shape) -> Self {
        Self::of(town.0.shown())
    }
}

impl OfAMap for Places {
    fn of(town: &Town, _: &Shape) -> Self {
        Self::of(&town.0)
    }
}

type AnyPart = Box<dyn Any + Send>;
type Make = fn(&Town, &Shape) -> AnyPart;

/// Every kind of part that another thread makes.
#[derive(Resource, Default, Clone)]
pub(super) struct Kinds(Vec<(TypeId, Make)>);

impl Kinds {
    /// All parts of this map.
    pub(super) fn make(&self, town: &Town, shape: &Shape) -> Ready {
        let made = self.0.iter().map(|(kind, make)| (*kind, make(town, shape)));
        Ready(Mutex::new(made.collect()))
    }
}

/// The parts of the map that the player comes to.
#[derive(Resource, Default)]
pub(crate) struct Ready(Mutex<HashMap<TypeId, AnyPart>>);

impl Ready {
    fn take<T: OfAMap>(&self) -> Option<T> {
        let part = self.0.lock().unwrap_or_else(PoisonError::into_inner).remove(&TypeId::of::<T>());
        part.and_then(|part| part.downcast().ok()).map(|part| *part)
    }
}

/// Adds the parts that must be ready before the player is on a map.
pub(crate) trait MakesAhead {
    /// Another thread makes this part of the next map.
    fn makes_ahead<T: OfAMap>(&mut self) -> &mut Self;
}

impl MakesAhead for App {
    fn makes_ahead<T: OfAMap>(&mut self) -> &mut Self {
        let mut kinds = self.world_mut().get_resource_or_init::<Kinds>();
        let kind = TypeId::of::<T>();
        if kinds.0.iter().all(|it| it.0 != kind) {
            kinds.0.push((kind, |town, shape| Box::new(T::of(town, shape))));
        }
        self
    }
}

/// The map that the game builds now, for the systems of [`super::MapStage`].
#[derive(SystemParam)]
pub(crate) struct ThisMap<'w> {
    pub(crate) town: Res<'w, Town>,
    shape: Option<Res<'w, Shape>>,
    ready: Option<Res<'w, Ready>>,
}

impl ThisMap<'_> {
    /// This part of the map, if another thread made it before.
    pub(crate) fn ready_part<T: OfAMap>(&self) -> Option<T> {
        self.ready.as_ref().and_then(|ready| ready.take())
    }

    /// This part of the map. Each part has one system that asks for it, once for each map.
    pub(crate) fn part<T: OfAMap>(&self) -> T {
        self.ready_part().unwrap_or_else(|| match &self.shape {
            Some(shape) => T::of(&self.town, shape),
            None => T::of(&self.town, &Shape(street::relief_of(&self.town.0))),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Streets(usize);

    impl OfAMap for Streets {
        fn of(town: &Town, _: &Shape) -> Self {
            Self(town.0.streets.len())
        }
    }

    #[test]
    fn a_part_is_taken_once_and_made_when_it_is_not_there() {
        let mut app = App::new();
        app.makes_ahead::<Streets>().makes_ahead::<Streets>();
        let kinds = app.world().resource::<Kinds>().clone();
        assert_eq!(kinds.0.len(), 1);
        let (town, shape) = (Town::default(), Shape::default());
        let ready = kinds.make(&town, &shape);
        let count = town.0.streets.len();
        assert_eq!(ready.take::<Streets>().unwrap().0, count);
        assert!(ready.take::<Streets>().is_none());
        app.insert_resource(town).insert_resource(shape).insert_resource(ready);
        app.add_systems(Update, move |map: ThisMap| assert_eq!(map.part::<Streets>().0, count));
        app.update();
    }
}
