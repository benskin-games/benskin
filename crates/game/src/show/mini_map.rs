//! The map of the driver. The small one lies over the street, turns with him, and keeps him in its
//! middle. A touch, a click or a key opens it [over the whole screen](large) and stops the ride.
//!
//! It is [a drawing](paper) of the streets and the houses, and not the scene from above, which would
//! cost a second picture. The police and the bandits never show: this file reads nothing about them.

use std::sync::Arc;

use self::{large::Large, nearby::Trades, paper::Paper};
use avian3d::prelude::LinearVelocity;
use benskin_sim::{known::Known, quality::Platform, region::Texts};
use bevy::{asset::embedded_asset, prelude::*, render::renderer::RenderDevice};

use crate::{
    bike::Bike,
    games::OpenGame,
    ground::Town,
    on_foot::Player,
    ports::TextStore,
    quality::QualityChoice,
    rides::GoesTo,
    settings::Spoken,
    settings_page::in_language,
    travel::{GoThere, Journey, MakesAhead, MapStage, OnEachMap},
    work::Work,
};

mod country;

mod drawing;
mod window;

pub use self::large::Tool;
use country::OfThisMap;
use drawing::{draw, write};
#[cfg(test)]
use signs::Sign;
#[cfg(test)]
pub(crate) use window::small_map;
use window::{LARGE_ICON, build, build_over, fit};
pub(crate) use window::{corner, fitting};

mod land;
mod large;

mod nearby;
mod paper;
mod river;

mod signs;
#[cfg(feature = "demo")]
pub(crate) mod trial;
mod waters;

mod usual;

pub(crate) use usual::price;

/// The longest side of the drawing on a phone, in pixels. Older phones hold no larger picture, and
/// the drawing of a large town would fill 36 MB on the others.
const MOST_ON_A_PHONE: u32 = 2048;
/// A driver who stops this near a shop, a bar or a bank was there, in metres.
const AT_THE_DOOR: f32 = 12.0;
/// A client who gets off within this distance is where he wanted to go, in metres.
const WITH_CLIENT: f32 = 16.0;
/// A bike slower than this stops, in metres per second. The client gets off a little later.
const STOPS: f32 = 1.0;
/// The driver learns the road under him after this many metres.
const LEARNS_EVERY: f32 = 2.0;
/// The game writes the ridden roads no more often than this, in seconds.
const SAVES_EVERY: f32 = 3.0;

/// Where the small map lies on the screen, for whatever must stay beside it.
#[derive(Resource, Debug, Clone, Copy, Default, PartialEq)]
pub(crate) struct SmallMapArea(pub Rect);

/// What the driver found, and the point that the player picked.
#[derive(Resource, Debug, Default)]
pub struct Found(pub Known);

#[derive(Resource)]
struct Store(pub(super) Arc<dyn TextStore>);

/// The map, small or over the whole screen.
#[derive(Component)]
struct Plate;

/// What lies over the map only when it covers the screen.
#[derive(Component)]
struct Over;

/// A part of the screen on top of the large map, where a finger does not touch the map.
#[derive(Component)]
struct OnTop;

/// The cross in the middle, for a player without a pointer.
#[derive(Component)]
struct Aim;

/// The name of the street with this number.
#[derive(Component)]
struct StreetName(usize);

/// The words on the large map.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
enum Says {
    Paused,
    Help,
    Me,
    Bike,
    Client,
    Asked,
    Picked,
    Visited,
    RepairShop,
    Washer,
    Counter,
    Home,
    Room,
    Shop,
    Bar,
    Bank,
    Ridden,
    Usual,
    Resume,
}

impl Says {
    fn words(self, page: &Spoken) -> &'static str {
        let (french, english) = match self {
            Self::Paused => ("En pause", "Paused"),
            Self::Help => ("Touche la carte pour choisir un point", "Tap the map to pick a point"),
            Self::Me => ("Moi", "Me"),
            Self::Bike => ("Ma moto", "My bike"),
            Self::Client => ("Le client va ici", "Client goes here"),
            Self::Asked => ("Quelqu'un veut aller ici", "Someone wants to go here"),
            Self::Picked => ("Mon point", "My point"),
            Self::Visited => ("Déjà visité", "Visited"),
            Self::Washer => ("Lavage moto", "Bike wash"),
            Self::RepairShop => ("Garage", "Repair shop"),
            Self::Counter => ("Kiosque", "Kiosk"),
            Self::Home => ("Maison", "Home"),
            Self::Room => ("Chambre pour la nuit", "Room for the night"),
            Self::Shop => ("Boutique", "Shop"),
            Self::Bar => ("Bar", "Bar"),
            Self::Bank => ("Banque", "Bank"),
            Self::Ridden => ("Route déjà prise", "Ridden road"),
            Self::Usual => ("Trajet normal, qui fait le prix", "Normal way, which sets the price"),
            Self::Resume => ("Reprendre", "Resume"),
        };
        in_language(page.0, french, english)
    }
}

/// Shows the map, and remembers between two starts what the driver found.
pub struct MiniMapPlugin {
    store: Arc<dyn TextStore>,
}

impl MiniMapPlugin {
    /// The plugin that keeps what the driver found in `store`.
    pub fn new(store: impl TextStore) -> Self {
        Self { store: Arc::new(store) }
    }
}

