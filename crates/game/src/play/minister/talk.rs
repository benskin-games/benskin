//! What the minister says, and what people tell of him: those who fish, other riders, and clients.

use benskin_sim::story::{Joke, Moment, river};
use bevy::{ecs::system::SystemParam, prelude::*};

use super::{Angler, Minister, Rivers, Speaks};
use crate::{
    client::{Client, Passenger},
    on_foot::Player,
    riders::OtherRider,
    seeds::{Behaviour, Dice, Seeds},
    speech::{Speech, Spoken, Talks, Voice},
};

/// The player hears someone who fishes from this far, and another rider, in metres.
const HEARD_FROM: f32 = 12.0;
/// The mouth of someone who stands, above the ground, in metres.
const MOUTH: f32 = 1.6;
/// Nobody tells of him in the first seconds of a ride, and then only after this long, up to this
/// much longer.
const FIRST: f32 = 45.0;
const BETWEEN: (f32, f32) = (100.0, 120.0);
/// The one who caught him speaks this long after the plea, in seconds.
const ANSWERS_AFTER: f32 = 2.6;

/// Lets the minister speak, and people tell of him. It needs `SpeechPlugin`.
pub struct RiverTalkPlugin;

impl Plugin for RiverTalkPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            Update,
            (speak, answer, tell).chain().after(Talks).run_if(resource_exists::<Spoken>),
        );
    }
}

fn speak(mut speaks: MessageReader<Speaks>, spoken: Res<Spoken>, mut speech: ResMut<Speech>) {
    for said in speaks.read() {
        speech.say(river::MINISTER, said.moment, Voice::Person(said.who), *spoken);
    }
}

/// Whoever caught him has the last word.
fn answer(
    (time, spoken): (Res<Time>, Res<Spoken>),
    caught: Query<(Entity, &Minister)>,
    clients: Query<(Entity, &Passenger), With<Client>>,
    mut speech: ResMut<Speech>,
    mut waits: Local<Option<(Entity, f32)>>,
) {
    let Some((minister, _)) = caught.iter().find(|(_, it)| it.is_caught()) else { return };
    let since = waits.filter(|(who, _)| *who == minister).map_or(0.0, |(_, since)| since);
    let now = since + time.delta_secs();
    *waits = Some((minister, now));
    if since < ANSWERS_AFTER && now >= ANSWERS_AFTER {
        let mut fishermen = clients.iter().filter(|(_, who)| **who == Passenger::Fisherman);
        if let Some((fisherman, _)) = fishermen.next() {
            let voice = Voice::Person(fisherman);
            speech.say(river::FISHERMAN, Moment::CatchesTheFish, voice, *spoken);
        }
    }
}

/// Who is around and could tell of him.
#[derive(SystemParam)]
struct Around<'w, 's> {
    player: Player<'w, 's>,
    anglers: Query<'w, 's, (Entity, &'static Transform), With<Angler>>,
    riders: Query<'w, 's, (Entity, &'static Transform), With<OtherRider>>,
    clients: Query<'w, 's, (Entity, &'static Passenger), With<Client>>,
    ministers: Query<'w, 's, (), With<Minister>>,
}

impl Around<'_, '_> {
    fn hears(&self, place: &Transform) -> bool {
        place.translation.distance(self.player.place().translation) < HEARD_FROM
    }

    fn angler(&self) -> Option<(Entity, Vec3)> {
        let near = self.anglers.iter().find(|(_, place)| self.hears(place));
        near.map(|(angler, place)| (angler, place.translation + Vec3::Y * MOUTH))
    }

    /// Another rider who passes, or a client. Strangers and someone in pain do not
    /// chat, and a fisherman has other plans.
    fn someone(&self, rider_first: bool) -> Option<(Voice, &'static [Joke])> {
        let rider = || {
            let near = self.riders.iter().find(|(_, place)| self.hears(place));
            near.map(|(rider, _)| (Voice::Person(rider), river::RIDER))
        };
        let client = || {
            let chats = |who: Passenger| {
                !who.is_stranger() && !who.is_urgent() && who != Passenger::Fisherman
            };
            let client = self.clients.iter().find(|(_, who)| chats(**who));
            client.map(|(client, _)| (Voice::Person(client), river::CLIENT))
        };
        if rider_first { rider() } else { client().or_else(rider) }
    }
}

/// Each one who fishes tells the player something as they pass. Anyone else does so now and then.
fn tell(
    (time, spoken, seeds): (Res<Time>, Res<Spoken>, Res<Seeds>),
    (rivers, around): (Res<Rivers>, Around),
    mut speech: ResMut<Speech>,
    (mut dice, mut waits, mut told): (Local<Dice>, Local<Option<f32>>, Local<Option<Entity>>),
) {
    // He speaks for himself.
    if !around.ministers.is_empty() {
        return;
    }
    let moment = match rivers.bond().is_caught() {
        true => Moment::TellsOfTheSoup,
        false => Moment::TellsOfTheFish,
    };
    if let Some((angler, mouth)) = around.angler()
        && *told != Some(angler)
        && speech.say(river::ANGLER, moment, Voice::Place(mouth), *spoken)
    {
        *told = Some(angler);
        return;
    }
    let left = waits.unwrap_or(FIRST) - time.delta_secs();
    *waits = Some(left);
    if left > 0.0 {
        return;
    }
    let dice = dice.of(seeds.of(Behaviour::Legend));
    // Half of the time, the word goes to a rider, who may be far.
    let said = around
        .someone(dice.bool())
        .is_some_and(|(voice, jokes)| speech.say(jokes, moment, voice, *spoken));
    *waits = Some(if said { BETWEEN.0 + BETWEEN.1 * dice.f32() } else { 1.0 });
}
