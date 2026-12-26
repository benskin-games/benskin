//! What a client and the driver agree on before the ride. The price is in `benskin_sim::fare`.
//!
//! It counts the normal way from where the client waits, and never changes once they sit. So the
//! player earns more by a choice of the client, and of a shorter way.

use benskin_sim::{
    destination::Way,
    fare::{Conditions, Fare},
    moving::{self, Luggage},
};
use bevy::{ecs::system::SystemParam, prelude::*};

use crate::{
    client::{Client, Passenger},
    headlamp,
    rides::Places,
    runaway::Prices,
    weather::Day,
};

/// The normal way of a client, and what they pay for it. Someone who plans to flee and a bandit
/// have one too, so it gives nobody away.
#[derive(Component, Debug, Clone, PartialEq)]
pub struct Agreed {
    way: Way,
    fare: Fare,
    /// How well the client bargains: see [`Conditions::gives_in`].
    gives_in: f32,
    /// What the things of the client add, in FCFA.
    extra: i64,
    /// The normal way to the place that the client names now, as `x` and `z`.
    line: Vec<Vec2>,
}

impl Agreed {
    /// What the client pays on arrival.
    #[must_use]
    pub fn fare(&self) -> Fare {
        self.fare
    }

    /// Changes the price, before the client sits.
    pub(crate) fn costs(&mut self, fare: Fare) {
        self.fare = fare;
    }

    /// The length of the normal way, in metres.
    #[must_use]
    pub fn metres(&self) -> f32 {
        self.way.metres
    }

    /// The normal way to the place that the client names now, as `x` and `z`.
    #[must_use]
    pub fn line(&self) -> &[Vec2] {
        &self.line
    }
}

/// Everything that the price depends on, but the day.
#[derive(SystemParam)]
pub(crate) struct Bargain<'w> {
    places: Res<'w, Places>,
    prices: Res<'w, Prices>,
}

impl Bargain<'_> {
    /// Where someone who waits at `from` goes, for two rolls between 0 and 1, and what they agree on.
    /// Whoever moves house goes far, and pays for each thing.
    pub(crate) fn wish(
        &self,
        who: Passenger,
        luggage: Option<Luggage>,
        from: Vec2,
        (rolls, gives_in): ([f32; 2], f32),
        day: &Day,
    ) -> Option<(Vec2, Agreed)> {
        let places = &self.places.0;
        let home = luggage.and_then(|_| places.across_the_town(from.into(), rolls[1]));
        let to = home.or_else(|| places.choose(from.into(), rolls))?.into();
        let mut agreed = self.agree(who, &[from, to], gives_in, day);
        agreed.extra = luggage.map_or(0, |it| moving::price(it, &self.prices.0.moving));
        agreed.fare = self.again(&agreed, who, day);
        Some((to, agreed))
    }

    /// What this client agrees on for a ride through these places. They only name the second one.
    pub(crate) fn agree(
        &self,
        who: Passenger,
        through: &[Vec2],
        gives_in: f32,
        day: &Day,
    ) -> Agreed {
        let places = &self.places.0;
        let leg = |ends: &[Vec2]| {
            let (from, to) = (ends[0], ends[1]);
            // Far from every street, nobody knows a better way than straight on.
            let straight = || Way::usual_metres(from.distance(to));
            places.normal_way(from.into(), to.into()).unwrap_or_else(straight)
        };
        let way = through.windows(2).map(leg).fold(Way::default(), |all, leg| all + leg);
        let line = match through {
            [from, to, ..] => self.line(*from, *to),
            _ => Vec::new(),
        };
        Agreed { way, fare: self.fare(&way, who, gives_in, day), gives_in, extra: 0, line }
    }

    /// Someone vague names the next place, `to`. The price has counted the way there from the start.
    pub(crate) fn goes_on(&self, agreed: &mut Agreed, from: Vec2, to: Vec2) {
        agreed.line = self.line(from, to);
    }

    fn line(&self, from: Vec2, to: Vec2) -> Vec<Vec2> {
        let line = self.places.0.normal_line(from.into(), to.into());
        line.into_iter().map(Vec2::from).collect()
    }

    /// The price of the same ride now, for a client who does not sit yet.
    pub(crate) fn again(&self, agreed: &Agreed, who: Passenger, day: &Day) -> Fare {
        let mut fare = self.fare(&agreed.way, who, agreed.gives_in, day);
        fare.price += agreed.extra;
        fare
    }

    fn fare(&self, way: &Way, who: Passenger, gives_in: f32, day: &Day) -> Fare {
        let now = Conditions {
            weather: day.weather(),
            is_dark: headlamp::is_dark(day),
            hour: day.hour(),
            hurry: who.hurry(),
            gives_in,
        };
        self.prices.0.income.fare(way, &now)
    }
}

/// A client who goes far expects more bumps.
pub(crate) fn expect_the_length(mut clients: Query<(&mut Client, &Agreed), Changed<Agreed>>) {
    for (mut client, agreed) in &mut clients {
        client.comfort_mut().goes(agreed.way.metres);
    }
}
