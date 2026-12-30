//! What keeps the hands of the driver busy off the bike: he pays at a counter, or mends a small
//! part of the bike himself. He does not walk meanwhile. Which parts he can mend is in
//! `benskin_sim::parts`.

use benskin_sim::parts::{Broken, Part};
use bevy::prelude::*;

use crate::{
    bike::Bike,
    on_foot::{self, OnFoot},
    parts::Damage,
    runaway::Prices,
};

/// What he does.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Work {
    /// He counts the money and hands it over.
    Pays,
    /// He mends this part of the bike.
    Mends(Part),
    /// He gets on the bike, or off it.
    Climbs,
    /// Someone ran him over: he lies there and gets up.
    Lies,
}

/// The driver on foot is busy.
#[derive(Component, Debug, Clone, Copy, PartialEq)]
pub struct Busy {
    /// What he does.
    pub work: Work,
    /// Since when, in seconds.
    pub since: f32,
    lasts: f32,
}

impl Busy {
    fn new(work: Work, prices: &Prices) -> Self {
        let time = &prices.0.time;
        let lasts = match work {
            Work::Pays => time.pay,
            Work::Mends(_) => time.mend,
            Work::Climbs | Work::Lies => return Self::until_done(work),
        };
        Self { work, since: 0.0, lasts: lasts as f32 }
    }

    /// Someone else says when this work is done.
    pub(crate) fn until_done(work: Work) -> Self {
        Self { work, since: 0.0, lasts: f32::INFINITY }
    }
}

/// A counter took money from the player.
#[derive(Message, Debug, Clone, Copy, PartialEq, Eq)]
pub struct Paid;

/// The player wants the driver to mend the bike.
#[derive(Message, Debug, Clone, Copy, PartialEq, Eq)]
pub struct Mend;

/// What a driver at `walker` can mend now: he must stand beside the bike.
pub(crate) fn offer(bike: &Transform, walker: &Transform, broken: Broken) -> Option<Part> {
    broken.by_hand().filter(|_| on_foot::is_beside(bike, walker))
}

/// Keeps the driver busy for as long as his work lasts.
pub struct BusyPlugin;

impl Plugin for BusyPlugin {
    fn build(&self, app: &mut App) {
        app.add_message::<Paid>()
            .add_message::<Mend>()
            .add_systems(FixedUpdate, (mend, work).chain().before(on_foot::walk))
            // The counter takes the money while the rules rest.
            .add_systems(Update, pay);
    }
}

fn pay(
    mut commands: Commands,
    mut paid: MessageReader<Paid>,
    prices: Res<Prices>,
    walker: Option<Single<Entity, With<OnFoot>>>,
) {
    if paid.read().count() > 0
        && let Some(walker) = walker
    {
        commands.entity(*walker).insert(Busy::new(Work::Pays, &prices));
    }
}

type OffTheBike = (With<Bike>, Without<OnFoot>);
type WithFreeHands = (With<OnFoot>, Without<Busy>);

fn mend(
    mut commands: Commands,
    mut asked: MessageReader<Mend>,
    prices: Res<Prices>,
    bike: Single<(&Transform, &Damage), OffTheBike>,
    walker: Option<Single<(Entity, &mut Transform), WithFreeHands>>,
) {
    if asked.read().count() == 0 {
        return;
    }
    let Some(walker) = walker else { return };
    let (walker, mut place) = walker.into_inner();
    let (bike, damage) = *bike;
    if let Some(part) = offer(bike, &place, damage.0) {
        // His hands are on the bike.
        let to = bike.translation - place.translation;
        place.rotation = Quat::from_rotation_y((-to.x).atan2(-to.z));
        commands.entity(walker).insert(Busy::new(Work::Mends(part), &prices));
    }
}

fn work(
    mut commands: Commands,
    time: Res<Time>,
    mut damage: Single<&mut Damage, With<Bike>>,
    walker: Option<Single<(Entity, &mut Busy)>>,
) {
    let Some(walker) = walker else { return };
    let (walker, mut busy) = walker.into_inner();
    busy.since += time.delta_secs();
    if busy.since < busy.lasts {
        return;
    }
    if let Work::Mends(part) = busy.work {
        damage.0 = damage.0.without(part);
        info!("the driver mended a part himself: {part:?}");
    }
    commands.entity(walker).remove::<Busy>();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn he_mends_a_small_part_only_beside_the_bike() {
        let bike = Transform::default();
        let (near, far) =
            (Transform::from_xyz(-0.75, 0.4, 0.0), Transform::from_xyz(5.0, 0.4, 0.0));
        let broken = Broken::default().with(Part::Wheel).with(Part::Mirror);
        assert_eq!(offer(&bike, &near, broken), Some(Part::Mirror));
        assert_eq!(offer(&bike, &far, broken), None);
        assert_eq!(offer(&bike, &near, Broken::default().with(Part::Wheel)), None);
    }
}
