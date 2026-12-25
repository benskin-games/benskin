//! What the other riders say to the player, and to the client whom both want.

use benskin_sim::{
    checkpoint::WARNED,
    colleagues::{Deed, Opinion},
    pair::has_a_free_seat,
    spots::{COLLEAGUE_BESIDE, SEEN_FROM},
    story::{Moment, strangers::Speaker},
};
use bevy::prelude::*;

use super::{Speech, Spoken, Voice};
use crate::{
    bike::Bike,
    client::Client,
    police::Check,
    riders::{OtherRider, Waving},
    rivals::{Contested, Respected},
};

/// The player hears a rider from this far, in metres.
const HEARD_FROM: f32 = 12.0;
/// A rider talks to a client when the player is this close and could have them, in metres.
const WANTS_THEM_TOO: f32 = 25.0;
/// Riders greet the player at most this often, in seconds.
const BETWEEN_GREETINGS: f32 = 60.0;
/// The mouth of the colleague, above the ground, in metres.
const COLLEAGUE_MOUTH: f32 = 1.6;

/// A rider answers what the player did about a client.
pub(super) fn contests(
    spoken: Res<Spoken>,
    respected: Option<Res<Respected>>,
    mut contested: MessageReader<Contested>,
    mut speech: ResMut<Speech>,
) {
    let opinion = respected.map_or(Opinion::Stranger, |respected| respected.opinion());
    for &Contested { rider, deed } in contested.read() {
        let moment = match (deed, opinion) {
            (Deed::GaveWay, Opinion::Colleague) => Moment::GreetsColleague,
            (Deed::GaveWay, _) => Moment::TakesTheClient,
            _ => Moment::QueueJumped,
        };
        speech.say(Speaker::OtherRider.jokes(), moment, Voice::Person(rider), *spoken);
    }
}

/// A rider who bargains talks the client out of the player's bike. A colleague does not.
pub(super) fn bargains(
    (spoken, respected): (Res<Spoken>, Option<Res<Respected>>),
    bike: Single<&Transform, With<Bike>>,
    seated: Query<(), With<Client>>,
    riders: Query<(Entity, &OtherRider, &Transform)>,
    clients: Query<(&Waving, &Transform)>,
    mut speech: ResMut<Speech>,
    mut last: Local<Option<Entity>>,
) {
    let near = |place: &Transform| place.translation.distance(bike.translation) < WANTS_THEM_TOO;
    let bargains = riders.iter().find(|(_, rider, place)| rider.bargains() && near(place));
    let Some((rider, ..)) = bargains else {
        *last = None;
        return;
    };
    let is_new = last.replace(rider) != Some(rider);
    let wants_them_too = has_a_free_seat(seated.iter().count())
        && clients.iter().any(|(client, place)| client.waits() && near(place));
    if !is_new || !wants_them_too {
        return;
    }
    let moment = match respected.map_or(Opinion::Stranger, |respected| respected.opinion()) {
        Opinion::Colleague => return,
        Opinion::Stranger => Moment::Undercuts,
        Opinion::Rival => Moment::Slanders,
    };
    speech.say(Speaker::OtherRider.jokes(), moment, Voice::Person(rider), *spoken);
}

/// A rider who passes greets a colleague, or insults a rival, after a silence.
pub(super) fn greetings(
    time: Res<Time>,
    spoken: Res<Spoken>,
    respected: Option<Res<Respected>>,
    bike: Single<&Transform, With<Bike>>,
    riders: Query<(Entity, &Transform), With<OtherRider>>,
    mut speech: ResMut<Speech>,
    mut wait: Local<f32>,
) {
    *wait = (*wait - time.delta_secs()).max(0.0);
    let moment = match respected.map_or(Opinion::Stranger, |respected| respected.opinion()) {
        Opinion::Colleague => Moment::GreetsColleague,
        Opinion::Stranger => return,
        Opinion::Rival => Moment::InsultsRival,
    };
    if *wait > 0.0 {
        return;
    }
    let near = |place: &Transform| place.translation.distance(bike.translation) < HEARD_FROM;
    let Some((rider, _)) = riders.iter().find(|(_, place)| near(place)) else { return };
    if speech.say(Speaker::OtherRider.jokes(), moment, Voice::Person(rider), *spoken) {
        *wait = BETWEEN_GREETINGS;
    }
}

/// The colleague before a check says what the flashes mean, once.
pub(super) fn warnings(
    spoken: Res<Spoken>,
    bike: Single<&Transform, With<Bike>>,
    checks: Query<(Entity, &Check, &Transform)>,
    mut speech: ResMut<Speech>,
    mut warned: Local<Option<Entity>>,
) {
    for (entity, check, line) in &checks {
        let mouth = Vec3::new(-COLLEAGUE_BESIDE * check.side(), COLLEAGUE_MOUTH, WARNED);
        let mouth = line.transform_point(mouth);
        let ahead = (bike.translation - mouth).dot(line.rotation * Vec3::Z);
        let near =
            (0.0..SEEN_FROM).contains(&ahead) && bike.translation.distance(mouth) < SEEN_FROM;
        if !check.is_warned() || check.answer().is_some() || !near || *warned == Some(entity) {
            continue;
        }
        *warned = Some(entity);
        let jokes = Speaker::OtherRider.jokes();
        speech.say(jokes, Moment::WarnsOfCheck, Voice::Place(mouth), *spoken);
    }
}
