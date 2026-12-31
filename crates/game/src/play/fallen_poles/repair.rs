//! The player pays the crew of the power company to put a fallen pole up at once: beside the pole or
//! its cables, on foot or on the bike at rest. The price is in `data/tariffs.toml`.

use avian3d::prelude::*;
use benskin_sim::{
    fallen_pole::{Answer, resolve},
    wallet::Pays,
};
use bevy::{ecs::system::SystemParam, prelude::*};

use super::{Fallen, FallenPoles, Settles, leaning, put_up};
use crate::{
    bike::Bike,
    busy::{self, Busy, Paid},
    ground::Shape,
    knock::Knocked,
    on_foot::{OnFoot, STOPPED},
    parts::Damage,
    purse::Purse,
    runaway::Prices,
    town::Placed,
    witnesses::Witnesses,
};

/// How near the player must be to the pole or to one of its cables, in metres.
const NEAR: f32 = 5.0;

/// The player pays for the pole beside them.
#[derive(Message, Debug, Clone, Copy, PartialEq, Eq)]
pub struct RaisePole;

type OnBike = (&'static Transform, &'static LinearVelocity, &'static Damage, Has<Knocked>);
type Walker = (&'static Transform, Has<Busy>);

/// Where the player is, and whether their hands are free.
#[derive(SystemParam)]
pub(crate) struct Hands<'w, 's> {
    bike: Option<Single<'w, 's, OnBike, With<Bike>>>,
    walker: Option<Single<'w, 's, Walker, With<OnFoot>>>,
    witnesses: Res<'w, Witnesses>,
}

impl Hands<'_, '_> {
    /// Where the player stands, or sits on the bike at rest, and does nothing else.
    pub(crate) fn rests_at(&self) -> Option<Vec2> {
        let (bike, velocity, _, is_knocked) = **self.bike.as_ref()?;
        match self.walker.as_deref() {
            Some(&(walker, is_busy)) => (!is_busy).then(|| walker.translation.xz()),
            None => (!is_knocked && velocity.length() < STOPPED).then(|| bike.translation.xz()),
        }
    }

    /// The same with free hands. People who want money after a hit go first, and then a small part of the
    /// bike: the same key pays them, and mends it.
    pub(crate) fn free_at(&self) -> Option<Vec2> {
        let (bike, _, damage, _) = **self.bike.as_ref()?;
        let mends = |walker| busy::offer(bike, walker, damage.0).is_some();
        let is_taken = self.witnesses.0.wait_for_money()
            || self.walker.as_deref().is_some_and(|&(walker, _)| mends(walker));
        self.rests_at().filter(|_| !is_taken)
    }

    /// The number of the pole that the player can pay for now: near enough, with the money.
    pub(crate) fn offer(
        &self,
        poles: &FallenPoles,
        purse: &Purse,
        prices: &Prices,
    ) -> Option<usize> {
        if poles.0.is_empty() || purse.wallet().holds(Pays::Both) < prices.0.poles.repair {
            return None;
        }
        let at = self.free_at()?;
        let far = |it: &Fallen| far_from(it, at);
        let near = poles
            .0
            .iter()
            .enumerate()
            .filter(|(_, it)| it.lies() && it.rises.is_none() && far(it) < NEAR);
        near.min_by(|one, other| far(one.1).total_cmp(&far(other.1))).map(|(number, _)| number)
    }
}

/// How far it is from here to the pole or the nearest of its cables, in metres.
fn far_from(fallen: &Fallen, at: Vec2) -> f32 {
    let fall = &fallen.fall;
    let cables = fall.cables().into_iter().flatten();
    let far = cables.chain([[fall.foot, fall.top()]]).map(|ends| {
        let [from, to] = ends.map(Vec2::from);
        Segment2d::new(from, to).closest_point(at).distance(at)
    });
    far.fold(f32::INFINITY, f32::min)
}

/// Takes the money, once for each pole.
pub(super) fn pay(
    mut commands: Commands,
    mut asked: MessageReader<RaisePole>,
    hands: Hands,
    prices: Res<Prices>,
    mut purse: ResMut<Purse>,
    mut poles: ResMut<FallenPoles>,
    mut handed: MessageWriter<Paid>,
) {
    if asked.read().count() == 0 {
        return;
    }
    let Some(number) = hands.offer(&poles, &purse, &prices) else { return };
    let price = resolve(Answer::Pay, &prices.0).paid;
    let mut is_paid = false;
    purse.update(|wallet| is_paid = wallet.spend(price, Pays::Both));
    if !is_paid {
        return;
    }
    handed.write(Paid);
    info!("a pole goes up again for {price} FCFA");
    let fallen = &mut poles.0[number];
    fallen.rises = Some(0.0);
    if let Some((pole, _)) = fallen.pole {
        // On its way up it touches nobody.
        commands.entity(pole).insert(ColliderDisabled).remove::<Settles>();
    }
}

/// The crew pulls the pole up. The street opens once it stands.
pub(super) fn rise(
    mut commands: Commands,
    (time, prices, shape): (Res<Time>, Res<Prices>, Res<Shape>),
    mut poles: ResMut<FallenPoles>,
    mut places: Query<&mut Transform, With<Placed>>,
) {
    if poles.0.iter().all(|it| it.rises.is_none()) {
        return;
    }
    let lasts = prices.0.time.raise_pole as f32;
    poles.0.retain_mut(|fallen| {
        let Some(since) = &mut fallen.rises else { return true };
        *since += time.delta_secs();
        let share = *since / lasts;
        if share >= 1.0 {
            put_up(&mut commands, fallen);
            return false;
        }
        if let Some((pole, stood)) = &fallen.pole
            && let Ok(mut place) = places.get_mut(*pole)
        {
            let angle = std::f32::consts::FRAC_PI_2 * (1.0 - share * share * (3.0 - 2.0 * share));
            *place = leaning(&fallen.fall, stood, &shape, angle);
        }
        true
    });
}
