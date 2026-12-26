//! What a client and the driver agree on before the ride. The price is in `benskin_sim::fare`.
//!
//! It counts the normal way from where the client waits, and never changes once they sit. So the
//! player earns more by a choice of the client, and of a shorter way.

use benskin_sim::{
    destination::Way,
    fare::{Conditions, Fare},
    moving::{self, LEAVES_TOWN, Luggage},
    standards::{Bonus, Quarter},
};
use bevy::{ecs::system::SystemParam, prelude::*};

use crate::{
    client::{Client, Passenger},
    good_name::Looks,
    ground::Town,
    headlamp,
    moving::Beyond,
    rides::Places,
    runaway::Prices,
    weather::Day,
};

/// The normal way of a client, and what they pay for it. Someone who plans to flee and a bandit
/// have one too, so it gives nobody away.
#[derive(Component, Debug, Clone, Default, PartialEq)]
pub struct Agreed {
    way: Way,
    fare: Fare,
    /// Where the client waits, when people there look for a clean bike.
    quarter: Option<Quarter>,
    /// What they add for it. The fare holds it already.
    bonus: Bonus,
    /// How well the client bargains: see [`Conditions::gives_in`].
    gives_in: f32,
    /// What the things of the client add, in FCFA.
    extra: i64,
    /// The normal way to the place that the client names now, as `x` and `z`.
    line: Vec<Vec2>,
}

/// What someone wants who waits.
pub(crate) struct Wish {
    /// Where they go, or the gate of the town.
    pub(crate) to: Vec2,
    pub(crate) agreed: Agreed,
    /// The town where they really go.
    pub(crate) beyond: Option<Beyond>,
}

impl Agreed {
    /// What the client pays on arrival.
    #[must_use]
    pub fn fare(&self) -> Fare {
        self.fare
    }

    /// What the client adds for a clean bike and a good driver.
    #[must_use]
    pub fn bonus(&self) -> Bonus {
        self.bonus
    }

    /// Changes the price and the bonus in it, before the client sits.
    pub(crate) fn costs(&mut self, (fare, bonus): (Fare, Bonus)) {
        (self.fare, self.bonus) = (fare, bonus);
    }

    /// Shows another way on the map, for the same price: the one on the next map.
    pub(crate) fn shows(&mut self, line: Vec<Vec2>) {
        self.line = line;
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
pub(crate) struct Bargain<'w, 's> {
    town: Res<'w, Town>,
    places: Res<'w, Places>,
    prices: Res<'w, Prices>,
    looks: Looks<'w, 's>,
}

impl Bargain<'_, '_> {
    /// What someone who waits at `from` wants, for two rolls between 0 and 1 and how well they
    /// bargain. Whoever moves house goes far.
    pub(crate) fn wish(
        &self,
        who: Passenger,
        luggage: Option<Luggage>,
        from: Vec2,
        (rolls, gives_in): ([f32; 2], f32),
        day: &Day,
    ) -> Option<Wish> {
        let places = &self.places.0;
        let [long, place] = rolls;
        let town = &self.town.0;
        let leaves = luggage.is_some_and(|it| it != Luggage::Pig) && long < LEAVES_TOWN;
        let beyond = town.next_town(place).filter(|_| leaves);
        let gate = beyond.and_then(|next| town.way_out(next));
        let home = luggage.filter(|_| gate.is_none());
        let home = home.and_then(|_| places.across_the_town(from.into(), place));
        let urgent = who.is_urgent().then(|| places.emergency(from.into())).flatten();
        let to: Vec2 =
            gate.or(home).or(urgent).or_else(|| places.choose(from.into(), rolls))?.into();
        let mut agreed = self.agree(who, &[from, to], gives_in, day);
        if beyond.is_some() {
            agreed.way = agreed.way.to_the_next_town();
        }
        agreed.extra = luggage.map_or(0, |it| moving::price(it, &self.prices.0.moving));
        (agreed.fare, agreed.bonus) = self.again(&agreed, who, day);
        Some(Wish { to, agreed, beyond: beyond.map(Beyond) })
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
        let quarter = through.first().and_then(|at| Quarter::at(&self.town.0, (*at).into()));
        let mut agreed = Agreed { way, quarter, gives_in, line, ..Agreed::default() };
        (agreed.fare, agreed.bonus) = self.again(&agreed, who, day);
        agreed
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
    pub(crate) fn again(&self, agreed: &Agreed, who: Passenger, day: &Day) -> (Fare, Bonus) {
        let income = &self.prices.0.income;
        let bonus = self.looks.bonus(agreed.quarter, day.hour(), income);
        let mut fare = bonus.on(self.fare(&agreed.way, who, agreed.gives_in, day), income);
        fare.price += agreed.extra;
        (fare, bonus)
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
