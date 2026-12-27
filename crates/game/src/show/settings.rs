//! What the player chose and the game keeps between starts: the camera, the language of the menus,
//! which thumb steers, the dashboard, the volumes, the detail of the models, the sharpness of the
//! picture, whether a gamepad shakes and who shifts the gears. The picture quality and the look speed have their own stores.

use std::sync::Arc;

use benskin_sim::story::Language;
use bevy::prelude::*;

use crate::{
    camera::CameraMode,
    dashboard::Dashboard,
    finish::ModelDetail,
    gearbox::{self, ManualGears},
    ports::TextStore,
    shake::Shakes,
    smaller_picture::Sharpness,
    sound::Volumes,
    touch::Halves,
};

pub(crate) use crate::look::beside;
pub use crate::speech::Spoken;

/// How the saved text says that the player shifts the gears.
const MANUAL: &str = "manual";

/// What the store holds.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
struct Saved {
    camera: CameraMode,
    language: Spoken,
    halves: Halves,
    dashboard: Dashboard,
    volumes: Volumes,
    detail: ModelDetail,
    shakes: Shakes,
    gears: ManualGears,
    sharpness: Sharpness,
}

impl Saved {
    /// One line for each choice.
    fn to_text(self) -> String {
        let language = match self.language.0 {
            Language::Fr => "fr",
            Language::En => "en",
        };
        let camera = self.camera.name();
        let (swapped, dashboard) = (self.halves.swapped, self.dashboard.to_text());
        let volumes = self.volumes.to_text();
        let detail = [("relief", self.detail.relief), ("round-shapes", self.detail.round)]
            .into_iter()
            .filter_map(|(name, choice)| choice.map(|on| format!("{name} {on}\n")))
            .collect::<String>();
        let gears = if self.gears.0 { MANUAL } else { "automatic" };
        format!(
            "camera {camera}\nlanguage {language}\nthumbs-swapped {swapped}\n{dashboard}{volumes}{detail}vibration {}\ngears {gears}\nsharpness {}\n",
            self.shakes.0, self.sharpness.0
        )
    }

    /// Reads the lines it knows. A choice that is missing or unreadable keeps its first value, so
    /// that an older or newer version of the game can read the same text.
    fn from_text(text: &str) -> Self {
        let mut saved = Self::default();
        for (choice, value) in text.lines().filter_map(|line| line.trim().split_once(' ')) {
            match (choice, value) {
                ("camera", name) => saved.camera = CameraMode::from_name(name).unwrap_or_default(),
                ("language", "fr") => saved.language = Spoken(Language::Fr),
                ("language", "en") => saved.language = Spoken(Language::En),
                ("thumbs-swapped", value) => saved.halves.swapped = value == "true",
                // Without a line, the quality decides.
                ("relief", value) => saved.detail.relief = value.parse().ok(),
                ("round-shapes", value) => saved.detail.round = value.parse().ok(),
                // A phone never offers them, whatever a copied text says.
                ("gears", value) => saved.gears = ManualGears(value == MANUAL && gearbox::OFFERED),
                ("sharpness", value) => {
                    saved.sharpness = Sharpness::from_text(value).unwrap_or_default();
                }
                ("vibration", value) => saved.shakes = Shakes(value != "false"),
                (name, value) => {
                    saved.dashboard.read(name, value);
                    saved.volumes.read(name, value);
                }
            }
        }
        saved
    }
}

#[derive(Resource)]
struct Store(Arc<dyn TextStore>);

/// Loads what the player chose at the last start, and saves each change.
pub struct SettingsPlugin {
    store: Arc<dyn TextStore>,
}

impl SettingsPlugin {
    /// The plugin that keeps the choices in `store`.
    pub fn new(store: impl TextStore) -> Self {
        Self { store: Arc::new(store) }
    }
}

impl Plugin for SettingsPlugin {
    fn build(&self, app: &mut App) {
        let saved = self.store.load().map(|text| Saved::from_text(&text)).unwrap_or_default();
        app.insert_resource(saved.camera)
            .insert_resource(saved.language)
            .insert_resource(saved.halves)
            .insert_resource(saved.dashboard)
            .insert_resource(saved.volumes)
            .insert_resource(saved.detail)
            .insert_resource(saved.shakes)
            .insert_resource(saved.gears)
            .insert_resource(saved.sharpness)
            .insert_resource(Store(Arc::clone(&self.store)))
            .add_systems(Last, save);
    }
}

