//! The picture mode: the ride stops, and the player flies the camera around it and takes pictures.
//!
//! Everything that moves in the street follows the clock of the ride, so it all stands still. The
//! camera moves with the real time. It goes neither through a wall nor far from the ride, because
//! the street is only built around the bike.
//!
//! Only the desktop game has this mode: neither the browser version nor the Android app adds it.

use std::path::PathBuf;

use bevy::{
    prelude::*,
    render::view::screenshot::{Screenshot, ScreenshotCaptured},
};

use crate::settings_page::Page;

mod album;
mod bar;
mod flight;
mod hands;

pub(crate) use album::Album;
pub use album::{platform_folder, platform_offers};
use flight::Flight;
use hands::Drag;

/// How long the game says where the picture is, in seconds.
const TOLD_SECONDS: f32 = 5.0;

/// Whether the player takes pictures now.
pub(crate) fn takes_pictures(page: Option<Res<Page>>) -> bool {
    page.is_some_and(|page| page.takes_pictures())
}

/// What the player asks in the picture mode, beside moving the camera.
#[derive(Message, Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum PhotoAsk {
    Shoot,
    /// Hides the buttons, or shows them again.
    HideButtons,
}

/// How the picture mode looks now.
#[derive(Resource, Debug, Default)]
struct Studio {
    /// The camera, from the first frame of a visit.
    flight: Option<Flight>,
    hides_buttons: bool,
    /// This frame is the picture, so nothing lies over it.
    shoots: bool,
    news: Option<News>,
    /// How long the news still shows, in seconds.
    told: f32,
}

impl Studio {
    fn tell(&mut self, news: News) {
        self.news = Some(news);
        self.told = TOLD_SECONDS;
    }
}

/// What became of the last picture.
#[derive(Debug, Clone, PartialEq, Eq)]
enum News {
    Saved(PathBuf),
    Failed,
}

/// Lets the player stop the ride and take pictures. It needs `SettingsPagePlugin`, which reads the
/// presses.
pub struct PhotoPlugin {
    folder: PathBuf,
}

impl PhotoPlugin {
    /// The plugin that saves the pictures in `folder`.
    #[must_use]
    pub fn new(folder: PathBuf) -> Self {
        Self { folder }
    }
}

impl Plugin for PhotoPlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(Album(self.folder.clone()))
            .init_resource::<Drag>()
            .init_resource::<Studio>()
            .add_systems(Startup, bar::build)
            .add_systems(
                Update,
                (
                    open_or_leave,
                    (hands::hold, hands::fly).chain().run_if(takes_pictures),
                    answer,
                    bar::show,
                    bar::write,
                )
                    .chain(),
            );
    }
}

/// Starts each visit with its buttons, and without the mouse button of the ride.
fn open_or_leave(
    page: Res<Page>,
    mut was: Local<bool>,
    mut drag: ResMut<Drag>,
    mut studio: ResMut<Studio>,
) {
    if *was != page.takes_pictures() {
        *was = page.takes_pictures();
        *drag = Drag::default();
        *studio = Studio::default();
    }
}

/// Takes the picture, or hides the buttons.
fn answer(
    mut commands: Commands,
    mut asks: MessageReader<PhotoAsk>,
    time: Res<Time<Real>>,
    mut studio: ResMut<Studio>,
) {
    studio.shoots = false;
    studio.told -= time.delta_secs();
    if studio.told <= 0.0 {
        studio.news = None;
    }
    for ask in asks.read() {
        match ask {
            PhotoAsk::HideButtons => studio.hides_buttons = !studio.hides_buttons,
            PhotoAsk::Shoot => studio.shoots = true,
        }
    }
    if studio.shoots {
        commands.spawn(Screenshot::primary_window()).observe(keep);
    }
}

/// Puts the picture in the album.
fn keep(shot: On<ScreenshotCaptured>, album: Res<Album>, mut studio: ResMut<Studio>) {
    let news = match album::save(&album.0, &shot.image) {
        Ok(path) => News::Saved(path),
        Err(error) => {
            warn!("the picture is not saved: {error}");
            News::Failed
        }
    };
    studio.tell(news);
}
