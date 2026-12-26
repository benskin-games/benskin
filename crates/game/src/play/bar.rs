//! The driver goes into a bar on foot, drinks and comes out again. What a drink costs and does is in
//! `benskin_sim::drink`.
//!
//! The street goes on without him: the day passes, a client on the bike waits, and a thief may come.

use avian3d::prelude::{ColliderDisabled, LinearVelocity, RigidBodyDisabled};
use benskin_sim::{
    drink::{self, Drink, Glass, Refusal, SIPS, Sip},
    map::BuildingKind,
    way_home::Walk,
};
use bevy::{ecs::system::SystemParam, prelude::*};

use crate::{
    busy::Busy,
    client::Client,
    drunk::HowDrunk,
    ground::Shape,
    on_foot::{self, HEIGHT, OnFoot},
    purse::Purse,
    runaway::Prices,
    town::Built,
    way_home::WaysHome,
    weather::Day,
};

/// Where the driver can ask to go in, in metres from the middle of the bar: this far to each side,
/// and from there to there in front of it, across the tables.
const ASIDE: f32 = 3.2;
const IN_FRONT: std::ops::Range<f32> = 1.2..7.0;
/// Where he waits for the door, just before the step.
const DOORSTEP: Vec3 = Vec3::new(0.35, 0.0, 3.6);
/// The floor of the veranda and its step, as the model has them: half as wide, as far to the front,
/// and as high, in metres.
const FLOORS: [(f32, f32, f32); 2] = [(3.1, 2.87, 0.25), (0.8, 3.17, 0.13)];
/// Nobody sees him any more from here, in metres in front of the middle: he is past the counter.
const INSIDE: f32 = -0.6;
/// How fast he walks, in metres per second.
const WALKS: f32 = 1.3;
/// How fast his feet reach the height of the floor, per second.
const CLIMBS: f32 = 14.0;
/// He remembers his way in for the way out, in steps of this length, in metres.
const STRIDE: f32 = 0.1;
/// How long he lifts a glass and puts it down, in seconds.
pub const LIFTS_FOR: f32 = 1.7;

/// What the player asks at a bar.
#[derive(Message, Debug, Clone, Copy, PartialEq, Eq)]
pub enum BarAsk {
    /// Goes in, from in front of it.
    Enter,
    /// Goes on to the end of the way in or out.
    Skip,
    /// Buys a glass of this.
    Order(Drink),
    /// Lifts the glass to the mouth now.
    Lift,
    /// Goes back to the street.
    Leave,
}

/// What happened at the counter.
#[derive(Message, Debug, Clone, Copy, PartialEq, Eq)]
pub enum BarNews {
    /// She does not serve him.
    Refused(Refusal),
    /// A full glass stands on the counter.
    Served(Drink),
    /// He lifted the glass.
    Lifted(Sip),
}

/// How far a visit is.
#[derive(Debug, Clone, PartialEq)]
pub enum Stage {
    /// He walks in.
    Enters(Walk),
    /// He stands at the counter.
    Inside,
    /// He walks out, the way he came.
    Leaves,
}

/// The driver on foot visits a bar.
#[derive(Component, Debug, Clone)]
#[require(RigidBodyDisabled, ColliderDisabled)]
pub struct AtTheBar {
    /// The bar: its middle on the ground, with its front towards `+z`.
    pub bar: Transform,
    /// How far he is.
    pub stage: Stage,
    /// The glass in his hand, while it is not empty.
    pub glass: Option<Glass>,
    /// What the last lift does, and since when, in seconds.
    pub lifts: Option<(Sip, f32)>,
    /// Where he came along.
    trail: Vec<Vec2>,
}

impl AtTheBar {
    /// Whether he stands at the counter.
    #[must_use]
    pub fn is_inside(&self) -> bool {
        self.stage == Stage::Inside
    }

    /// Whether his hand is free to take another glass, and he may go.
    #[must_use]
    pub fn is_idle(&self) -> bool {
        self.is_inside() && self.lifts.is_none()
    }

    /// The height of the floor under this place, or `None` beside the veranda.
    fn floor(&self, at: Vec2) -> Option<f32> {
        let Vec3 { x, z, .. } = seen_from(&self.bar, at);
        let under = |(wide, front, _): &&(f32, f32, f32)| x.abs() <= *wide && z <= *front;
        FLOORS.iter().find(under).map(|(.., high)| self.bar.translation.y + high)
    }