/// Saves when a choice changes, wherever it changed: on the settings page, by a key or a pinch.
fn save(
    (camera, language, halves): (Res<CameraMode>, Res<Spoken>, Res<Halves>),
    (dashboard, volumes, detail): (Res<Dashboard>, Res<Volumes>, Res<ModelDetail>),
    (shakes, gears, sharpness): (Res<Shakes>, Res<ManualGears>, Res<Sharpness>),
    store: Res<Store>,
    mut before: Local<Option<Saved>>,
) {
    let now = Saved {
        camera: *camera,
        language: *language,
        halves: *halves,
        dashboard: *dashboard,
        volumes: *volumes,
        detail: *detail,
        shakes: *shakes,
        gears: *gears,
        sharpness: *sharpness,
    };
    let known = before.replace(now);
    if known.is_none_or(|known| known == now) {
        return;
    }
    if let Err(error) = store.0.save(&now.to_text()) {
        warn!("the settings are not saved: {error}");
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::adapters::MemoryStore;

    fn start(store: &MemoryStore) -> App {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, SettingsPlugin::new(store.clone())));
        app.update();
        app
    }

    #[test]
    fn the_choices_come_back_at_the_next_start() {
        let store = MemoryStore::default();
        let mut app = start(&store);
        app.insert_resource(CameraMode::Above);
        app.insert_resource(Spoken(Language::En));
        app.insert_resource(Halves { swapped: true });
        app.insert_resource(Dashboard { faces: false, ..default() });
        let volumes = Volumes { effects: 0.75, street: 0.0, radio: 0.25 };
        app.insert_resource(volumes);
        let detail = ModelDetail { relief: Some(false), round: None };
        app.insert_resource(detail);
        app.insert_resource(Shakes(false));
        app.update();

        let next = start(&store);
        assert_eq!(*next.world().resource::<CameraMode>(), CameraMode::Above);
        assert_eq!(*next.world().resource::<Spoken>(), Spoken(Language::En));
        assert!(next.world().resource::<Halves>().swapped);
        assert!(!next.world().resource::<Dashboard>().faces);
        assert_eq!(*next.world().resource::<Volumes>(), volumes);
        assert_eq!(*next.world().resource::<ModelDetail>(), detail);
        assert_eq!(*next.world().resource::<Shakes>(), Shakes(false));
    }

    #[test]
    fn the_gears_stay_manual_at_the_next_start() {
        let store = MemoryStore::default();
        let mut app = start(&store);
        assert_eq!(*app.world().resource::<ManualGears>(), ManualGears(false));
        app.insert_resource(ManualGears(true));
        app.update();
        assert_eq!(*start(&store).world().resource::<ManualGears>(), ManualGears(true));
    }

    #[test]
    fn the_sharpness_stays_at_the_next_start_and_a_damaged_one_is_full() {
        let store = MemoryStore::default();
        let mut app = start(&store);
        app.insert_resource(Sharpness(67));
        app.update();
        assert_eq!(*start(&store).world().resource::<Sharpness>(), Sharpness(67));
        assert_eq!(Saved::from_text("sharpness 3\n").sharpness, Sharpness(100));
    }

    #[test]
    fn a_start_without_a_change_saves_nothing() {
        let store = MemoryStore::default();
        start(&store).update();
        assert_eq!(store.load(), None);
    }

    #[test]
    fn a_damaged_text_keeps_the_choices_that_it_can_read() {
        let saved = Saved::from_text("camera drone\nlanguage en\n\nnoise\nvolume 7\n");
        assert_eq!(saved, Saved { language: Spoken(Language::En), ..Saved::default() });
    }

    #[test]
    fn both_ends_of_a_list_meet() {
        assert_eq!(beside(&[1, 2, 3], 3, true), 1);
        assert_eq!(beside(&[1, 2, 3], 1, false), 3);
        assert_eq!(beside(&[1, 2, 3], 2, false), 1);
    }
}
