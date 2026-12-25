//! The bodies of the people of the town.

use benskin_sim::{
    noise::Hearer,
    townsfolk::{Company, Member},
};
use bevy::prelude::*;

use super::Townsperson;
use crate::{client, ground::Shape, noise::Hears, stir::Wades};

/// A body for everyone of a company.
pub(super) fn bodies(commands: &mut Commands, company: &Company, shape: &Shape) -> Vec<Entity> {
    let members = company.members();
    let body = |(at, member): (usize, &Member)| {
        let hearer = if member.who.is_young() { Hearer::Child } else { Hearer::Person };
        let person = Townsperson {
            who: member.who,
            number: member.number,
            towards: member.towards.into(),
            does: company.does(),
            has_company: members.len() > 1,
        };
        let ears = Hears::new(hearer, u64::from(member.number) << 2 | at as u64);
        commands
            .spawn((
                Name::new("Townsperson"),
                person,
                ears,
                Wades { strength: 0.35, stride: 0.5 },
                standing(member.at, shape),
                Visibility::default(),
            ))
            .id()
    };
    members.iter().enumerate().map(body).collect()
}

/// The middle of the body of someone who stands here.
pub(super) fn standing((x, z): (f32, f32), shape: &Shape) -> Transform {
    Transform::from_xyz(x, shape.0.height(x, z) + client::SIZE.y / 2.0, z)
}
