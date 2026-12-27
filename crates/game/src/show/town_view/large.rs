//! The large pictures of the detailed buildings. Each building shows a small one from its model at once. The
//! large ones come a few at a time, the nearest first, so that the memory for them does not grow with the town.

use std::sync::Arc;

use bevy::{
    asset::{LoadState, RenderAssetUsages},
    image::ImageLoaderSettings,
    prelude::*,
};

use super::mipmaps::Shrinking;

/// The large pictures that are still to come.
#[derive(Resource, Default)]
pub(super) struct LargePictures {
    /// The nearest last.
    asked: Vec<Asked>,
    /// The file, and the picture whose place it takes.
    coming: Vec<(Handle<Image>, Handle<Image>)>,
}

struct Asked {
    model: &'static str,
    shown: Handle<Image>,
    /// How far its building is.
    turn: f32,
}

impl LargePictures {
    /// The large picture of `model` takes the place of the one that its material shows.
    pub(super) fn ask(&mut self, model: &'static str, shown: Handle<Image>, turn: f32) {
        self.asked.retain(|it| it.shown != shown);
        self.asked.push(Asked { model, shown, turn });
        self.asked.sort_by(|one, other| other.turn.total_cmp(&one.turn));
    }
}

/// How many large pictures the game holds unpacked at the same time, 64 MB each: a quarter of the cores.
fn at_once() -> usize {
    std::thread::available_parallelism().map_or(1, |cores| cores.get() / 4).clamp(1, 4)
}

/// Loads the next ones once there is room.
pub(super) fn load(
    mut pictures: ResMut<LargePictures>,
    mut shrinking: ResMut<Shrinking>,
    assets: Res<AssetServer>,
) {
    if pictures.asked.is_empty() && pictures.coming.is_empty() {
        return;
    }
    let LargePictures { asked, coming } = &mut *pictures;
    coming.retain(|(file, shown)| {
        if matches!(assets.get_load_state(file), Some(LoadState::Failed(_))) {
            // The building keeps its small picture, and the log of the assets says why.
            shrinking.give_up(shown);
        }
        shrinking.works_on(shown)
    });
    // A building whose own copies are still in work comes later: it would lose them.
    while coming.len() < at_once()
        && let Some(next) = asked.iter().rposition(|it| !shrinking.works_on(&it.shown))
    {
        let Asked { model, shown, .. } = asked.remove(next);
        if matches!(&shown, Handle::Strong(shown) if Arc::strong_count(shown) == 1) {
            // The player is far from the last building with it.
            continue;
        }
        let file = assets
            .load_builder()
            .with_settings(|settings: &mut ImageLoaderSettings| {
                // The graphics card gets it only once it is squeezed.
                settings.asset_usage = RenderAssetUsages::MAIN_WORLD;
            })
            .load(format!("models/{model}.jpg"));
        shrinking.replace_with_large(shown.clone(), file.clone());
        coming.push((file, shown));
    }
}

#[cfg(test)]
mod tests {
    use std::time::{Duration, Instant};

    use bevy::image::{CompressedImageFormats, ImageLoader, ImagePlugin};

    use super::{
        super::{Veil, mipmaps},
        *,
    };

    fn app() -> App {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, AssetPlugin::default(), ImagePlugin::default()))
            .init_asset::<StandardMaterial>()
            .register_asset_loader(ImageLoader::new(CompressedImageFormats::NONE))
            .init_resource::<LargePictures>()
            .init_resource::<Shrinking>()
            .init_resource::<Veil>()
            .add_systems(Update, (load, mipmaps::shrink, mipmaps::show).chain());
        app
    }

    fn small(app: &mut App) -> Handle<Image> {
        app.world_mut().resource_mut::<Assets<Image>>().add(Image::default())
    }

    fn ask(app: &mut App, model: &'static str, shown: &Handle<Image>, turn: f32) {
        app.world_mut().resource_mut::<LargePictures>().ask(model, shown.clone(), turn);
    }

    #[test]
    fn a_few_come_at_a_time_and_one_without_a_file_keeps_its_small_picture() {
        let mut app = app();
        let lost: Vec<_> = (0..9).map(|_| small(&mut app)).collect();
        for shown in &lost {
            ask(&mut app, "building-nowhere-fine", shown, 1.0);
        }
        let there = small(&mut app);
        ask(&mut app, "building-yard-wall-fine", &there, 2.0);
        let start = Instant::now();
        loop {
            app.update();
            let pictures = app.world().resource::<LargePictures>();
            assert!(pictures.coming.len() <= at_once());
            if pictures.asked.is_empty() && pictures.coming.is_empty() {
                break;
            }
            assert!(start.elapsed() < Duration::from_secs(60), "the picture never loads");
            std::thread::sleep(Duration::from_millis(5));
        }
        let images = app.world().resource::<Assets<Image>>();
        let shown = images.get(&there).unwrap();
        assert_eq!((shown.width(), shown.texture_descriptor.mip_level_count), (2_048, 12));
        assert!(lost.iter().all(|it| images.get(it).unwrap().width() == 1));
    }

    #[test]
    fn the_nearest_comes_first() {
        let mut app = app();
        let shown = [30.0, 10.0, 20.0].map(|turn| (small(&mut app), turn));
        for (shown, turn) in &shown {
            ask(&mut app, "building-yard-wall-fine", shown, *turn);
        }
        let turns = app.world().resource::<LargePictures>().asked.iter().map(|it| it.turn);
        assert_eq!(turns.collect::<Vec<_>>(), [30.0, 20.0, 10.0]);
        app.update();
        let coming = &app.world().resource::<LargePictures>().coming;
        assert_eq!(coming[0].1, shown[1].0);
    }

    #[test]
    fn nobody_waits_for_the_picture_of_a_building_that_is_gone() {
        let mut app = app();
        let shown = small(&mut app);
        ask(&mut app, "building-yard-wall-fine", &shown, 1.0);
        drop(shown);
        app.update();
        let pictures = app.world().resource::<LargePictures>();
        assert!(pictures.asked.is_empty() && pictures.coming.is_empty());
    }
}
