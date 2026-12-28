//! What the player hears. Anything in the game asks for a sound with the message [`Heard`].
//!
//! [`ride`] turns what happens to the bike into sounds, `crashes` the hits, and `cries` the fright of
//! those who hear them. [`street`] plays the ones that never stop:
//! the engine, the street, the weather and the radio of the bars. [`water`] says how loud the rivers
//! and the sea are.

use std::time::Duration;

use bevy::{audio::Volume, prelude::*, window::AppLifecycle};

use crate::{
    bike::Bike,
    seeds::{Behaviour, Dice, Seeds},
    settings_page::Page,
};

mod crashes;
mod cries;
mod list;
#[cfg(target_os = "linux")]
pub(crate) mod loudspeaker;
pub mod ride;
pub mod street;
mod volumes;
mod water;

pub use list::{Group, Sound};
use list::{TUNE_LEVEL, TUNES};
pub use volumes::Volumes;

/// A sound with a place is half as loud this far from the bike, in metres.
const HALF_AS_LOUD: f32 = 8.0;
/// Below this volume nobody hears a sound, so it does not play.
const SILENT: f32 = 0.02;
/// No more short sounds than this play at once.
const MOST_AT_ONCE: usize = 10;
/// A short sound is gone after this long, also on a computer without a loudspeaker, in seconds.
const LONGEST_SHORT: f32 = 6.0;
/// How far the pitch of the same sound varies from one time to the next.
const VARIES: f32 = 0.06;

/// Plays a short sound once.
#[derive(Message, Debug, Clone, Copy, PartialEq)]
pub struct Heard {
    /// What the player hears.
    pub sound: Sound,
    /// Where it comes from. Without a place, it is on the bike.
    pub from: Option<Vec3>,
    /// How strong it is, from 0 to 1.
    pub strength: f32,
    /// How high it sounds: 1 for the file as it is, and less for something heavier.
    pub pitch: f32,
}

impl Heard {
    /// At full strength, on the bike of the player.
    #[must_use]
    pub fn here(sound: Sound) -> Self {
        Self { sound, from: None, strength: 1.0, pitch: 1.0 }
    }

    /// At full strength, from this place on the map.
    #[must_use]
    pub fn from(sound: Sound, place: Vec3) -> Self {
        Self { from: Some(place), ..Self::here(sound) }
    }

    /// The same sound, softer.
    #[must_use]
    pub fn with_strength(self, strength: f32) -> Self {
        Self { strength: strength.clamp(0.0, 1.0), ..self }
    }

    /// The same sound, higher or deeper.
    #[must_use]
    pub fn with_pitch(self, pitch: f32) -> Self {
        Self { pitch: pitch.clamp(0.5, 2.0), ..self }
    }

    /// How loud it is for someone at `ear`.
    fn volume(&self, ear: Vec3, volumes: &Volumes) -> f32 {
        let near = self.from.map_or(1.0, |place| nearness(place.distance(ear)));
        self.sound.level() * self.strength * near * volumes.of(self.sound.group())
    }
}

/// How much of a sound arrives from this distance, in metres: from 1 to almost 0.
fn nearness(distance: f32) -> f32 {
    1.0 / (1.0 + (distance / HALF_AS_LOUD).powi(2))
}

/// The files, loaded before the first ride so that no sound comes late. A tune of the radio is
/// large, so it has no place here and loads when a bar is close.
#[derive(Resource)]
struct Files(Vec<Option<Handle<AudioSource>>>);

impl Files {
    fn of(&self, sound: Sound, assets: &AssetServer) -> Handle<AudioSource> {
        self.0[sound as usize].clone().unwrap_or_else(|| sound.load(assets))
    }
}

/// A short sound, and how many seconds it has left at most.
#[derive(Component, Debug)]
pub struct Short {
    /// What it plays.
    pub sound: Sound,
    left: f32,
}

