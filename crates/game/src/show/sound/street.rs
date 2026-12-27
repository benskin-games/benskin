//! The sounds that never stop: the engine, the street, the rain, the wind, the water and the radio of
//! the bars.
//!
//! They all play from the start. Only their volume and their pitch follow the ride.

use std::{f32::consts::FRAC_PI_2, time::Duration};

use avian3d::prelude::LinearVelocity;
use benskin_sim::{
    gears,
    map::{BuildingKind, HALF_WIDTH, Life, Map},
    riding::TOP_SPEED,
};
use bevy::{audio::Volume, prelude::*};

use super::{
    Files, Group, Quiet, SILENT, Sound, TUNE_LEVEL, TUNES, Volumes, ease, nearness, water::Around,
};
use crate::{
    bar::AtTheBar,
    bike::{self, Bike, Controls, Fitted},
    gearbox::Gearbox,
    ground::Town,
    on_foot::OnFoot,
    settings_page::Page,
    town::Built,
    weather::Day,
};

/// The sounds that repeat for ever.
pub(super) const LOOPS: [Sound; 10] = [
    Sound::EngineLow,
    Sound::EngineMid,
    Sound::StreetDay,
    Sound::StreetMarket,
    Sound::StreetNight,
    Sound::Rain,
    Sound::Wind,
    Sound::RiverTorrent,
    Sound::RiverCalm,
    Sound::SeaWaves,
];

/// Turns of the engine in a minute: at rest, at full speed, and in each file.
const IDLE: f32 = 1_400.0;
const FASTEST: f32 = 8_500.0;
const LOW: f32 = 2_074.0;
const MID: f32 = 8_018.0;
/// Share of the turns that comes from the speed. The throttle gives the rest, so that the player
/// hears it at once.
const FROM_SPEED: f32 = 0.75;
/// Share of the loudness that the engine keeps at rest.
const AT_REST: f32 = 0.55;

/// The street goes from its day to its night between these hours.
const EVENING: (f32, f32) = (18.0, 19.5);
/// And back to its day between these: from 5:00 to 6:30.
const DAWN: (f32, f32) = (29.0, 30.5);
/// The market is heard this far from a street of traders, in metres.
const MARKET_HEARD: f32 = 40.0;
/// How much of the rain is heard under the umbrella.
const UNDER_CLOTH: f32 = 0.5;
/// Nobody looks for a radio further than this, in metres.
const RADIO_HEARD: f32 = 60.0;
/// The next tune loads this far from a bar, so that it is there once the player can hear it.
const RADIO_LOADS: f32 = 120.0;

/// How fast each sound follows the ride.
const ENGINE_FOLLOWS: Duration = Duration::from_millis(250);
const STREET_FOLLOWS: Duration = Duration::from_secs(3);
const WATER_FOLLOWS: Duration = Duration::from_secs(1);

/// What decides the sounds of this moment. Each number goes from 0 to 1.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
struct Scene {
    revs: f32,
    throttle: f32,
    speed: f32,
    night: f32,
    market: f32,
    rain: f32,
    /// Whether the driver and his client sit under an umbrella.
    sheltered: bool,
    /// The wind before a rain and in its first minute.
    gusts: f32,
}

/// How much of the time between two hours has passed, from 0 to 1.
fn passed((from, to): (f32, f32), hour: f32) -> f32 {
    ((hour - from) / (to - from)).clamp(0.0, 1.0)
}

/// Volume, before its place in the mix, and speed of a loop.
type Tone = (f32, f32);

impl Scene {
    fn of(speed: f32, throttle: f32, hour: f32, day: &Day, market: f32) -> Self {
        // Faster than the pace of a town, only the gears are heard.
        let share = speed.abs() / TOP_SPEED;
        let throttle = throttle.max(0.0);
        let rainfall = day.rainfall();
        Self {
            revs: gears::turns(speed) * FROM_SPEED + throttle * (1.0 - FROM_SPEED),
            throttle,
            speed: share.min(1.0),
            night: (passed(EVENING, hour) - passed(DAWN, hour)).clamp(0.0, 1.0),
            market,
            // A light rain is still heard.
            rain: if rainfall > 0.0 { 0.3 + 0.7 * rainfall } else { 0.0 },
            sheltered: false,
            gusts: day.wind(),
        }
    }

