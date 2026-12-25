//! Goes into a bar, drinks and comes out, without a window.

use std::time::Duration;

use avian3d::prelude::{Position, RigidBodyDisabled};
use benskin::{
    SimulationPlugin,
    bar::{AtTheBar, BarAsk, LIFTS_FOR},
    drunk::HowDrunk,
    ground::Shape,
    on_foot::{ChangeSeat, HEIGHT, OnFoot},
    purse::Purse,
    reaction::Reactions,
    town::Built,
    weather::Day,
};
use benskin_sim::{
    drink::{Drink, Drunk, REFUSED_FROM, SIPS},
    map::BuildingKind,
    relief::Relief,
    tariffs::Tariffs,
    wallet::Wallet,
};
use bevy::{prelude::*, time::TimeUpdateStrategy};

const FRAMES_PER_SECOND: f32 = 64.0;
const CASH: i64 = 5_000;

/// The driver on foot, in front of a bar.
struct Evening(App);

impl Evening {
    fn new() -> Self {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, TransformPlugin, SimulationPlugin))
            .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_micros(15_625)))
            .insert_resource(Shape(Relief::flat()))
            .insert_resource(Purse::with(Wallet { cash: CASH, mobile: 0 }));
        app.finish();
        app.cleanup();
        let mut evening = Self(app);
        evening.wait(0.5);
        evening.0.world_mut().write_message(ChangeSeat);
        evening.wait(0.1);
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
    // The best moment for a sip comes within some seconds.
    for _ in 0..600 {
        let glass = evening.visit().unwrap().glass.unwrap();
        if glass.aside().abs() < glass.mouth() / 2.0 {
            break;
        }
        evening.wait(0.02);
    }
    evening.ask(BarAsk::Lift).wait(LIFTS_FOR);
    assert!(evening.drunk().beers() > 0.2);
    assert!(evening.0.world().resource::<Reactions>().now().late() > 0.0);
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
    evening.enter().ask(BarAsk::Leave).wait(12.0);
    assert!(evening.visit().is_none());
    assert!(evening.walker().distance(before) < 0.3);
    let mut held =
        evening.0.world_mut().query_filtered::<(), (With<OnFoot>, With<RigidBodyDisabled>)>();
    assert_eq!(held.iter(evening.0.world()).count(), 0);
}
