//! What the player asks for with the buttons of the driver on foot, and for a kick.

use benskin_sim::on_foot::Push;
use bevy::{ecs::system::SystemParam, prelude::*};

use super::Press;
use crate::{
    busy::Mend,
    fallen_poles::RaisePole,
    flight::StandAsked,
    kick::Kick,
    on_foot::{ChangeSeat, Steps},
    theft::Guard,
    washing::Wash,
    witnesses::{PayWitnesses, Witnesses},
};

/// Everything that a press on one of these buttons can change.
#[derive(SystemParam)]
pub(super) struct BesideTheBike<'w> {
    seats: MessageWriter<'w, ChangeSeat>,
    kicks: MessageWriter<'w, Kick>,
    mends: MessageWriter<'w, Mend>,
    guards: MessageWriter<'w, Guard>,
    poles: MessageWriter<'w, RaisePole>,
    washes: MessageWriter<'w, Wash>,
    pays: MessageWriter<'w, PayWitnesses>,
    witnesses: Res<'w, Witnesses>,
    steps: ResMut<'w, Steps>,
    stands: Option<ResMut<'w, StandAsked>>,
}

impl BesideTheBike<'_> {
    /// Asks for what the button does. Any other press asks for nothing.
    pub(super) fn ask(&mut self, press: Press) {
        match press {
            Press::ChangeSeat => {
                self.seats.write(ChangeSeat);
            }
            Press::Kick => {
                self.kicks.write(Kick);
            }
            // Nobody turns to the bike while people want their money.
            Press::Mend | Press::PayWitnesses if self.witnesses.0.wait_for_money() => {
                self.pays.write(PayWitnesses);
            }
            Press::Mend => {
                // One key repairs what there is: a part of the bike first, then a pole, then the
                // mud.
                self.mends.write(Mend);
                self.poles.write(RaisePole);
                self.washes.write(Wash);
            }
            Press::RaisePole => {
                self.poles.write(RaisePole);
            }
            Press::Wash => {
                self.washes.write(Wash);
            }
            Press::Guard => {
                self.guards.write(Guard);
            }
            _ => {}
        }
    }

    /// The driver stops walking, and sits down on the bike.
    pub(super) fn stand_still(&mut self) {
        self.steps.0 = Push::default();
        if let Some(stands) = &mut self.stands {
            stands.0 = false;
        }
    }
}
