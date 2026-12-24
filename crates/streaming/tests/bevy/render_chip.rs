//! The graphics chip through a render world that answers at once.

use std::collections::BTreeMap;

use benskin_streaming::{
    adapters::{
        render_chip::{Link, RenderChip, RenderChipState, ToRender, answer_whole},
        texture_format,
    },
    ports::{
        Chip,
        testkit::{ChipCase, chip, parts},
    },
};

use super::*;

/// The main world's half of the adapter, with a render world that answers at once.
#[test]
fn render_chip_follows_the_port() {
    let blocks = Encoding::Bc7.blocks();
    let link = Link::new();
    let mut state = RenderChipState::new(blocks, texture_format(Encoding::Bc7), 64, link.main);
    let (mut images, mut materials) =
        (Assets::<Image>::default(), Assets::<StandardMaterial>::default());
    let users = BTreeMap::new();
    let mut adapter = RenderChip {
        state: &mut state,
        images: &mut images,
        materials: &mut materials,
        users: &users,
    };
    let (from_main, to_main) = link.render;
    chip(
        &mut adapter,
        ChipCase { pump: &mut |_| answer_whole(&from_main, &to_main), blocks, smallest: 64 },
    );
}

/// The texture of the port's tests is transparent, on a chip where the others are solid.
#[test]
fn render_chip_follows_the_port_for_a_transparent_texture() {
    let link = Link::new();
    let (solid, clear) = (Encoding::Etc2, Encoding::Etc2Opacity);
    let mut state = RenderChipState::new(solid.blocks(), texture_format(solid), 64, link.main);
    state.pack(TextureId(1), clear.blocks(), texture_format(clear));
    let (mut images, mut materials) =
        (Assets::<Image>::default(), Assets::<StandardMaterial>::default());
    let users = BTreeMap::new();
    let mut adapter = RenderChip {
        state: &mut state,
        images: &mut images,
        materials: &mut materials,
        users: &users,
    };
    let (from_main, to_main) = link.render;
    chip(
        &mut adapter,
        ChipCase {
            pump: &mut |_| answer_whole(&from_main, &to_main),
            blocks: clear.blocks(),
            smallest: 64,
        },
    );
}

#[test]
fn removed_texture_stops_the_upload_on_its_way() {
    let blocks = Encoding::Bc7.blocks();
    let link = Link::new();
    let mut state = RenderChipState::new(blocks, texture_format(Encoding::Bc7), 64, link.main);
    let (mut images, mut materials) =
        (Assets::<Image>::default(), Assets::<StandardMaterial>::default());
    let users = BTreeMap::new();
    let mut adapter = RenderChip {
        state: &mut state,
        images: &mut images,
        materials: &mut materials,
        users: &users,
    };
    adapter.begin(TextureId(1), 256, parts(blocks, 64, 256)).unwrap();
    adapter.remove(TextureId(1));
    let told: Vec<ToRender> = link.render.0.try_iter().collect();
    assert!(matches!(told.as_slice(), [ToRender::Begin(_), ToRender::Cancel(_)]), "{told:?}");
}

#[test]
fn shown_texture_reaches_every_material_that_uses_it() {
    let blocks = Encoding::Bc7.blocks();
    let link = Link::new();
    let mut state = RenderChipState::new(blocks, texture_format(Encoding::Bc7), 64, link.main);
    let (mut images, mut materials) =
        (Assets::<Image>::default(), Assets::<StandardMaterial>::default());
    let handles =
        [materials.add(StandardMaterial::default()), materials.add(StandardMaterial::default())];
    let users = BTreeMap::from([(TextureId(1), handles.iter().map(Handle::id).collect())]);
    let mut adapter = RenderChip {
        state: &mut state,
        images: &mut images,
        materials: &mut materials,
        users: &users,
    };
    adapter.begin(TextureId(1), 64, parts(blocks, 64, 64)).unwrap();
    answer_whole(&link.render.0, &link.render.1);
    adapter.poll();
    adapter.show(TextureId(1), 64).unwrap();
    let drawn = handles.map(|handle| materials.get(&handle).unwrap().base_color_texture.is_some());
    assert_eq!(drawn, [true, true]);
}