/// Whether the game is silent: the ride is paused, or the game is not on the screen.
#[derive(Resource, Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Quiet {
    paused: bool,
    away: bool,
}

impl Quiet {
    fn now(self) -> bool {
        self.paused || self.away
    }
}

/// Plays the sounds of the game.
pub struct SoundPlugin;

impl Plugin for SoundPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Volumes>()
            .init_resource::<Quiet>()
            .init_resource::<Seeds>()
            .add_message::<Heard>()
            .add_message::<AppLifecycle>()
            .add_plugins((
                ride::RideSoundsPlugin,
                crashes::CrashSoundsPlugin,
                cries::CriesPlugin,
                street::StreetSoundsPlugin,
                water::WaterSoundsPlugin,
            ))
            .add_systems(Startup, load)
            .add_systems(Update, (play, hush, end_short_sounds).chain());
    }
}

fn load(mut commands: Commands, assets: Res<AssetServer>) {
    let files = Sound::ALL.map(|sound| (!TUNES.contains(&sound)).then(|| sound.load(&assets)));
    commands.insert_resource(Files(files.into()));
}

fn play(
    mut commands: Commands,
    (files, assets): (Res<Files>, Res<AssetServer>),
    volumes: Res<Volumes>,
    bike: Option<Single<&Transform, With<Bike>>>,
    playing: Query<(), With<Short>>,
    mut heard: MessageReader<Heard>,
    (seeds, mut dice): (Res<Seeds>, Local<Dice>),
) {
    let ear = bike.map_or(Vec3::ZERO, |bike| bike.translation);
    let dice = dice.of(seeds.of(Behaviour::Sounds));
    let mut free = MOST_AT_ONCE.saturating_sub(playing.iter().len());
    for heard in heard.read() {
        let volume = heard.volume(ear, &volumes);
        if volume < SILENT || free == 0 {
            continue;
        }
        free -= 1;
        commands.spawn((
            Short { sound: heard.sound, left: LONGEST_SHORT },
            AudioPlayer(files.of(heard.sound, &assets)),
            PlaybackSettings::DESPAWN
                .with_volume(Volume::Linear(volume))
                .with_speed(heard.pitch * (1.0 + VARIES * (2.0 * dice.f32() - 1.0))),
        ));
    }
}

/// Stops every sound while the ride is paused, and while the player looks at another app. A phone
/// would go on playing the engine. A player who sets a volume hears it at once.
fn hush(
    clock: Res<Time<Virtual>>,
    page: Option<Res<Page>>,
    mut lifecycle: MessageReader<AppLifecycle>,
    mut quiet: ResMut<Quiet>,
    shorts: Query<&AudioSink, With<Short>>,
) {
    let away = lifecycle.read().fold(quiet.away, |_, state| {
        matches!(state, AppLifecycle::WillSuspend | AppLifecycle::Suspended)
    });
    let tries = page.is_some_and(|page| page.tries().is_some());
    quiet.set_if_neq(Quiet { paused: clock.is_paused() && !tries, away });
    for sink in &shorts {
        if quiet.now() {
            sink.pause();
        } else if sink.is_paused() {
            sink.play();
        }
    }
}

fn end_short_sounds(
    mut commands: Commands,
    time: Res<Time>,
    mut shorts: Query<(Entity, &mut Short)>,
) {
    for (entity, mut short) in &mut shorts {
        short.left -= time.delta_secs();
        if short.left <= 0.0 {
            commands.entity(entity).despawn();
        }
    }
}

/// Moves `value` towards `target`, most of the way in `within`.
fn ease(value: f32, target: f32, within: Duration, seconds: f32) -> f32 {
    value + (target - value) * (1.0 - (-3.0 * seconds / within.as_secs_f32()).exp())
}

#[cfg(test)]
mod tests {
    use bevy::audio::Decodable;

    use super::*;

    fn file(sound: Sound) -> AudioSource {
        let path = format!("{}/assets/sounds/{}.ogg", env!("CARGO_MANIFEST_DIR"), sound.name());
        AudioSource { bytes: std::fs::read(path).unwrap().into() }
    }

