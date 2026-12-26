//! How tired the driver is, how late his hands follow, and what shocks him. The rules are in
//! `benskin_sim::fatigue` and `benskin_sim::focus`.

use benskin_sim::{
    fatigue::Fatigue,
    focus::{BITE, shock_of},
};
use bevy::prelude::*;

use crate::{
    bike::Bike,
    chase::Bitten,
    daylight::MORNING,
    noise::{Clash, Noise},
    on_foot::OnFoot,
    reaction::Reactions,
    theft::night::Morning,
    weather::Day,
};

/// How tired the driver was at 7:00 this morning, and what the shocks of the day cost him. Each saved
/// game has its own.
#[derive(Resource, Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct WokeUp(pub Fatigue);

impl WokeUp {
    /// How tired he is now.
    #[must_use]
    pub fn now(self, day: &Day) -> Fatigue {
        self.0.after(day.hour() - MORNING)
    }
}

/// Lets the hands of a tired driver follow late, until something shocks him.
pub struct TiredPlugin;

impl Plugin for TiredPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<WokeUp>()
            .init_resource::<Reactions>()
            .add_message::<Bitten>()
            .add_message::<Clash>()
            .add_message::<Noise>()
            .add_message::<Morning>()
            .add_systems(FixedUpdate, (sleep, start, slow_down).chain().before(crate::bike::drive));
    }
}

fn sleep(mut mornings: MessageReader<Morning>, mut reactions: ResMut<Reactions>) {
    if mornings.read().count() > 0 {
        reactions.forget();
    }
}

type Player = (Entity, &'static Transform, Has<OnFoot>);
type BikeOrDriver = Or<(With<Bike>, With<OnFoot>)>;

/// The hardest shock of this step: a bite, or a noise near the player. On foot he hears from there, and
/// not from his bike. Dogs bite other people too.
fn start(
    player: Query<Player, BikeOrDriver>,
    mut bitten: MessageReader<Bitten>,
    (mut noises, mut clashes): (MessageReader<Noise>, MessageReader<Clash>),
    (mut reactions, mut woke_up): (ResMut<Reactions>, ResMut<WokeUp>),
) {
    let Some((who, place, _)) = player.iter().max_by_key(|(.., on_foot)| *on_foot) else { return };
    let bites = bitten.read().filter(|bite| bite.who == who).map(|_| BITE);
    let noises = noises.read().copied().chain(clashes.read().map(Noise::from));
    let noises = noises
        .map(|noise| shock_of(noise.source, noise.loudness, noise.at.distance(place.translation)));
    let hardest = bites.chain(noises).fold(0.0, f32::max);
    if hardest > 0.0 {
        let hours = reactions.shock(hardest);
        woke_up.set_if_neq(WokeUp(woke_up.0.after(hours)));
    }
}

fn slow_down(
    time: Res<Time>,
    (woke_up, day): (Res<WokeUp>, Res<Day>),
    mut reactions: ResMut<Reactions>,
) {
    reactions.pass_time(woke_up.now(&day), time.delta_secs());
}

#[cfg(test)]
mod tests {
    use benskin_sim::{
        chase::Beast,
        crash::Obstacle,
        weather::{Sky, Weather},
    };

    use super::*;

    /// A tired driver at 20:00, and someone else.
    fn evening() -> (App, [Entity; 2]) {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, TiredPlugin))
            .insert_resource(Day::under(Sky::always(Weather::Dry)).at_hour(20.0))
            .insert_resource(WokeUp(Fatigue::default().after(10.0)));
        let who = [
            app.world_mut().spawn((Bike, Transform::default())).id(),
            app.world_mut().spawn(Transform::default()).id(),
        ];
        (app, who)
    }

    fn focus_after<M: Message>(app: &mut App, message: M) -> f32 {
        app.world_mut().write_message(message);
        app.world_mut().run_schedule(FixedUpdate);
        app.world().resource::<Reactions>().focus()
    }

    #[test]
    fn a_dog_that_bites_the_player_wakes_him_up_and_other_people_do_not() {
        let (mut app, [player, other]) = evening();
        let bite = |who| Bitten { by: Beast::Dog, who, at: Vec3::ZERO };
        let tired = focus_after(&mut app, bite(other));
        assert!(tired < 0.5);
        let before = app.world().resource::<WokeUp>().0;
        assert!(focus_after(&mut app, bite(player)) > tired + 0.25);
        assert!(app.world().resource::<WokeUp>().0 > before, "it costs strength");
    }

    #[test]
    fn a_crash_shocks_him_when_it_is_near() {
        let (mut app, _) = evening();
        let crash = |away| Clash {
            at: Vec3::X * away,
            one: Obstacle::Bike,
            other: Obstacle::Wall,
            closing: 12.0,
        };
        let far = focus_after(&mut app, crash(500.0));
        assert!(focus_after(&mut app, crash(1.0)) > far + 0.1);
    }
}
