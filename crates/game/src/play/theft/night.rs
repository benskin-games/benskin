//! The driver ends the day at any place, and the bike sleeps there. The rule is in
//! `benskin_sim::night`.
//!
//! Without this plugin, nobody asks where the bike sleeps: each day follows the one before.

use avian3d::prelude::{AngularVelocity, LinearVelocity};
use benskin_sim::{
    night::{Bed, Bill, Risk},
    region::Region,
    shop::Item,
    wallet::Pays,
};
use bevy::{ecs::system::SystemParam, prelude::*};

use super::{KnownPlaces, News, StolenBike, getaway::Ridden};
use crate::{
    bike::{Bike, Fitted},
    client::Client,
    daylight::{NIGHT, NIGHT_ENDS},
    ground::Town,
    on_foot::OnFoot,
    parts::Damage,
    purse::{self, Purse},
    runaway::Prices,
    seeds::{Behaviour, Seeds, dice_at},
    tired::WokeUp,
    weather::{Day, DaysBefore},
};

/// Tells the luck of a night apart from the other luck of the day.
const SEED: u64 = 287;
/// A bike that rolls faster does not stop for the night, in metres in a second.
const STOPPED: f32 = 1.0;
/// From the driver on foot to the bike, in metres.
const BESIDE: f32 = 4.0;

/// The player ends the day here.
#[derive(Message, Debug, Clone, Copy, PartialEq, Eq)]
pub struct EndsTheDay {
    /// Whether they pay for [what is for sale here](Offer::sells): a room, or a guard.
    pub pays: bool,
    /// What they paid for repairs this evening, in FCFA.
    pub repaired: i64,
}

/// The next morning.
#[derive(Message, Debug, Clone, Copy, PartialEq, Eq)]
pub struct Morning {
    /// Whether the bike was gone, and the owner lent an old one.
    pub robbed: bool,
    /// What the evening and the night cost.
    pub bill: Bill,
}

/// Whether the driver sleeps now. While this is there, he may also ride through the whole night.
#[derive(Resource, Debug, Default)]
pub struct Night {
    /// The night has passed, and the evening is still to pay.
    pub(crate) sleeps: bool,
}

/// Where the bike slept the last time: the place where this game goes on.
#[derive(Resource, Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Slept(pub Option<Place>);

/// A place and a direction, in whole centimetres and degrees, so that they are the same again after
/// a start.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Place {
    /// To the east.
    pub x: i32,
    /// To the south.
    pub z: i32,
    /// Around the vertical.
    pub turn: i32,
    /// The map.
    pub region: Region,
}

impl Place {
    /// Where this bike is on the map of `region`.
    fn of(bike: &Transform, region: Region) -> Self {
        let Vec3 { x, z, .. } = bike.translation * 100.0;
        let turn = bike.rotation.to_euler(EulerRot::YXZ).0.to_degrees();
        Self { x: x.round() as i32, z: z.round() as i32, turn: turn.round() as i32, region }
    }

    /// On the ground, in metres.
    pub(crate) fn at(self) -> Vec2 {
        Vec2::new(self.x as f32, self.z as f32) / 100.0
    }

    pub(crate) fn rotation(self) -> Quat {
        Quat::from_rotation_y((self.turn as f32).to_radians())
    }
}

/// What the player can pay to have repaired this evening, with the money they have.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Repair {
    /// In FCFA: for every part that the money can pay, or for all of them when it can pay none.
    pub(crate) price: i64,
    /// Whether the money can pay at least one part.
    pub(crate) can_pay: bool,
}

/// What the player learns before they end the day here.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Offer {
    /// What may happen to the bike when the driver pays nothing.
    pub(crate) risk: Risk,
    /// Whether a padlock would lower the risk.
    pub(crate) lacks_a_padlock: bool,
    /// A safe place for money: a room where one is for rent, else a guard. Home needs neither.
    pub(crate) sells: Option<Bed>,
    /// What it costs, in FCFA.
    pub(crate) price: i64,
    /// Whether the driver has as much.
    pub(crate) can_pay: bool,
    /// Whole hours until the next morning.
    pub(crate) hours: u8,
    /// Something only while a part is broken.
    pub(crate) repair: Option<Repair>,
}

type Parked = (&'static Transform, &'static LinearVelocity, &'static Fitted, &'static Damage);

/// The place where the player is.
#[derive(SystemParam)]
pub(crate) struct Here<'w, 's> {
    bike: Single<'w, 's, Parked, (With<Bike>, Without<StolenBike>)>,
    walker: Option<Single<'w, 's, &'static Transform, With<OnFoot>>>,
    clients: Query<'w, 's, (), With<Client>>,
    stolen: Query<'w, 's, &'static StolenBike>,
    town: Res<'w, Town>,
    places: Res<'w, KnownPlaces>,
    purse: Res<'w, Purse>,
    prices: Res<'w, Prices>,
    day: Res<'w, Day>,
}

impl Here<'_, '_> {
    /// Whether the working hours of this day are over.
    pub(crate) fn is_late(&self) -> bool {
        self.day.hour() >= NIGHT
    }

    /// Whether nothing keeps the driver on the road: no client, and no chase.
    pub(crate) fn is_free(&self) -> bool {
        self.clients.is_empty() && !self.stolen.iter().any(StolenBike::is_chased)
    }

