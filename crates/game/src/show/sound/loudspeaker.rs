//! The way from a sound to the loudspeaker, on Linux. Everywhere else the engine does this itself.
//!
//! The engine opens the loudspeaker before the first picture and waits for it. On Linux, PipeWire sometimes
//! waits for a thread of its own that never ends, and then the game never starts. Here, another thread opens
//! the loudspeaker, and the game is silent until it is there.

use std::{
    sync::mpsc::{Receiver, Sender, channel},
    thread,
    time::{Duration, Instant},
};

use bevy::{
    app::PluginGroupBuilder,
    audio::{AudioLoader, AudioPlugin, Decodable, PlaybackMode},
    platform::cell::SyncCell,
    prelude::*,
};
use rodio::{DeviceSinkBuilder, MixerDeviceSink, Player, Source};

/// A loudspeaker that is not there after this long never comes, so another thread tries again.
const PATIENCE: Duration = Duration::from_secs(4);
/// So many threads try, one after the other.
const TRIES: u8 = 3;

/// The plugins of the engine, with a loudspeaker that nobody waits for.
pub(crate) fn without_waiting(engine: PluginGroupBuilder) -> PluginGroupBuilder {
    engine.disable::<AudioPlugin>().add(LoudspeakerPlugin)
}

struct LoudspeakerPlugin;

impl Plugin for LoudspeakerPlugin {
    fn build(&self, app: &mut App) {
        app.init_asset::<AudioSource>()
            .init_asset_loader::<AudioLoader>()
            .insert_resource(Loudspeaker::Opens(SyncCell::new(Opening::new(open))))
            .add_systems(PostUpdate, (listen, begin, end).chain());
    }
}

/// Where the sounds go.
#[derive(Resource)]
enum Loudspeaker {
    Opens(SyncCell<Opening<MixerDeviceSink>>),
    Plays(MixerDeviceSink),
    /// This computer has none.
    Missing,
}

fn open() -> Option<MixerDeviceSink> {
    let mut sink = DeviceSinkBuilder::open_default_sink()
        .inspect_err(|error| warn!("no loudspeaker: {error}"))
        .ok()?;
    sink.log_on_drop(false);
    Some(sink)
}

/// Threads that open something, which may take for ever.
struct Opening<T> {
    open: fn() -> Option<T>,
    tell: Sender<Option<T>>,
    told: Receiver<Option<T>>,
    since: Instant,
    tries: u8,
}

/// What the threads have said until now.
#[derive(Debug, PartialEq)]
enum Answer<T> {
    Waits,
    Open(T),
    Missing,
}

impl<T: Send + 'static> Opening<T> {
    fn new(open: fn() -> Option<T>) -> Self {
        let (tell, told) = channel();
        let mut new = Self { open, tell, told, since: Instant::now(), tries: 0 };
        new.try_once();
        new
    }

    fn try_once(&mut self) {
        let (open, tell) = (self.open, self.tell.clone());
        self.tries += 1;
        self.since = Instant::now();
        // Nobody listens any more when an earlier try came late.
        let work = move || drop(tell.send(open()));
        if let Err(error) = thread::Builder::new().name("loudspeaker".into()).spawn(work) {
            warn!("no thread for the loudspeaker: {error}");
        }
    }

    fn look(&mut self, now: Instant) -> Answer<T> {
        match self.told.try_recv() {
            Ok(Some(open)) => return Answer::Open(open),
            Ok(None) => return Answer::Missing,
            Err(_) => {}
        }
        if now.saturating_duration_since(self.since) < PATIENCE {
            return Answer::Waits;
        }
        if self.tries == TRIES {
            warn!("the loudspeaker never answered: the game stays silent");
            return Answer::Missing;
        }
        warn!("the loudspeaker does not answer: another thread tries again");
        self.try_once();
        Answer::Waits
    }
}

fn listen(mut loudspeaker: ResMut<Loudspeaker>) {
    let Loudspeaker::Opens(opening) = loudspeaker.bypass_change_detection() else { return };
    match opening.get().look(Instant::now()) {
        Answer::Waits => {}
        Answer::Open(sink) => *loudspeaker = Loudspeaker::Plays(sink),
        Answer::Missing => *loudspeaker = Loudspeaker::Missing,
    }
}

type Asked = (Entity, &'static AudioPlayer, &'static PlaybackSettings);

/// Plays each new sound once its file is there. Of the settings, the game uses these: how it ends, volume, speed
/// and pause.
fn begin(
    mut commands: Commands,
    loudspeaker: Res<Loudspeaker>,
    files: Res<Assets<AudioSource>>,
    asked: Query<Asked, Without<AudioSink>>,
) {
    let Loudspeaker::Plays(loudspeaker) = &*loudspeaker else { return };
    for (entity, player, settings) in &asked {
        let Some(file) = files.get(&player.0) else { continue };
        let voice = Player::connect_new(loudspeaker.mixer());
        // A paused sound must not start before it knows that.
        voice.pause();
        if matches!(settings.mode, PlaybackMode::Loop) {
            voice.append(file.decoder().repeat_infinite());
        } else {
            voice.append(file.decoder());
        }
        let mut sink = AudioSink::new(voice);
        sink.set_speed(settings.speed);
        sink.set_volume(settings.volume);
        if !settings.paused {
            sink.play();
        }
        commands.entity(entity).insert(sink);
    }
}

fn end(mut commands: Commands, playing: Query<(Entity, &AudioSink, &PlaybackSettings)>) {
    for (entity, sink, settings) in &playing {
        match settings.mode {
            PlaybackMode::Despawn if sink.empty() => commands.entity(entity).despawn(),
            PlaybackMode::Remove if sink.empty() => {
                commands.entity(entity).remove::<(AudioPlayer, AudioSink, PlaybackSettings)>();
            }
            _ => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn never() -> Option<u8> {
        loop {
            thread::park();
        }
    }

    fn answer(opening: &mut Opening<u8>) -> Answer<u8> {
        let until = Instant::now() + Duration::from_secs(20);
        while Instant::now() < until {
            let answer = opening.look(opening.since);
            if answer != Answer::Waits {
                return answer;
            }
            thread::sleep(Duration::from_millis(1));
        }
        Answer::Waits
    }

    #[test]
    fn the_loudspeaker_comes_when_it_is_open() {
        assert_eq!(answer(&mut Opening::new(|| Some(7))), Answer::Open(7));
        assert_eq!(answer(&mut Opening::new(|| None)), Answer::Missing);
    }

    #[test]
    fn a_loudspeaker_that_never_opens_is_tried_again_and_then_given_up() {
        let mut opening = Opening::new(never);
        for tries in 1..TRIES {
            assert_eq!((opening.look(opening.since), opening.tries), (Answer::Waits, tries));
            assert_eq!(opening.look(opening.since + PATIENCE), Answer::Waits);
        }
        assert_eq!(opening.look(opening.since + PATIENCE), Answer::Missing);
    }

    #[test]
    fn the_second_try_can_bring_it() {
        let mut opening = Opening::new(never);
        opening.open = || Some(7);
        assert_eq!(opening.look(opening.since + PATIENCE), Answer::Waits);
        assert_eq!(answer(&mut opening), Answer::Open(7));
    }
}
