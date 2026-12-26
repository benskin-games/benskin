//! Goes into a bar, drinks and comes out, without a window.

use std::time::Duration;

use avian3d::prelude::{Position, RigidBodyDisabled};
use benskin::{
    SimulationPlugin,
    adapters::MemoryStore,
    bar::{AtTheBar, BarAsk, LIFTS_FOR},
    drunk::HowDrunk,
    ground::Shape,
    on_foot::{ChangeSeat, HEIGHT, OnFoot},
    ports::TextStore,
    purse::Purse,
    reaction::Reactions,
    savings::SavingsPlugin,
    town::Built,
    weather::{Day, DaysBefore},
};
use benskin_sim::{
    drink::{Drink, Drunk, REFUSED_FROM, SIPS},
    map::BuildingKind,
    relief::Relief,
    tariffs::Tariffs,
};
use bevy::{prelude::*, time::TimeUpdateStrategy};

const FRAMES_PER_SECOND: f32 = 64.0;
const CASH: i64 = 5_000;

/// The driver on foot, in front of a bar.
struct Evening(App);

/// A game that goes on from this store.
fn start(store: MemoryStore) -> App {
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, TransformPlugin, SimulationPlugin, SavingsPlugin::new(store)))
        .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_micros(15_625)))
        .insert_resource(Shape(Relief::flat()));
    app.finish();
    app.cleanup();
    app
}

impl Evening {
    fn new() -> Self {
        Self::saved_in(MemoryStore::default())
    }

    fn saved_in(store: MemoryStore) -> Self {
        assert!(store.save(&format!("cash {CASH}\n")).is_ok());
        let mut evening = Self(start(store));
        evening.wait(0.5);
        evening.0.world_mut().write_message(ChangeSeat);
        // He gets off the bike first.
        evening.wait(3.0);
        let bar = evening.bar();
        let at = bar.transform_point(Vec3::new(0.0, HEIGHT / 2.0, 6.0));
        let mut walker = evening.0.world_mut().query_filtered::<&mut Position, With<OnFoot>>();
        let Ok(mut place) = walker.single_mut(evening.0.world_mut()) else {
            unreachable!("nobody got off the bike")
        };
        place.0 = at;
        evening.wait(0.1);
        evening
    }

    fn wait(&mut self, seconds: f32) -> &mut Self {
        (0..(seconds * FRAMES_PER_SECOND) as u32).for_each(|_| self.0.update());
        self
    }

    fn ask(&mut self, ask: BarAsk) -> &mut Self {
        self.0.world_mut().write_message(ask);
        self.wait(0.05)
    }

    /// Goes in and takes the short way.
    fn enter(&mut self) -> &mut Self {
        self.ask(BarAsk::Enter).ask(BarAsk::Skip)
    }

    /// Waits for the best moment, which comes within some seconds, and drinks.
    fn sip(&mut self) -> &mut Self {
        for _ in 0..600 {
            let glass = self.visit().and_then(|visit| visit.glass);
            if glass.is_none_or(|glass| glass.aside().abs() < glass.mouth() / 2.0) {
                break;
            }
            self.wait(0.02);
        }
        self.ask(BarAsk::Lift).wait(LIFTS_FOR)
    }

    /// Lifts the glass until it is empty, whether he drinks or spills.
    fn empty_the_glass(&mut self) -> &mut Self {
        for _ in 0..SIPS {
            self.ask(BarAsk::Lift).wait(LIFTS_FOR);
        }
        self
    }

    fn bar(&mut self) -> Transform {
        let mut built = self.0.world_mut().query::<(&Built, &Transform)>();
        let bars = built.iter(self.0.world()).filter(|(it, _)| it.0 == BuildingKind::Bar);
        let Some(bar) = bars.map(|it| *it.1).next() else { unreachable!("no bar on the map") };
        bar
    }

    fn visit(&mut self) -> Option<AtTheBar> {
        self.0.world_mut().query::<&AtTheBar>().iter(self.0.world()).next().cloned()
    }

    fn walker(&mut self) -> Vec3 {
        let mut walker = self.0.world_mut().query_filtered::<&Transform, With<OnFoot>>();
        let Ok(place) = walker.single(self.0.world()) else { unreachable!("nobody walks") };
        place.translation
    }

    fn drunk(&self) -> Drunk {
        self.0.world().resource::<HowDrunk>().0
    }