    /// The end of the visit, or `None` at another stage.
    fn way_out(&mut self, mut metres: f32, mut at: Vec2) -> Option<Vec2> {
        while let Some(&next) = self.trail.last() {
            let left = at.distance(next);
            if left > metres {
                return Some(at.move_towards(next, metres));
            }
            (metres, at) = (metres - left, next);
            self.trail.pop();
        }
        None
    }
}

/// A place on the ground, from the middle of a bar.
fn seen_from(bar: &Transform, at: Vec2) -> Vec3 {
    let away = Vec3::new(at.x, 0.0, at.y) - bar.translation.with_y(0.0);
    bar.rotation.inverse() * away
}

/// The bars that the driver can go into now.
#[derive(SystemParam)]
pub(crate) struct Bars<'w, 's> {
    bars: Query<'w, 's, (&'static Built, &'static Transform), Without<OnFoot>>,
}

impl Bars<'_, '_> {
    /// The bar in front of which someone stands.
    pub(crate) fn beside(&self, walker: &Transform) -> Option<Transform> {
        let at = walker.translation.xz();
        let is_there = |bar: &&Transform| {
            let seen = seen_from(bar, at);
            seen.x.abs() < ASIDE && IN_FRONT.contains(&seen.z)
        };
        let bars = self.bars.iter().filter(|(built, _)| built.0 == BuildingKind::Bar);
        bars.map(|(_, place)| place).find(is_there).copied()
    }
}

/// Lets the driver go into the bars.
pub struct BarPlugin;

impl Plugin for BarPlugin {
    fn build(&self, app: &mut App) {
        app.add_message::<BarAsk>()
            .add_message::<BarNews>()
            .add_systems(FixedUpdate, (enter, order, lift, leave, go).chain().after(on_foot::walk));
    }
}

type Free = (With<OnFoot>, Without<AtTheBar>, Without<Busy>);

fn enter(
    mut commands: Commands,
    mut asks: MessageReader<BarAsk>,
    bars: Bars,
    ways: Option<Res<WaysHome>>,
    walker: Option<Single<(Entity, &Transform, &mut LinearVelocity), Free>>,
) {
    let asked = asks.read().any(|ask| *ask == BarAsk::Enter);
    let Some(walker) = walker.filter(|_| asked) else { return };
    let (walker, place, mut speed) = walker.into_inner();
    let Some(bar) = bars.beside(place) else { return };
    let step = bar.transform_point(DOORSTEP).xz();
    let way = ways.and_then(|ways| ways.ways().home(&[place.translation.xz().into()], step.into()));
    let stage = way.map_or(Stage::Inside, Stage::Enters);
    speed.0 = Vec3::ZERO;
    let trail = vec![place.translation.xz()];
    commands.entity(walker).insert(AtTheBar { bar, stage, glass: None, lifts: None, trail });
}

type Till<'w> = (Res<'w, Prices>, ResMut<'w, Purse>, ResMut<'w, Day>);

fn order(
    mut asks: MessageReader<BarAsk>,
    mut news: MessageWriter<BarNews>,
    drunk: Res<HowDrunk>,
    (prices, mut purse, mut day): Till,
    visit: Option<Single<&mut AtTheBar>>,
    mut clients: Query<&mut Client>,
) {
    let asked = asks.read().filter_map(|ask| match ask {
        BarAsk::Order(drink) => Some(*drink),
        _ => None,
    });
    let Some(drink) = asked.last() else { return };
    let Some(mut visit) = visit.filter(|visit| visit.is_idle() && visit.glass.is_none()) else {
        return;
    };
    let mut bought = Err(Refusal::NotEnoughMoney);
    purse.update(|wallet| bought = drink::order(drink, drunk.0, wallet, &prices.0.bar));
    news.write(match bought {
        Ok(price) => {
            let lost = prices.0.time.glass;
            day.lose(lost);
            clients.iter_mut().for_each(|mut client| client.comfort_mut().wait(lost));
            visit.glass = Some(Glass::new(drink, drunk.0));
            info!("the driver buys a drink ({drink:?}) for {price} FCFA");
            BarNews::Served(drink)
        }
        Err(refusal) => BarNews::Refused(refusal),
    });
}

