//! People who are out together, and their bodies.

use benskin_sim::townsfolk::{Company, Does, Walker};
use bevy::prelude::*;

/// People who are out together.
#[derive(Component, Debug)]
pub struct Together {
    pub(super) rule: Company,
    /// The number of the place where they live.
    pub(super) haunt: usize,
    pub(super) bodies: Vec<Entity>,
}

impl Together {
    /// What they do.
    #[must_use]
    pub fn does(&self) -> Does {
        self.rule.does()
    }

    /// Their bodies.
    #[must_use]
    pub fn bodies(&self) -> &[Entity] {
        &self.bodies
    }
}

/// The body of someone who strolls.
#[derive(Component, Debug, Clone, Copy, PartialEq)]
pub struct Townsperson {
    /// Who it is.
    pub who: Walker,
    /// Another number is someone else.
    pub number: u8,
    /// Which way they look, as `x` and `z`.
    pub towards: Vec2,
    /// What they do.
    pub does: Does,
    /// Whether they have someone to talk to.
    pub has_company: bool,
}

/// They go home, with all their bodies.
pub(super) fn leave(commands: &mut Commands, entity: Entity, company: &Together) {
    for body in company.bodies.iter().copied().chain([entity]) {
        commands.entity(body).try_despawn();
    }
}
