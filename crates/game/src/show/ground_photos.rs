//! Photos of real ground: asphalt, broken asphalt, earth, paving stones and grass. `ground.wesl`
//! takes the grain of the ground from them, and its colours from the palette.
//! `docs/reference/roads.md` lists them.

use benskin_sim::quality::Platform;
use bevy::prelude::*;

use crate::{photos::Album, quality::QualityChoice, view::Earth, wet::Wet};

/// The photos, in the order of the layers that `ground.wesl` reads.
const PHOTOS: [&str; 5] = ["asphalt", "broken-asphalt", "earth", "paving", "grass"];

/// The photos that the ground shows, or soon will.
#[derive(Resource)]
struct Photos(Album);

/// Loads the photos and gives them to the ground.
pub(crate) struct GroundPhotosPlugin;

impl Plugin for GroundPhotosPlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(Photos(Album::new("ground", &PHOTOS)))
            .add_systems(Update, show.run_if(resource_exists::<Assets<Image>>));
    }
}

fn show(
    choice: Option<Res<QualityChoice>>,
    assets: Option<Res<AssetServer>>,
    mut photos: ResMut<Photos>,
    earth: Res<Earth>,
    mut images: ResMut<Assets<Image>>,
    mut grounds: ResMut<Assets<Wet>>,
) {
    let Some(assets) = assets else { return };
    photos.0.ask(choice.map_or_else(Platform::of_this_build, |choice| choice.platform), &assets);
    let Some(picture) = photos.0.picture(&mut images) else { return };
    if let Some(mut ground) = grounds.get_mut(&earth.0) {
        ground.extension.photos = Some(images.add(picture));
        ground.extension.land.paving.alpha = 1.0;
    }
}