impl Plugin for MiniMapPlugin {
    fn build(&self, app: &mut App) {
        embedded_asset!(app, "mini_map/paper.wesl");
        app.add_plugins(UiMaterialPlugin::<Paper>::default())
            .init_resource::<Found>()
            .init_resource::<Journey>()
            .init_resource::<SmallMapArea>()
            .init_resource::<Large>()
            .init_resource::<country::Country>()
            .init_resource::<usual::Shown>()
            .insert_resource(Store(Arc::clone(&self.store)))
            .makes_ahead::<window::Drawn>()
            .on_each_map(MapStage::Before, || remember)
            .on_each_map(MapStage::Now, || build)
            .add_systems(Startup, build_over)
            .add_systems(OpenGame, remember.after(GoThere))
            .add_systems(
                Update,
                (
                    (learn, country::open, large::steer, draw_again, (fit, draw)).chain(),
                    (country::draw_next, river::follow, country::build, country::place)
                        .chain()
                        .after(draw),
                    (usual::draw_line, usual::draw_prices, nearby::come_and_go).after(draw),
                    save,
                    write,
                ),
            );
    }
}

/// Brings back what the driver knows about this map.
fn remember(store: Res<Store>, town: Res<Town>, mut found: ResMut<Found>) {
    let texts = Texts::from_text(&store.0.load().unwrap_or_default());
    found.0 = Known::from_text(texts.of(town.0.region));
}

/// Learns where the driver is, and where he stops.
fn learn(
    town: Res<Town>,
    (player, speed): (Player, Single<&LinearVelocity, With<Bike>>),
    clients: Query<&GoesTo>,
    trades: Query<&Trades>,
    mut found: ResMut<Found>,
    (mut stopped, mut learned): (Local<bool>, Local<Option<Vec2>>),
) {
    let at = player.place().translation.xz();
    // This asks every street of the town, so it waits until he is somewhere else.
    let elsewhere = learned.is_none_or(|last| last.distance(at) > LEARNS_EVERY);
    let asks = elsewhere || town.is_changed() || found.is_changed();
    let known = &mut found.bypass_change_detection().0;
    let mut new = false;
    if asks {
        *learned = Some(at);
        new = known.ride(&town.0, at.x, at.y);
    }
    let stops = speed.length() < STOPS;
    if stops && !std::mem::replace(&mut *stopped, stops) {
        let client = clients.iter().map(|to| to.0).find(|to| to.distance(at) < WITH_CLIENT);
        let counters = town.0.kiosk.into_iter().chain(town.0.repair_shops()).map(Vec2::from);
        let doors: Vec<_> = trades.iter().flat_map(Trades::places).chain(counters).collect();
        if let Some(place) = client.or_else(|| signs::visited(&doors, at, AT_THE_DOOR)) {
            new |= known.visit(place.into());
        }
    }
    *stopped = stops;
    if new {
        found.set_changed();
    }
}

/// What the game writes at once: how many shortcuts and places he found, and the picked point.
type Rare = (usize, usize, Option<(f32, f32)>);

/// Writes what the driver found: a road that he only rides, not at every metre. All of it is
/// written before he leaves the map.
fn save(
    time: Res<Time<Real>>,
    store: Res<Store>,
    (found, town, journey): (Res<Found>, Res<Town>, Res<Journey>),
    mut last: Local<Option<f32>>,
    (mut waits, mut kept): (Local<bool>, Local<Rare>),
) {
    let known = &found.0;
    let rare = (known.shortcuts(), known.visited().len(), known.picked());
    let at_once = std::mem::replace(&mut *kept, rare) != rare;
    let at_once = at_once || matches!(*journey, Journey::Leaves(..) | Journey::RidesOver(_));
    *waits |= found.is_changed() && !found.is_added();
    let now = time.elapsed_secs();
    if !*waits || !at_once && last.is_some_and(|last| now - last < SAVES_EVERY) {
        return;
    }
    (*waits, *last) = (false, Some(now));
    let all = Texts::from_text(&store.0.load().unwrap_or_default());
    let all = all.with(town.0.region, &found.0.to_text());
    if let Err(error) = store.0.save(&all.to_text()) {
        warn!("the map is not saved: {error}");
    }
}

/// The longest side that the drawing may have here, in pixels.
fn most(platform: Platform, chip: Option<u32>) -> u32 {
    let most = if platform == Platform::Phone { MOST_ON_A_PHONE } else { u32::MAX };
    most.min(chip.unwrap_or(u32::MAX))
}

/// Draws the ridden roads again, and the whole map when it is a new one or has one more shortcut. The whole map takes
/// longer than a frame, so another thread draws it.
fn draw_again(
    (town, found): (Res<Town>, Res<Found>),
    map: OfThisMap,
    (choice, chip): (Option<Res<QualityChoice>>, Option<Res<RenderDevice>>),
    mut papers: ResMut<Assets<Paper>>,
    mut images: ResMut<Assets<Image>>,
    mut drawn: Local<Option<(usize, usize)>>,
    mut sheet: Local<Option<Work<Image>>>,
) {
    if let Some(done) = sheet.take_if(|sheet| sheet.is_ready())
        && let Some(mut paper) = papers.get_mut(&map.0)
    {
        paper.sheet = images.add(done.finish());
    }
    let now = (found.0.shortcuts(), found.0.ridden().len());
    let before = drawn.replace(now);
    if town.is_changed() || before.is_none_or(|before| before.0 != now.0) {
        let (town, found) = (town.0.clone(), found.0.clone());
        let platform = choice.map_or_else(Platform::of_this_build, |choice| choice.platform);
        let most = most(platform, chip.map(|chip| chip.limits().max_texture_dimension_2d));
        *sheet = Some(Work::start(move || {
            paper::draw_at(paper::fine_within(most, &town), &town, &found)
        }));
    }
    if before.is_none_or(|before| before == now) {
        return;
    }
    let Some(mut paper) = papers.get_mut(&map.0) else { return };
    paper.ridden = images.add(paper::ridden(&town.0, &found.0));
}

#[cfg(test)]
mod tests;
