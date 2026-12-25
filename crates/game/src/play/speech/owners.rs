//! What the owner of a yard says to the player.

use benskin_sim::story::strangers::Speaker;
use bevy::prelude::*;

use super::{Speech, Spoken, Voice};
use crate::yards::OwnerSays;

/// The owner of a yard shouts after the driver.
pub(super) fn owners_talk(
    spoken: Res<Spoken>,
    mut says: MessageReader<OwnerSays>,
    mut speech: ResMut<Speech>,
) {
    for OwnerSays { owner, about } in says.read() {
        speech.say(Speaker::Owner.jokes(), *about, Voice::Person(*owner), *spoken);
    }
}