    /// Whether the driver stands beside the bike, or sits on it, and is free.
    pub(crate) fn can_stop(&self) -> bool {
        let bike = self.bike.0.translation.xz();
        let near = self
            .walker
            .as_ref()
            .is_none_or(|walker| walker.translation.xz().distance(bike) < BESIDE);
        near && self.is_free() && self.bike.1.length() < STOPPED
    }

    fn bed(&self) -> Bed {
        let Vec3 { x, z, .. } = self.bike.0.translation;
        self.places.0.bed(&self.town.0, (x, z))
    }

    pub(crate) fn offer(&self) -> Offer {
        let (bed, kit) = (self.bed(), self.bike.2.0);
        let risk = bed.risk(kit);
        let Vec3 { x, z, .. } = self.bike.0.translation;
        let sells = match bed {
            Bed::Home => None,
            _ if self.places.0.has_a_room((x, z)) => Some(Bed::Room),
            _ => Some(Bed::Guarded),
        };
        let price = sells.map_or(0, |bed| bed.price(&self.prices.0));
        Offer {
            risk,
            lacks_a_padlock: risk > Risk::None && !kit.has(Item::Padlock),
            sells,
            price,
            can_pay: self.purse.wallet().holds(Pays::Both) >= price,
            hours: (NIGHT_ENDS - self.day.hour()).round() as u8,
            repair: self.repair(),
        }
    }

    fn repair(&self) -> Option<Repair> {
        let (mut broken, mut wallet) = (self.bike.3.0, self.purse.wallet());
        if broken.is_empty() {
            return None;
        }
        let all = broken.price(&self.prices.0.repairs);
        let visit = broken.repair(Pays::Both, &mut wallet, &self.prices.0);
        let price = visit.map_or(all, |visit| visit.repair);
        Some(Repair { price, can_pay: visit.is_some() })
    }
}

/// Lets the player end the day at any place, and thieves come at night.
pub struct NightPlugin;

impl Plugin for NightPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Night>()
            .init_resource::<Slept>()
            .init_resource::<WokeUp>()
            .init_resource::<Seeds>()
            .add_message::<EndsTheDay>()
            .add_message::<Morning>()
            .add_message::<News>()
            .add_systems(FixedUpdate, (choose, sleep).chain().before(purse::end_the_day));
    }
}

/// How the bike spends the night that begins.
#[derive(Resource, Debug, Clone, Copy)]
struct Tonight {
    bed: Bed,
    repaired: i64,
}

fn choose(mut commands: Commands, mut asked: MessageReader<EndsTheDay>, here: Here) {
    let Some(ask) = asked.read().last() else { return };
    // Late in the evening, the bike stays where it is.
    if here.is_free() && (here.is_late() || here.can_stop()) {
        let offer = here.offer();
        let paid = offer.sells.filter(|_| ask.pays && offer.can_pay);
        let bed = paid.unwrap_or_else(|| here.bed());
        commands.insert_resource(Tonight { bed, repaired: ask.repaired });
    }
}

type Resting = (&'static Transform, &'static mut LinearVelocity, &'static mut AngularVelocity);

fn sleep(
    mut commands: Commands,
    tonight: Option<Res<Tonight>>,
    (days, town, seeds): (Res<DaysBefore>, Res<Town>, Res<Seeds>),
    (mut night, mut slept, mut woke_up): (ResMut<Night>, ResMut<Slept>, ResMut<WokeUp>),
    bike: Single<Resting, (With<Bike>, Without<StolenBike>)>,
    mut ridden: Ridden,
    mut mornings: MessageWriter<Morning>,
) {
    let Some(tonight) = tonight else { return };
    commands.remove_resource::<Tonight>();
    let (place, mut speed, mut spin) = bike.into_inner();
    (speed.0, spin.0) = (Vec3::ZERO, Vec3::ZERO);

    let tariffs = ridden.prices.0.clone();
    let Tonight { bed, repaired } = *tonight;
    // The driver had the money a moment ago, when they asked.
    let mut is_paid = false;
    ridden.purse.update(|wallet| is_paid = bed.pay(wallet, &tariffs));
    woke_up.0 = woke_up.now(&ridden.day).slept(bed, NIGHT_ENDS - ridden.day.hour());
    let own = ridden.own();
    let mut luck = dice_at(seeds.with(Behaviour::Thefts, SEED), days.0.into());
    let robbed = bed.is_robbed(own.kit, luck.f32());
    if robbed {
        ridden.lose(own, place.translation);
    }
    slept.0 = Some(Place::of(place, town.0.region));
    night.sleeps = true;
    let bill = Bill {
        owner: tariffs.costs.owner_fee,
        guard: if is_paid && bed != Bed::Room { bed.price(&tariffs) } else { 0 },
        room: if is_paid && bed == Bed::Room { bed.price(&tariffs) } else { 0 },
        repairs: repaired,
        lent_bike: if robbed { tariffs.theft.lent_bike } else { 0 },
    };
    mornings.write(Morning { robbed, bill });
    info!("the bike sleeps here: {bed:?}, and is {}", if robbed { "gone" } else { "still there" });
}