/// The hand sways, and the player lifts the glass.
fn lift(
    time: Res<Time>,
    mut asks: MessageReader<BarAsk>,
    mut news: MessageWriter<BarNews>,
    mut drunk: ResMut<HowDrunk>,
    visit: Option<Single<&mut AtTheBar>>,
) {
    let asked = asks.read().any(|ask| *ask == BarAsk::Lift);
    let Some(visit) = visit.filter(|visit| visit.is_inside()) else { return };
    let mut visit = visit.into_inner();
    let seconds = time.delta_secs();
    if let Some((sip, since)) = visit.lifts {
        let since = since + seconds;
        visit.lifts = (since < LIFTS_FOR).then_some((sip, since));
        let is_empty = visit.glass.is_some_and(|glass| glass.left() == 0);
        if visit.lifts.is_none() && is_empty {
            visit.glass = None;
        }
        return;
    }
    let Some(mut glass) = visit.glass else { return };
    if asked {
        if let Some(sip) = glass.lift() {
            if sip == Sip::Drinks {
                // Not the drunkenness of the glass: some of it has gone since he bought it.
                drunk.0 = drunk.0.with(glass.drink(), 1.0 / f32::from(SIPS));
            }
            visit.lifts = Some((sip, 0.0));
            news.write(BarNews::Lifted(sip));
        }
    } else {
        glass.later(seconds);
    }
    visit.glass = Some(glass);
}

/// He may leave an unfinished glass.
fn leave(mut asks: MessageReader<BarAsk>, visit: Option<Single<&mut AtTheBar>>) {
    let asked = asks.read().any(|ask| *ask == BarAsk::Leave);
    if let Some(mut visit) = visit.filter(|visit| asked && visit.is_idle()) {
        (visit.glass, visit.stage) = (None, Stage::Leaves);
    }
}

fn go(
    mut commands: Commands,
    (time, shape): (Res<Time>, Res<Shape>),
    mut asks: MessageReader<BarAsk>,
    walker: Option<Single<(Entity, &mut AtTheBar, &mut Transform, &mut OnFoot)>>,
) {
    let skips = asks.read().any(|ask| *ask == BarAsk::Skip);
    let Some(walker) = walker else { return };
    let (walker, mut visit, mut place, mut driver) = walker.into_inner();
    let metres = if skips { f32::MAX } else { WALKS * time.delta_secs() };
    let was = place.translation.xz();
    let mut is_over = false;
    let bar = visit.bar;
    let AtTheBar { stage, trail, .. } = &mut *visit;
    let now = match stage {
        Stage::Inside => return,
        Stage::Enters(walk) => {
            let mut left = metres;
            let mut is_inside = false;
            while left > 0.0 && !is_inside {
                let arrived = walk.go(left.min(STRIDE));
                left -= STRIDE;
                let now = Vec2::from(walk.place());
                is_inside = arrived || seen_from(&bar, now).z < INSIDE;
                if trail.last().is_none_or(|last| last.distance(now) > STRIDE / 2.0) {
                    trail.push(now);
                }
            }
            let now = walk.place().into();
            if is_inside {
                *stage = Stage::Inside;
            }
            now
        }
        Stage::Leaves => {
            let first = visit.trail.first().copied();
            visit.way_out(metres, was).unwrap_or_else(|| {
                is_over = true;
                first.unwrap_or(was)
            })
        }
    };
    let ground = shape.0.height(now.x, now.y);
    let feet = visit.floor(now).map_or(ground, |floor| floor.max(ground));
    let high = feet + HEIGHT / 2.0 + 0.02;
    let climb = if skips { 1.0 } else { 1.0 - (-CLIMBS * time.delta_secs()).exp() };
    place.translation = Vec3::new(now.x, place.translation.y.lerp(high, climb), now.y);
    let way = now - was;
    if way.length_squared() > 1e-8 {
        let ahead = (-way.x).atan2(-way.y);
        let turned = Quat::from_rotation_y(ahead);
        place.rotation = place.rotation.slerp(turned, climb);
        driver.view = ahead;
    }
    if is_over {
        commands.entity(walker).remove::<(AtTheBar, RigidBodyDisabled, ColliderDisabled)>();
    }
}