    fn cash(&self) -> i64 {
        self.0.world().resource::<Purse>().wallet().cash
    }
}

#[test]
fn he_walks_on_the_veranda_and_not_in_it() {
    let mut evening = Evening::new();
    let bar = evening.bar();
    evening.ask(BarAsk::Enter);
    let mut on_the_floor = 0;
    for _ in 0..1_500 {
        evening.wait(0.02);
        if evening.visit().unwrap().is_inside() {
            break;
        }
        let at = evening.walker();
        let feet = at.y - HEIGHT / 2.0 - bar.translation.y;
        if (bar.rotation.inverse() * (at - bar.translation)).z < 2.5 {
            assert!((0.2..0.32).contains(&feet), "his feet are {feet} m high");
            on_the_floor += 1;
        }
    }
    assert!(evening.visit().unwrap().is_inside() && on_the_floor > 20);
}

#[test]
fn a_drink_costs_money_and_time_and_makes_him_slow() {
    let mut evening = Evening::new();
    let before = evening.0.world().resource::<Day>().second();
    evening.enter().ask(BarAsk::Order(Drink::Beer));
    let tariffs = Tariffs::shipped().unwrap();
    assert_eq!(evening.cash(), CASH - tariffs.bar.beer);
    assert!(evening.0.world().resource::<Day>().second() >= before + tariffs.time.glass);
    evening.sip();
    assert!(evening.drunk().beers() > 0.2);
    assert!(evening.0.world().resource::<Reactions>().now().late() > 0.0);
}

#[test]
fn whoever_works_through_the_night_is_still_drunk_in_the_morning() {
    let mut evening = Evening::new();
    evening.0.insert_resource(HowDrunk(Drunk::after(4.0)));
    let mut day = evening.0.world_mut().resource_mut::<Day>();
    // 31 is 7:00 of the next day.
    *day = day.clone().at_hour(31.0);
    evening.wait(0.2);
    assert_eq!(evening.0.world().resource::<DaysBefore>().0, 1, "another day came");
    assert!(evening.drunk().beers() > 3.0);
}

#[test]
fn whoever_quits_the_game_is_still_drunk_at_the_next_start() {
    let store = MemoryStore::default();
    let mut evening = Evening::saved_in(store.clone());
    evening.enter().ask(BarAsk::Order(Drink::Beer)).sip().sip();
    let (beers, cash) = (evening.drunk().beers(), evening.cash());
    assert!(beers > 0.5);

    let mut next = Evening(start(store));
    next.wait(0.1);
    assert!((next.drunk().beers() - beers).abs() < 0.05, "{} of {beers}", next.drunk().beers());
    assert_eq!(next.cash(), cash);
}

#[test]
fn an_empty_glass_makes_room_for_the_next_one() {
    let mut evening = Evening::new();
    evening.enter().ask(BarAsk::Order(Drink::Spirit)).ask(BarAsk::Order(Drink::Spirit));
    let price = Tariffs::shipped().unwrap().bar.spirit;
    assert_eq!(evening.cash(), CASH - price);
    evening.empty_the_glass().ask(BarAsk::Order(Drink::Juice));
    assert_eq!(evening.visit().unwrap().glass.map(|glass| glass.drink()), Some(Drink::Juice));
}

#[test]
fn whoever_is_too_drunk_gets_no_more_alcohol() {
    let mut evening = Evening::new();
    evening.0.insert_resource(HowDrunk(Drunk::after(REFUSED_FROM + 0.5)));
    evening.enter().ask(BarAsk::Order(Drink::Beer));
    assert_eq!((evening.visit().unwrap().glass, evening.cash()), (None, CASH));
}

#[test]
fn he_comes_out_where_he_went_in() {
    let mut evening = Evening::new();
    let before = evening.walker();
    evening.enter().ask(BarAsk::Leave);
    // Later, someone in the busy street may push him.
    for _ in 0..240 {
        if evening.visit().is_none() {
            break;
        }
        evening.wait(0.05);
    }
    assert!(evening.visit().is_none());
    let after = evening.walker();
    assert!(after.distance(before) < 0.3, "from {before} to {after}");
    let mut held =
        evening.0.world_mut().query_filtered::<(), (With<OnFoot>, With<RigidBodyDisabled>)>();
    assert_eq!(held.iter(evening.0.world()).count(), 0);
}
