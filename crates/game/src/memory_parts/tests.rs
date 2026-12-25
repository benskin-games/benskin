use bevy::{
    asset::RenderAssetUsages,
    audio::AudioSource,
    mesh::{Indices, PrimitiveTopology},
    render::render_resource::{Extent3d, TextureDimension, TextureFormat},
};

use super::*;
use crate::adapters::MemoryStore;

/// A game without a screen, with the texts of the question and of the answer.
fn game() -> (App, MemoryStore, MemoryStore) {
    let (asked, answer) = (MemoryStore::default(), MemoryStore::default());
    let mut app = App::new();
    app.init_resource::<Time<Real>>().add_plugins(MemoryPartsPlugin::new(|name| {
        if name == "memory-asked" { asked.clone() } else { answer.clone() }
    }));
    (app, asked, answer)
}

/// One frame, `millis` after the last one.
fn wait(app: &mut App, millis: u64) {
    app.world_mut().resource_mut::<Time<Real>>().advance_by(Duration::from_millis(millis));
    app.update();
}

#[test]
fn the_game_says_nothing_until_somebody_asks() {
    let (mut app, _, answer) = game();
    wait(&mut app, 1_000);
    wait(&mut app, 1_000);
    assert_eq!(answer.load(), None);
}

#[test]
fn the_answer_counts_each_kind_in_ram() {
    let (mut app, asked, answer) = game();
    let mut images = Assets::<Image>::default();
    let size = Extent3d { width: 4, height: 2, ..default() };
    let format = TextureFormat::Rgba8Unorm;
    let usage = RenderAssetUsages::default();
    images.add(Image::new_fill(size, TextureDimension::D2, &[0; 4], format, usage));
    let mut meshes = Assets::<Mesh>::default();
    meshes.add(
        Mesh::new(PrimitiveTopology::TriangleList, usage)
            .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, vec![[0.0_f32; 3]; 3])
            .with_inserted_indices(Indices::U16(vec![0, 1, 2])),
    );
    let mut sounds = Assets::<AudioSource>::default();
    sounds.add(AudioSource { bytes: vec![0; 50].into() });
    app.insert_resource(images).insert_resource(meshes).insert_resource(sounds);

    asked.save("7\n").unwrap();
    wait(&mut app, 0);
    wait(&mut app, 0);
    let expected = "asked 7\nram-textures 32\nram-models 42\nram-sounds 50\nend\n";
    assert_eq!(answer.load().as_deref(), Some(expected));
}

#[test]
fn each_question_gets_one_answer() {
    let (mut app, asked, answer) = game();
    let mut ask = |question: &str| {
        asked.save(question).unwrap();
        answer.save("").unwrap();
        wait(&mut app, 1_000);
        wait(&mut app, 0);
        answer.load().unwrap()
    };
    assert!(ask("1").starts_with("asked 1\n"));
    assert_eq!(ask("1"), "");
    assert!(ask("2").starts_with("asked 2\n"));
}

#[test]
fn the_answer_has_the_size_of_the_window_in_real_pixels() {
    let (mut app, asked, answer) = game();
    let mut window = Window::default();
    window.resolution.set_scale_factor(2.0);
    window.resolution.set_physical_resolution(1_736, 1_205);
    app.world_mut().spawn((window, PrimaryWindow));
    asked.save("4").unwrap();
    wait(&mut app, 0);
    wait(&mut app, 0);
    let text = answer.load().unwrap();
    assert!(text.ends_with("window-width 1736\nwindow-height 1205\nend\n"), "{text}");
}

#[test]
fn what_the_chip_holds_comes_after_what_is_in_ram() {
    let mut app = App::new();
    app.add_systems(Update, |ram: Ram| {
        let whole = Some(drawing::Whole { used: 9, reserved: 10 });
        let text = written("3", &ram, Some(Drawing { textures: 4, models: 3, whole }), None);
        let end =
            "graphics-textures 4\ngraphics-models 3\ngraphics-used 9\ngraphics-reserved 10\nend\n";
        assert!(text.ends_with(end), "{text}");
    });
    app.update();
}
