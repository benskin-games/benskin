//! The bodies of the people of the town.

use benskin_sim::{
    noise::Hearer,
    townsfolk::{Company, Member},
};
use bevy::prelude::*;

use super::Townsperson;
use crate::{bystanders::Bystander, floor::Floor, noise::Hears, stir::Wades};

/// A body for everyone of a company.
pub(super) fn bodies(commands: &mut Commands, company: &Company, floor: &Floor) -> Vec<Entity> {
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
                Bystander { can_fall: member.can_fall(), has_own_way: true },
                Wades { strength: 0.35, stride: 0.5 },
                floor.body(member.at),
                Visibility::default(),
            ))
            .id()
    };
    members.iter().enumerate().map(body).collect()
}
