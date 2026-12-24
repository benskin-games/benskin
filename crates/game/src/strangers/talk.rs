//! What strangers say. The lines are those of the bandits: an honest stranger says the same words, so
//! no line is a proof.

use benskin_sim::story::strangers::Speaker;
use bevy::prelude::*;

use super::Says;
use crate::{
    settings::Spoken,
    speech::{Speech, Talks, Voice},
};

/// Lets strangers speak. It needs `SpeechPlugin`.
pub struct StrangersTalkPlugin;

impl Plugin for StrangersTalkPlugin {
    fn build(&self, app: &mut App) {
        app.add_message::<Says>()
            .add_systems(Update, talk.after(Talks).run_if(resource_exists::<Spoken>));
    }
}

fn talk(mut says: MessageReader<Says>, spoken: Res<Spoken>, mut speech: ResMut<Speech>) {
    for said in says.read() {
        speech.say(Speaker::Bandit.jokes(), said.moment, Voice::Person(said.who), *spoken);
    }
}
