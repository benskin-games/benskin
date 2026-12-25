//! Every model that walks: its file, its coats and how it moves.

use std::{f32::consts::FRAC_PI_2, time::Duration};

use benskin_sim::{checkpoint::Officer, quality::Level};
use bevy::prelude::*;

use crate::{
    client::Passenger,
    pedestrians::Pedestrian,
    rider_models::RiderKind,
    street_people::{MECHANIC_WALKS, Worker},
};

/// Slower than this is standing, in metres per second.
pub(super) const STANDS: f32 = 0.05;
/// Someone who goes this many times faster than their walk runs instead.
const RUNS_FROM: f32 = 2.5;
/// How large a zebu is, as a share of its file. The file is 1.18 m high at the shoulder, and the
/// zebus of Cameroon are 1.3 to 1.5 m.
pub(crate) const ZEBU: f32 = 1.15;
/// A passenger calls a moto-taxi.
const WAVE: &str = "wave";
/// A passenger sits behind the driver. The time of this clip is how far the brakes throw them.
pub(crate) const RIDE: &str = "ride";
/// A passenger who ran bends down and breathes. Then they stay so.
pub(crate) const CATCH_BREATH: &str = "catch_breath";
/// An animal has its muzzle in the water.
pub(crate) const DRINK: &str = "drink";
/// The pig rolls in the mud. The clip starts and ends on its feet.
pub(crate) const WALLOW: &str = "wallow";
/// How long a head takes to go down to the water, or up again.
pub(super) const HEAD_GOES_DOWN: Duration = Duration::from_millis(800);
/// An officer stands, or sits, and holds a hand up for some seconds.
pub(crate) const STOP_ORDER: &str = "stop_order";
pub(crate) const SIT_ORDER: &str = "sit_order";
/// Someone else holds the handlebar of a moto-taxi. The time of this clip is how far it turns.
pub(crate) const STEER: &str = "steer";
/// A goat lies on a lap.
pub(crate) const CARRIED: &str = "carried";
/// The driver counts the money and hands it over.
pub(crate) const PAY: &str = "pay";
/// The driver goes down on one knee.
pub(crate) const KNEEL: &str = "repair_kneel";
/// The driver mends the bike, on one knee.
pub(crate) const MEND: &str = "repair";
/// Someone sits on a chair.
pub(crate) const SIT: &str = "sit";
/// A seller throws her arms up.
pub(crate) const ANGER: &str = "anger";
/// Some passengers wait with their hands in front of them.
pub(crate) const WAIT: &str = "wait_carry";

/// A model that moves.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Model {
    /// A humped cow with long horns.
    Zebu,
    /// A goat.
    Goat,
    /// A stray dog.
    Dog,
    /// A black pig.
    Pig,
    /// A hen. Her chicks are the same model, smaller.
    Hen,
    /// A cat beside a kitchen.
    Cat,
    /// A black duck with a red face.
    Duck,
    /// A white bird on long legs.
    Egret,
    /// A donkey.
    Donkey,
    /// A camel with one hump.
    Camel,
    /// The cart alone, with its load. Its wheels turn.
    Handcart,
    /// The man who pushes the cart.
    Pusher,
    /// The driver, off his bike.
    Driver,
    /// Someone who waits at the side of the street, rides or runs away.
    Passenger(Passenger),
    /// Someone who crosses the street.
    Pedestrian(Pedestrian),
    /// Someone in uniform at a police check.
    Officer(Officer),
    /// The accomplice of a thief in uniform, who looks like anyone.
    Accomplice,
    /// The same man with his face covered.
    Bandit,
    /// The service car of an honest officer.
    PoliceCar,
    /// Someone else on a moto-taxi.
    Rider(RiderKind),
    /// Someone who works beside the street.
    Worker(Worker),
    /// The football of the children.
    Football,
    /// The old tyre that a boy rolls in front of him.
    Tyre,
}