    /// The same with an engine that turns as fast as the player's gear makes it.
    fn in_gear(self, turns: f32) -> Self {
        Self { revs: turns * FROM_SPEED + self.throttle * (1.0 - FROM_SPEED), ..self }
    }

    fn tone(&self, sound: Sound) -> Tone {
        // Under a heavy rain, fewer people are outside.
        let people = 1.0 - 0.5 * self.rain;
        match sound {
            Sound::EngineLow | Sound::EngineMid => self.engine(sound),
            Sound::StreetDay => ((1.0 - self.night) * (1.0 - 0.7 * self.market) * people, 1.0),
            Sound::StreetMarket => (self.market * (1.0 - self.night) * people, 1.0),
            Sound::StreetNight => (self.night * people, 1.0),
            Sound::Rain => (self.rain * if self.sheltered { UNDER_CLOTH } else { 1.0 }, 1.0),
            Sound::Wind => {
                let ride = self.speed.powi(2);
                (ride.max(0.6 * self.gusts), 0.9 + 0.2 * self.speed)
            }
            _ => (0.0, 1.0),
        }
    }

    /// Both files play together, each at the pitch of these turns. The one whose own turns are
    /// closer is louder.
    fn engine(&self, sound: Sound) -> Tone {
        let turns = IDLE * (FASTEST / IDLE).powf(self.revs);
        let between = ((turns / LOW).ln() / (MID / LOW).ln()).clamp(0.0, 1.0) * FRAC_PI_2;
        let loud = AT_REST + (1.0 - AT_REST) * self.throttle;
        match sound {
            Sound::EngineLow => (between.cos() * loud, turns / LOW),
            _ => (between.sin() * loud, turns / MID),
        }
    }
}

/// How much of a market this place hears, from 0 to 1.
fn market_at(map: &Map, x: f32, z: f32) -> f32 {
    let trade = map.streets.iter().filter(|street| street.life == Life::Trade);
    let nearest =
        trade.map(|street| street.area(HALF_WIDTH).distance(x, z)).fold(f32::MAX, f32::min);
    (1.0 - nearest / MARKET_HEARD).max(0.0)
}

/// A sound that repeats, with its tone of this moment.
#[derive(Component, Debug)]
struct Loop {
    sound: Sound,
    tone: Tone,
}

/// The radio that the bars share: they all listen to the same station.
#[derive(Component, Debug, Default)]
struct Radio {
    /// The next tune, as a place in [`TUNES`].
    next: usize,
    volume: f32,
    /// Whether someone may soon hear it.
    wanted: bool,
}

pub(super) struct StreetSoundsPlugin;

impl Plugin for StreetSoundsPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, start.after(super::load))
            .add_systems(Update, (follow, (listen, change_the_tune).chain()).after(super::hush));
    }
}

fn start(mut commands: Commands, files: Res<Files>, assets: Res<AssetServer>) {
    for sound in LOOPS {
        commands.spawn((
            Name::new("Loop"),
            Loop { sound, tone: (0.0, 1.0) },
            AudioPlayer(files.of(sound, &assets)),
            PlaybackSettings::LOOP.with_volume(Volume::Linear(0.0)).paused(),
        ));
    }
    commands.spawn((Name::new("Radio"), Radio::default()));
}

