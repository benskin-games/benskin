use avian3d::prelude::Position;
use benskin_sim::{
    drink::{Drink, Drunk},
    map::BuildingKind,
    region::Region,
};
use bevy::prelude::*;

use super::{AfterTheScene, Scene, Stage, Unit, place, ready::is_ready, unit};
use crate::{
    bar::{AtTheBar, BarAsk},
    bike::{self, Bike},
    busy::Busy,
    drunk::HowDrunk,
    ground::Shape,
    on_foot::{self, ChangeSeat, OnFoot},
    town::Built,
};

/// Where the driver stands in front of the bar, and where the bike does, in metres from the middle
/// of the bar.
const DRIVER: Vec3 = Vec3::new(1.4, 0.0, 6.4);
const BIKE: Vec3 = Vec3::new(5.0, 0.0, 7.6);

pub(super) const UNITS: &[Unit] = &[
    unit("door", "In front of a bar, on foot", |app, scene| visits(app, scene, 0.0, &[])),
    unit("enter", "The driver goes in", |app, scene| visits(app, scene, 0.0, &[BarAsk::Enter])),
    unit("counter", "The drinks and their prices", |app, scene| {
        visits(app, scene, 0.0, &[BarAsk::Enter, BarAsk::Skip]);
    }),
    unit("glass", "A glass that sways", |app, scene| {
        visits(app, scene, 0.0, &[BarAsk::Enter, BarAsk::Skip, BarAsk::Order(Drink::Beer)]);
    }),
    unit("sip", "He lifts the glass", |app, scene| {
        let asks =
            &[BarAsk::Enter, BarAsk::Skip, BarAsk::Order(Drink::Beer), BarAsk::Lift, BarAsk::Leave];
        visits(app, scene, 0.0, asks);
    }),
    unit("drunk", "The glass of a drunk man", |app, scene| {
        visits(app, scene, 3.0, &[BarAsk::Enter, BarAsk::Skip, BarAsk::Order(Drink::Spirit)]);
    }),
    unit("ride", "A drunk man on the bike", |app, scene| {
        if let Some(market) = place::start("market", Region::default()) {
            scene.start = market;
        }
        drank(app, 4.0);
    }),
];

/// What the driver asks, one after the other.
#[derive(Resource)]
struct Asks(&'static [BarAsk]);

fn visits(app: &mut App, scene: &mut Scene, beers: f32, asks: &'static [BarAsk]) {
    scene.client = None;
    if let Some(start) = place::start("market", Region::default()) {
        scene.start = start;
    }
    drank(app, beers);
    app.insert_resource(Asks(asks))
        .add_systems(Stage, park.in_set(AfterTheScene))
        .add_systems(FixedUpdate, (stand, ask).chain().run_if(is_ready).before(bike::drive));
}

fn drank(app: &mut App, beers: f32) {
    let drinks = move |mut drunk: ResMut<HowDrunk>| drunk.0 = Drunk::after(beers);
    app.add_systems(Stage, drinks.in_set(AfterTheScene));
}

type Bars<'w, 's> = Query<'w, 's, (&'static Built, &'static Transform), Without<Bike>>;

fn nearest<'a>(bars: &'a Bars, to: Vec3) -> Option<&'a Transform> {
    let away = |bar: &&Transform| bar.translation.distance(to);
    let bars = bars.iter().filter(|(built, _)| built.0 == BuildingKind::Bar);
    bars.map(|(_, bar)| bar).min_by(|one, other| away(one).total_cmp(&away(other)))
}

/// The bike waits beside the nearest bar, and the driver gets off.
fn park(
    shape: Res<Shape>,
    bars: Bars,
    bike: Single<(&mut Transform, &mut Position), With<Bike>>,
    mut seat: MessageWriter<ChangeSeat>,
) {
    let (mut place, mut position) = bike.into_inner();
    let Some(bar) = nearest(&bars, place.translation) else { return };
    let at = bar.transform_point(BIKE);
    let ahead = (bar.rotation * Vec3::X).xz();
    *place = bike::standing(&shape, at.x, at.z).with_rotation(bike::looking(ahead));
    position.0 = place.translation;
    seat.write(ChangeSeat);
}

/// He is off his bike.
type Walker = (With<OnFoot>, Without<Busy>, Without<Built>, Without<Bike>);

/// He starts in front of the door.
fn stand(
    mut is_there: Local<bool>,
    shape: Res<Shape>,
    bars: Bars,
    walker: Option<Single<(&mut Transform, &mut Position, &mut OnFoot), Walker>>,
) {
    let Some(walker) = walker.filter(|_| !*is_there) else { return };
    let (mut place, mut position, mut driver) = walker.into_inner();
    let Some(bar) = nearest(&bars, place.translation) else { return };
    let at = bar.transform_point(DRIVER);
    let at = at.with_y(shape.0.height(at.x, at.z) + on_foot::HEIGHT / 2.0);
    (place.translation, position.0) = (at, at);
    // Towards the door.
    let (ahead, ..) = bar.rotation.to_euler(EulerRot::YXZ);
    driver.view = ahead;
    *is_there = true;
}

/// He asks the next thing once the last one is done.
fn ask(
    (time, mut since): (Res<Time>, Local<f32>),
    mut asks: ResMut<Asks>,
    visit: Option<Single<&AtTheBar>>,
    walker: Query<(), Walker>,
    mut asked: MessageWriter<BarAsk>,
) {
    *since = if walker.is_empty() && visit.is_none() { 0.0 } else { *since + time.delta_secs() };
    let Some((next, others)) = asks.0.split_first() else { return };
    let may = match next {
        BarAsk::Enter => *since > 0.5,
        BarAsk::Skip => visit.is_some(),
        // The camera needs some seconds to the counter.
        BarAsk::Lift => *since > 5.0 && visit.is_some_and(|visit| visit.is_idle()),
        _ => visit.is_some_and(|visit| visit.is_idle()),
    };
    if may {
        asked.write(*next);
        asks.0 = others;
    }
}