    #[test]
    fn each_sound_has_its_own_file_in_its_own_place() {
        for (at, sound) in Sound::ALL.into_iter().enumerate() {
            assert_eq!(at, sound as usize);
            assert!(file(sound).decoder().take(1_000).any(|sample| sample != 0.0), "{sound:?}");
        }
    }

    #[test]
    fn the_bars_play_every_tune_and_nothing_else() {
        for sound in Sound::ALL {
            assert_eq!(TUNES.contains(&sound), sound.name().starts_with("radio-"), "{sound:?}");
        }
    }

    /// A loop that ends too late or too early clicks each time it starts again.
    #[test]
    fn a_loop_joins_its_own_start() {
        for sound in Sound::ALL.into_iter().filter(|sound| street::LOOPS.contains(sound)) {
            let samples: Vec<f32> = file(sound).decoder().collect();
            let steps = || samples.windows(2).map(|pair| (pair[1] - pair[0]).abs());
            let largest = steps().fold(0.0, f32::max);
            let join = (samples[0] - samples[samples.len() - 1]).abs();
            assert!(join <= largest, "{sound:?}: {join} at the join, {largest} elsewhere");
        }
    }

    #[test]
    fn a_far_sound_is_softer_and_a_muted_group_is_silent() {
        let volumes = Volumes::default();
        let bark = |x: f32| Heard::from(Sound::DogBark, Vec3::X * x).volume(Vec3::ZERO, &volumes);
        assert!(bark(1.0) > 1.9 * bark(HALF_AS_LOUD) - 0.1 && bark(200.0) < SILENT);
        let muted = Volumes { effects: 0.0, ..volumes };
        assert_eq!(Heard::here(Sound::HornShort).volume(Vec3::ZERO, &muted), 0.0);
    }

    fn app() -> App {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, AssetPlugin::default()))
            .init_asset::<AudioSource>()
            .init_resource::<Volumes>()
            .init_resource::<Quiet>()
            .init_resource::<Seeds>()
            .add_message::<Heard>()
            .add_message::<AppLifecycle>()
            .add_systems(Startup, load)
            .add_systems(Update, (play, hush, end_short_sounds).chain());
        app.update();
        app
    }

    fn playing(app: &mut App) -> usize {
        app.world_mut().query::<&Short>().iter(app.world()).count()
    }

    #[test]
    fn many_hits_at_once_never_pile_up() {
        let mut app = app();
        for _ in 0..50 {
            app.world_mut().write_message(Heard::here(Sound::HitLight));
        }
        app.update();
        assert_eq!(playing(&mut app), MOST_AT_ONCE);
    }

    #[test]
    fn without_a_loudspeaker_a_short_sound_still_ends() {
        let mut app = app();
        app.world_mut().write_message(Heard::here(Sound::HitLight));
        app.update();
        assert_eq!(playing(&mut app), 1);
        app.insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(Duration::from_millis(
            200,
        )));
        (0..40).for_each(|_| app.update());
        assert_eq!(playing(&mut app), 0);
    }

    #[test]
    fn the_game_is_quiet_during_a_pause_and_behind_another_app() {
        let mut app = app();
        let quiet = |app: &App| app.world().resource::<Quiet>().now();
        assert!(!quiet(&app));
        app.world_mut().resource_mut::<Time<Virtual>>().pause();
        app.update();
        assert!(quiet(&app));
        app.world_mut().resource_mut::<Time<Virtual>>().unpause();
        for (state, silent) in [
            (AppLifecycle::WillSuspend, true),
            (AppLifecycle::Suspended, true),
            (AppLifecycle::WillResume, false),
            (AppLifecycle::Running, false),
        ] {
            app.world_mut().write_message(state);
            app.update();
            assert_eq!(quiet(&app), silent, "{state:?}");
        }
    }
}
