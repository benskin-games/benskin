//! What clients say about the things that they take along.

use benskin_sim::{
    moving::Piece,
    story::{Moment, strangers::Speaker},
};
use bevy::prelude::*;

use super::{Speech, Spoken, Voice};
use crate::moving::{Event, Happened, Moves};

/// What they say about this. The driver sees by himself that the ropes are tight.
fn about(event: Event) -> Option<Moment> {
    Some(match event {
        Event::Leans => Moment::LoadLeans,
        Event::Struggles => Moment::AnimalStruggles,
        Event::Falls(Piece::Pig) => Moment::AnimalFalls,
        Event::Falls(_) => Moment::LoadFalls,
        Event::PickedUp(Piece::Pig) => Moment::AnimalPickedUp,
        Event::PickedUp(_) => Moment::LoadPickedUp,
        Event::Tied => return None,
    })
}

/// Someone who takes a whole room along talks about it, and not about the street.
pub(super) fn movers_talk(
    spoken: Res<Spoken>,
    boarding: Query<(Entity, &Moves), Added<Moves>>,
    mut happened: MessageReader<Happened>,
    mut speech: ResMut<Speech>,
) {
    let jokes = Speaker::Mover.jokes();
    for (client, moves) in &boarding {
        let animal = moves.on_the_rack().iter().any(|piece| piece.is_alive());
        let moment = if animal { Moment::BringsAnAnimal } else { Moment::MovesHouse };
        speech.say(jokes, moment, Voice::Person(client), *spoken);
    }
    for Happened { client, event } in happened.read() {
        if let Some(moment) = about(*event) {
            speech.say(jokes, moment, Voice::Person(*client), *spoken);
        }
    }
}