type Rides = (&'static Transform, &'static LinearVelocity, &'static Fitted);

fn follow(
    time: Res<Time<Real>>,
    (controls, day, town): (Res<Controls>, Res<Day>, Res<Town>),
    (volumes, quiet, gearbox): (Res<Volumes>, Res<Quiet>, Option<Res<Gearbox>>),
    bike: Option<Single<Rides, With<Bike>>>,
    (walker, around): (Query<(), With<OnFoot>>, Res<Around>),
    mut loops: Query<(&mut Loop, Option<&mut AudioSink>)>,
) {
    let Some((place, velocity, fitted)) = bike.map(Single::into_inner) else { return };
    let speed = velocity.dot(bike::heading(place));
    let market = market_at(&town.0, place.translation.x, place.translation.z);
    let sheltered = fitted.0.shelters_from(day.weather()) && walker.is_empty();
    let scene = Scene::of(speed, controls.throttle, day.hour(), &day, market);
    let scene = Scene { sheltered, ..scene };
    let gear = gearbox.and_then(|gearbox| gearbox.0);
    let scene = gear.map_or(scene, |gear| scene.in_gear(gear.turns(speed)));
    let seconds = time.delta_secs();
    for (mut playing, sink) in &mut loops {
        let sound = playing.sound;
        let water = around.volume(sound);
        let within = match sound {
            _ if water.is_some() => WATER_FOLLOWS,
            Sound::EngineLow | Sound::EngineMid | Sound::Wind => ENGINE_FOLLOWS,
            _ => STREET_FOLLOWS,
        };
        let (volume, pitch) = water.map_or_else(|| scene.tone(sound), |volume| (volume, 1.0));
        let before = playing.tone;
        playing.tone =
            (ease(before.0, volume, within, seconds), ease(before.1, pitch, within, seconds));
        let Some(mut sink) = sink else { continue };
        let volume = playing.tone.0 * sound.level() * volumes.of(sound.group());
        set(&mut sink, volume, *quiet);
        sink.set_speed(playing.tone.1);
    }
}

/// A sound that nobody hears costs nothing.
fn set(sink: &mut AudioSink, volume: f32, quiet: Quiet) {
    sink.set_volume(Volume::Linear(volume));
    if quiet.now() || volume < SILENT {
        sink.pause();
    } else if sink.is_paused() {
        sink.play();
    }
}

/// Once a tune ends, its player goes away and the next one starts, if a bar is close. A tune that
/// nobody can hear is never loaded.
fn change_the_tune(
    mut commands: Commands,
    assets: Res<AssetServer>,
    radio: Single<(Entity, &mut Radio), Without<AudioPlayer>>,
) {
    let (entity, mut radio) = radio.into_inner();
    if !radio.wanted {
        return;
    }
    let tune = TUNES[radio.next];
    radio.next = (radio.next + 1) % TUNES.len();
    commands.entity(entity).insert((
        AudioPlayer(tune.load(&assets)),
        PlaybackSettings::REMOVE.with_volume(Volume::Linear(0.0)).paused(),
    ));
}

/// The nearest bar decides how loud the radio is, unless the player tries its volume.
fn listen(
    time: Res<Time<Real>>,
    page: Option<Res<Page>>,
    (volumes, quiet): (Res<Volumes>, Res<Quiet>),
    bike: Option<Single<&Transform, With<Bike>>>,
    buildings: Query<(&Built, &Transform), Without<Bike>>,
    visits: Query<&AtTheBar>,
    radio: Single<(&mut Radio, Option<&mut AudioSink>)>,
) {
    let Some(bike) = bike else { return };
    let bars = buildings.iter().filter(|(built, _)| built.0 == BuildingKind::Bar);
    let nearest =
        bars.map(|(_, bar)| bar.translation.distance(bike.translation)).fold(f32::MAX, f32::min);
    // Inside, the loudspeakers hang over his head, wherever the bike is.
    let nearest = if visits.iter().any(AtTheBar::is_inside) { 0.0 } else { nearest };
    let (mut radio, sink) = radio.into_inner();
    let tried = page.is_some_and(|page| page.tries() == Some(Group::Radio));
    let heard = if tried {
        1.0
    } else if nearest < RADIO_HEARD {
        nearness(nearest)
    } else {
        0.0
    };
    radio.wanted = tried || nearest < RADIO_LOADS;
    radio.volume = ease(radio.volume, heard, ENGINE_FOLLOWS, time.delta_secs());
    let Some(mut sink) = sink else { return };
    set(&mut sink, radio.volume * TUNE_LEVEL * volumes.of(Group::Radio), *quiet);
}

#[cfg(test)]
mod tests {
    use benskin_sim::{
        turbo,
        weather::{Sky, Weather},
    };

    use super::*;

    fn scene(speed: f32, throttle: f32, hour: f32, weather: Weather) -> Scene {
        Scene::of(speed, throttle, hour, &Day::under(Sky::always(weather)), 0.0)
    }

    #[test]
    fn the_engine_turns_faster_as_the_bike_does() {
        let turns = |speed, throttle| {
            let (_, pitch) = scene(speed, throttle, 12.0, Weather::Dry).tone(Sound::EngineLow);
            pitch * LOW
        };
        assert!((turns(0.0, 0.0) - IDLE).abs() < 1.0);
        assert!((turns(TOP_SPEED, 1.0) - FASTEST).abs() < 1.0);
        assert!(turns(turbo::TOP_SPEED, 1.0) > 1.1 * FASTEST, "the turbo is heard");
        assert!(turns(0.0, 1.0) > turns(0.0, 0.0), "the throttle alone is heard");
        assert!(turns(7.0, 1.0) < turns(12.0, 1.0));
    }

    #[test]
    fn one_engine_file_hands_over_to_the_other() {
        let volume = |speed, sound| scene(speed, 1.0, 12.0, Weather::Dry).tone(sound).0;
        assert_eq!(scene(0.0, 0.0, 12.0, Weather::Dry).tone(Sound::EngineMid).0, 0.0);
        assert!(volume(TOP_SPEED, Sound::EngineLow) < 0.01);
        assert!(volume(TOP_SPEED, Sound::EngineMid) > 0.99);
    }

    #[test]
    fn the_street_changes_at_night_and_in_the_rain() {
        let volume = |hour, weather, sound| scene(0.0, 0.0, hour, weather).tone(sound).0;
        assert_eq!(volume(12.0, Weather::Dry, Sound::StreetNight), 0.0);
        assert_eq!(volume(21.0, Weather::Dry, Sound::StreetDay), 0.0);
        assert_eq!(volume(21.0, Weather::Dry, Sound::StreetNight), 1.0);
        assert_eq!(volume(12.0, Weather::Dry, Sound::Rain), 0.0);
        assert_eq!(volume(12.0, Weather::Rain, Sound::Rain), 1.0);
        assert!(volume(12.0, Weather::Rain, Sound::StreetDay) < 1.0);
    }

    #[test]
    fn an_umbrella_softens_the_rain() {
        let bare = scene(0.0, 0.0, 12.0, Weather::Rain);
        let sheltered = Scene { sheltered: true, ..bare };
        let (soft, _) = sheltered.tone(Sound::Rain);
        assert!(soft > 0.0 && soft < bare.tone(Sound::Rain).0);
    }

    #[test]
    fn the_market_is_loud_among_the_traders_and_silent_far_away() {
        let map = Map::first(1);
        let trade = map.streets.iter().find(|street| street.life == Life::Trade).unwrap();
        assert_eq!(market_at(&map, trade.from.0, trade.from.1), 1.0);
        assert_eq!(market_at(&map, 5_000.0, 5_000.0), 0.0);
    }

    /// The tune that plays after the bike has stood this far from a bar, in metres.
    fn tune_at(distance: f32) -> Option<String> {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, AssetPlugin::default()))
            .init_asset::<AudioSource>()
            .init_resource::<Volumes>()
            .init_resource::<Quiet>()
            .add_systems(Update, (listen, change_the_tune).chain());
        app.world_mut().spawn((Bike, Transform::default()));
        app.world_mut().spawn((Built(BuildingKind::Bar), Transform::from_xyz(distance, 0.0, 0.0)));
        let radio = app.world_mut().spawn(Radio::default()).id();
        app.update();
        let player = app.world().get::<AudioPlayer>(radio)?;
        player.0.path().map(ToString::to_string)
    }

    #[test]
    fn a_tune_loads_only_when_a_bar_is_close() {
        assert_eq!(tune_at(RADIO_LOADS + 1.0), None);
        assert_eq!(tune_at(RADIO_LOADS - 1.0).as_deref(), Some("sounds/radio-bikutsi.ogg"));
    }
}