/// A movement, by its name in the file, and the speed at which its feet do not slide, in metres per
/// second.
pub(crate) type Movement = (&'static str, f32);

impl Model {
    /// Every model.
    pub fn all() -> impl Iterator<Item = Self> {
        let others = [
            Self::Zebu,
            Self::Goat,
            Self::Dog,
            Self::Pig,
            Self::Hen,
            Self::Cat,
            Self::Duck,
            Self::Egret,
            Self::Donkey,
            Self::Camel,
            Self::Handcart,
            Self::Pusher,
            Self::Officer(Officer::Honest),
            Self::Officer(Officer::Corrupt),
            Self::Officer(Officer::Impostor),
            Self::Accomplice,
            Self::Bandit,
            Self::PoliceCar,
            Self::Driver,
            Self::Football,
            Self::Tyre,
        ];
        others
            .into_iter()
            .chain(Passenger::ALL.map(Self::Passenger))
            .chain(Pedestrian::ALL.map(Self::Pedestrian))
            .chain(RiderKind::ALL.map(Self::Rider))
            .chain(Worker::ALL.map(Self::Worker))
    }

    /// The name of its file.
    pub(crate) fn name(self) -> &'static str {
        match self {
            Self::Zebu => "zebu",
            Self::Goat => "goat",
            Self::Dog => "crossing-dog",
            Self::Pig => "crossing-pig",
            Self::Hen => "hen",
            Self::Cat => "crossing-cat",
            Self::Duck => "crossing-duck",
            Self::Egret => "crossing-egret",
            Self::Donkey => "crossing-donkey",
            Self::Camel => "crossing-camel",
            Self::Handcart => "handcart",
            Self::Pusher => "handcart-pusher",
            Self::Driver => "driver",
            Self::Passenger(who) => match who {
                Passenger::LateStudent => "passenger-late-student",
                Passenger::MarketTrader => "passenger-market-trader",
                Passenger::Grandfather => "passenger-grandfather",
                Passenger::Businesswoman => "passenger-businesswoman",
                Passenger::Groom => "passenger-groom",
                Passenger::GoatOwner => "passenger-goat-owner",
                Passenger::ManInCap => "bandit-cap-disguised",
                Passenger::ManInOpenShirt => "bandit-shirt-disguised",
            },
            Self::Pedestrian(who) => who.name(),
            Self::Officer(who) => match who {
                Officer::Honest => "uniform-honest",
                Officer::Corrupt => "uniform-corrupt",
                Officer::Impostor => "uniform-impostor",
            },
            Self::Accomplice => "bandit-cap-disguised",
            Self::Bandit => "bandit-cap-revealed",
            Self::PoliceCar => "prop-police-car",
            Self::Rider(who) => who.name(),
            Self::Worker(who) => who.name(),
            Self::Football => "prop-football",
            Self::Tyre => "prop-hoop-tyre",
        }
    }

    /// Whether it has a light copy, with fewer triangles. The driver and the small things
    /// have none, and the light levels never show the animals of [`strays`](crate::strays).
    pub(super) fn has_a_light_copy(self) -> bool {
        !matches!(self, Self::Driver | Self::Football | Self::Tyre)
            && !matches!(self, Self::Cat | Self::Duck | Self::Egret | Self::Donkey | Self::Camel)
    }

    /// Its file on this level, among the assets of the game. The light levels show the light copies, and
    /// the strong ones every small part of the police car and of the
    /// handcart.
    #[must_use]
    pub fn file_on(self, level: Option<Level>) -> String {
        if matches!(self, Self::PoliceCar | Self::Handcart)
            && level.is_some_and(|it| it >= Level::Strong)
        {
            return format!("models/{}-fine.glb", self.name());
        }
        let is_light = level.is_some_and(Level::is_light) && self.has_a_light_copy();
        format!("models/{}{}.glb", self.name(), if is_light { "-light" } else { "" })
    }

    /// The textures of its other coats. Coat 0 is the one in the file.
    pub(super) fn coats(self) -> &'static [&'static str] {
        match self {
            Self::Zebu => &["models/zebu-brown-small.png", "models/zebu-black-small.png"],
            // Only the middle one of their three files has a texture.
            Self::PoliceCar => &["models/prop-police-car.glb#Texture0"],
            Self::Handcart => &["models/handcart.glb#Texture0"],
            Self::Officer(who) => match who {
                Officer::Honest => &[
                    "models/uniform-honest-gendarme-small.png",
                    "models/uniform-honest-intervention-small.png",
                    "models/uniform-honest-municipal-small.png",
                ],
                Officer::Corrupt => &[
                    "models/uniform-corrupt-gendarme-small.png",
                    "models/uniform-corrupt-intervention-small.png",
                    "models/uniform-corrupt-municipal-small.png",
                ],
                Officer::Impostor => &[
                    "models/uniform-impostor-gendarme-small.png",
                    "models/uniform-impostor-intervention-small.png",
                    "models/uniform-impostor-municipal-small.png",
                ],
            },
            Self::Worker(who) => who.coats(),
            _ => &[],
        }
    }

    /// The picture that says how smooth each place is and whether it is a metal, when its other files have none.
    pub(super) fn shine(self) -> Option<&'static str> {
        match self {
            Self::PoliceCar => Some("models/prop-police-car.glb#Texture1"),
            Self::Handcart => Some("models/handcart.glb#Texture1"),
            _ => None,
        }
    }

    /// What it does while it stands. Without one, it stops in the middle of a step.
    pub(super) fn standing(self) -> Option<&'static str> {
        match self {
            Self::Zebu | Self::Goat | Self::Dog | Self::Pig => Some("idle"),
            Self::Cat | Self::Donkey | Self::Camel => Some("idle"),
            Self::Hen | Self::Duck | Self::Egret => Some("peck"),
            Self::Driver => Some("wait"),
            Self::Passenger(_) => Some(WAVE),
            Self::Pedestrian(who) => Some(who.standing()),
            Self::Officer(Officer::Corrupt) => Some(SIT),
            Self::Officer(_) | Self::Accomplice | Self::Bandit => Some("stand"),
            Self::Handcart | Self::Pusher | Self::PoliceCar | Self::Football | Self::Tyre => None,
            Self::Rider(_) | Self::Worker(_) => Some("stand"),
        }
    }

    pub(crate) fn walking(self) -> Option<Movement> {
        match self {
            Self::Zebu => Some(("walk", 1.25 * ZEBU)),
            Self::Goat => Some(("walk", 0.5)),
            Self::Dog => Some(("walk", 0.32)),
            Self::Pig => Some(("walk", 0.37)),
            Self::Hen => Some(("walk", 0.2)),
            Self::Cat => Some(("walk", 0.24)),
            Self::Duck => Some(("walk", 0.1)),
            Self::Egret => Some(("walk", 0.36)),
            Self::Donkey => Some(("walk", 0.95)),
            Self::Camel => Some(("walk", 1.5)),
            Self::Pusher => Some(("push", 1.42)),
            Self::Driver => Some(("walk", 1.44)),
            Self::Passenger(who) => Some(("walk", steps(who).0)),
            Self::Pedestrian(who) => Some(who.walking()),
            Self::Accomplice | Self::Bandit | Self::Rider(_) => Some(("walk", 1.44)),
            Self::Worker(Worker::Mechanic) => Some(("walk", MECHANIC_WALKS)),
            Self::Worker(Worker::StallOwner) => Some(("walk", 1.36)),
            Self::Worker(_)
            | Self::Handcart
            | Self::Officer(_)
            | Self::PoliceCar
            | Self::Football
            | Self::Tyre => None,
        }
    }

    pub(super) fn running(self) -> Option<Movement> {
        match self {
            Self::Zebu => Some(("run", 6.8 * ZEBU)),
            Self::Goat => Some(("run", 2.8)),
            Self::Dog => Some(("run", 3.3)),
            Self::Pig => Some(("run", 2.7)),
            Self::Hen => Some(("run", 0.89)),
            Self::Cat => Some(("run", 1.4)),
            Self::Duck => Some(("run", 0.45)),
            Self::Egret => Some(("run", 1.65)),
            Self::Donkey => Some(("run", 4.8)),
            Self::Camel => Some(("run", 8.0)),
            Self::Driver => Some(("run", 5.09)),
            Self::Passenger(who) => Some(("run", steps(who).1)),
            Self::Pedestrian(who) => who.running(),
            Self::Accomplice | Self::Bandit => Some(("run", 5.02)),
            Self::Rider(_)
            | Self::Worker(_)
            | Self::Handcart
            | Self::Pusher
            | Self::Officer(_)
            | Self::PoliceCar
            | Self::Football
            | Self::Tyre => None,
        }
    }

    /// What only some of them do: see [`Standing`], [`Keeps`] and `passenger_view`.
    pub(super) fn others(self) -> &'static [&'static str] {
        match self {
            Self::Passenger(_) => &[RIDE, CATCH_BREATH, WAIT],
            Self::Zebu | Self::Dog => &[DRINK],
            Self::Goat => &[DRINK, CARRIED],
            Self::Pig => &[DRINK, WALLOW],
            Self::Officer(Officer::Corrupt) => &[SIT_ORDER],
            Self::Officer(_) => &[STOP_ORDER],
            Self::Rider(_) => &[STEER],
            Self::Worker(who) => match who {
                Worker::StallOwner => &[ANGER],
                Worker::NightGuard => &[SIT],
                Worker::Mechanic => &[KNEEL, MEND],
                Worker::GrillCook | Worker::BikeOwner | Worker::Docker => &[],
            },
            Self::Driver => &[PAY, KNEEL, MEND],
            Self::Bandit => &[RIDE],
            _ => &[],
        }
    }

    /// The movement for this speed, and how fast to play it.
    pub(super) fn movement(self, speed: f32) -> Option<(&'static str, f32)> {
        if speed < STANDS
            && let Some(name) = self.standing()
        {
            return Some((name, 1.0));
        }
        let walk = self.walking()?;
        let run = self.running().filter(|_| speed > RUNS_FROM * walk.1);
        let (name, natural) = run.unwrap_or(walk);
        Some((name, speed / natural))
    }

    /// Whether someone can put their hands on their head: they hold nothing, and no duty.
    pub(crate) fn has_free_hands(self) -> bool {
        match self {
            Self::Pedestrian(who) => who.has_free_hands(),
            Self::Passenger(who) => !matches!(who, Passenger::GoatOwner | Passenger::MarketTrader),
            Self::Worker(who) => matches!(who, Worker::BikeOwner),
            _ => false,
        }
    }

    /// Whether someone can throw their right arm up.
    pub(crate) fn has_a_free_hand(self) -> bool {
        match self {
            Self::Pedestrian(who) => who.has_a_free_hand(),
            _ => self.has_free_hands(),
        }
    }

    /// Turns it to look towards `-z`, as everything in the game does. The files of the animals and
    /// the people look towards `z`, and those of the cart, the car, the ball and the tyre towards `-x`, as the bike.
    #[must_use]
    pub fn ahead(self) -> Quat {
        match self {
            Self::Handcart | Self::PoliceCar | Self::Football | Self::Tyre => {
                Quat::from_rotation_y(-FRAC_PI_2)
            }
            _ => Quat::from_rotation_y(std::f32::consts::PI),
        }
    }
}

/// How fast a passenger walks and runs without sliding, in metres per second. The strides are the
/// same, and the legs are not.
fn steps(who: Passenger) -> (f32, f32) {
    match who {
        Passenger::LateStudent => (1.44, 5.02),
        Passenger::MarketTrader => (1.42, 5.02),
        Passenger::Grandfather => (1.23, 4.27),
        Passenger::Businesswoman => (1.29, 4.55),
        Passenger::Groom => (1.51, 5.29),
        Passenger::GoatOwner => (1.37, 4.85),
        Passenger::ManInCap => (1.42, 4.95),
        Passenger::ManInOpenShirt => (1.49, 5.2),
    }
}
