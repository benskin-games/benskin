//! Turns the files of the models into meshes.

use std::{collections::HashMap, f32::consts::FRAC_PI_2};

use bevy::{
    asset::RenderAssetUsages,
    gltf::{Gltf, GltfLoaderSettings, GltfMaterial, GltfMesh, GltfNode},
    light::NotShadowCaster,
    prelude::*,
};

use super::{
    FarTown, Rolling,
    built::{BuiltThing, boxed, built_things},
    copies::{Copy, soup_of, stand_ins_of},
    far::{Region, far_range, middle_of, regions},
    food::{self, Foods},
    light_copies::{is_food, is_only_food, light_copy},
    mipmaps::Shrinking,
    pictures::{Pictures, texel},
};
use crate::{
    finish::{Finished, ROUND, TownPaint},
    flora::{self, Leafy, PlantPaint},
    ground::{Shape, Town},
    patch,
    quality::{self, QualityChoice},
    shade::Tree,
    smooth,
    soup::{Soup, Spare},
    town_detail::{Better, Grade, Source, copy_of},
    town_look::{Look, Part, dress_of},
    work::{self, Work},
};

/// What the main parts of a house do without: undersides below the eyes of a rider, and edges that
/// are thinner than a pixel.
const NEARER: Spare = Spare::Edges { thin: 0.04, under: 1.5 };
/// What the largest parts do without, 78 metres away or more: every underside, and the edges of
/// every board.
pub(super) const FAR: Spare = Spare::Edges { thin: 0.25, under: f32::MAX };
/// The cloth of a parasol is higher than this, in metres.
const CLOTH: f32 = 1.72;
/// What stands in for a missing model.
pub(super) const PLAIN: Color = Color::srgb_u8(0xb9, 0xb2, 0xa6);

/// The files of the models and the small picture of the food, until each is loaded or missing.
#[derive(Resource)]
pub(crate) struct Files(HashMap<&'static str, Handle<Gltf>>, Handle<Image>);

/// The meshes of all looks, while another thread makes them.
#[derive(Resource)]
pub(crate) struct Making(Option<Work<Made>>);

/// The whole model and the light copy of something with a texture, and that texture.
struct Textured {
    meshes: [Mesh; 2],
    texture: Handle<Image>,
    /// Its wheels, when it has some.
    rolling: Option<Rolling<Mesh>>,
}

/// What the models give.
pub(super) struct Made {
    pub(super) looks: HashMap<Look, [Mesh; 3]>,
    /// The whole models, from which better copies come. The first of `looks` may be a light copy.
    pub(super) whole: Vec<(Look, Source)>,
    /// The dark patch that each look leaves on the ground.
    pub(super) patches: HashMap<Look, Mesh>,
    /// The light that comes through the parasols: for the plain copy, and for the round one.
    pub(super) cloth: HashMap<Look, [Mesh; 2]>,
    /// The far looks of what people built, for each part of the map, and the middle of that part.
    pub(super) far: Vec<(Region, Mesh)>,
    /// The food of each stall, whole and light. The nearest of `looks` is without it.
    pub(super) food: HashMap<Look, [Mesh; 2]>,
    /// The textures of the looks that have one.
    pub(super) textures: HashMap<Look, Handle<Image>>,
    pub(super) rolling: HashMap<Look, Rolling<Mesh>>,
}

/// The meshes of each look, from near to far, and the material that they share.
#[derive(Resource)]
pub(super) struct Looks {
    pub(super) meshes: HashMap<Look, [Handle<Mesh>; 3]>,
    pub(super) patches: HashMap<Look, Handle<Mesh>>,
    pub(super) paint: Handle<Finished>,
    pub(super) leaves: Handle<Leafy>,
    /// For the plain copy of a parasol, and for the round one, which is larger.
    pub(super) cloth: HashMap<Look, [Handle<Mesh>; 2]>,
    /// Adds light to what is behind it.
    pub(super) shine: Handle<StandardMaterial>,
    /// The materials of the looks that have a texture.
    pub(super) textured: HashMap<Look, Handle<StandardMaterial>>,
    pub(super) rolling: HashMap<Look, Rolling<Handle<Mesh>>>,
}

pub(super) fn load(mut commands: Commands, assets: Res<AssetServer>) {
    let names = Look::all().flat_map(Look::parts).filter_map(|part| match part {
        Part::Model(name, _) => Some(name),
        Part::Plain(..) => None,
    });
    let open = |name, materials| {
        // The graphics chip never needs these meshes: only what is made of them.
        let file = assets
            .load_builder()
            .with_settings(move |settings: &mut GltfLoaderSettings| {
                settings.load_meshes = RenderAssetUsages::MAIN_WORLD;
                settings.load_materials = materials;
            })
            .load(format!("models/{name}.glb"));
        (name, file)
    };
    let painted = names.flat_map(|name| [Some(name), light_copy(name)]).flatten();
    let painted = painted.map(|name| open(name, RenderAssetUsages::MAIN_WORLD));
    let textured = Look::all().filter_map(Look::textured).flatten();
    // `mipmaps.rs` reads these pictures.
    let textured = textured.map(|name| open(name, RenderAssetUsages::default()));
    commands
        .insert_resource(Files(painted.chain(textured).collect(), food::small_picture(&assets)));
}

type Models<'w> = (Res<'w, Assets<Gltf>>, Res<'w, Assets<GltfNode>>, Res<'w, Assets<GltfMesh>>);

/// Once every file is there, starts to make the looks.
pub(super) fn read(
    mut commands: Commands,
    assets: Res<AssetServer>,
    files: Res<Files>,
    (scenes, nodes, shapes): Models,
    (meshes, materials): (Res<Assets<Mesh>>, Res<Assets<GltfMaterial>>),
    images: Res<Assets<Image>>,
    (town, shape): (Res<Town>, Res<Shape>),
) {
    let is_settled = |file: &Handle<Gltf>| {
        let state = assets.recursive_dependency_load_state(file);
        state.is_loaded() || state.is_failed()
    };
    let picture = assets.load_state(&files.1);
    if !files.0.values().all(is_settled) || !(picture.is_loaded() || picture.is_failed()) {
        return;
    }
    let open = |file: &Handle<Gltf>| {
        let shape = shapes.get(scenes.get(file)?.meshes.first()?)?.primitives.first()?;
        let texture = materials.get(shape.material.as_ref()?)?.base_color_texture.as_ref()?;
        Some((meshes.get(&shape.mesh)?.clone(), images.get(texture)?.clone()))
    };
    let missing = |name: &str| {
        error!(
            "cannot load models/{name}.glb: a plain box stands in for it. Install the game again, or restore the file from git."
        );
    };
    // The parts of a vehicle hang from one that stays at the origin. Its front is at -x in the file.
    let turn = Quat::from_rotation_y(FRAC_PI_2);
    let mesh_of = |node: &GltfNode| {
        let shape = shapes.get(node.mesh.as_ref()?)?.primitives.first()?;
        meshes.get(&shape.mesh).cloned()
    };
    let join = |file: &Handle<Gltf>, has: &dyn Fn(&str) -> bool| {
        let parts = scenes.get(file)?.nodes.iter().filter_map(|node| {
            let node = nodes.get(node).filter(|node| has(&node.name))?;
            Some(mesh_of(node)?.transformed_by(node.transform))
        });
        let mut whole = parts.reduce(|mut whole, part| {
            whole.merge(&part).ok();
            whole
        })?;
        whole.asset_usage = RenderAssetUsages::default();
        Some(whole)
    };
    let rolling = |file: &Handle<Gltf>| {
        let is_wheel = |name: &str| name.starts_with("wheel");
        let wheels = scenes.get(file)?.nodes.iter().filter_map(|node| nodes.get(node));
        let wheels: Vec<_> = wheels.filter(|node| is_wheel(&node.name)).collect();
        let left = wheels.iter().find(|node| node.name == "wheel_rear_left")?;
        let mut wheel = mesh_of(left)?.rotated_by(turn);
        wheel.asset_usage = RenderAssetUsages::default();
        let at = wheels.iter().map(|node| turn * node.transform.translation).collect();
        Some(Rolling { frame: join(file, &|name| !is_wheel(name))?.rotated_by(turn), wheel, at })
    };
    let texture_of = |file: &Handle<Gltf>| {
        let shape = shapes.get(scenes.get(file)?.meshes.first()?)?.primitives.first()?;
        materials.get(shape.material.as_ref()?)?.base_color_texture.clone()
    };
    let mut textured = HashMap::new();
    for look in Look::all() {
        let Some([whole, light]) = look.textured() else { continue };
        let (file, all) = (&files.0[whole], |_: &str| true);
        let open = |file| Some(join(file, &all)?.transformed_by(look.turned()));
        let opened = open(file).zip(open(&files.0[light]));
        if let Some((meshes, texture)) = opened.zip(texture_of(file)) {
            let rolling = rolling(file);
            textured.insert(look, Textured { meshes: meshes.into(), texture, rolling });
        } else {
            missing(whole);
        }
    }
    let mut models = HashMap::new();
    let painted = Look::all().flat_map(Look::parts).filter_map(|part| match part {
        Part::Model(name, _) => Some(name),
        Part::Plain(..) => None,
    });
    for name in painted {
        if models.contains_key(name) {
            continue;
        }
        let skin = images.get(&files.1).filter(|_| is_food(name));
        let food = || join(&files.0[name], &|_| true).zip(skin.cloned());
        let Some((mesh, image)) = open(&files.0[name]).or_else(food) else {
            missing(name);
            continue;
        };
        if let Some(light) = light_copy(name) {
            // It has no texture of its own.
            if let Some(copy) = join(&files.0[light], &|_| true) {
                models.insert(light, (copy, image.clone()));
            } else {
                missing(light);
            }
        }
        models.insert(name, (mesh, image));
    }
    commands.remove_resource::<Files>();
    let built = built_things(&town.0, &shape);
    commands
        .insert_resource(Making(Some(Work::start(move || make_looks(&models, textured, &built)))));
}

fn make_looks(
    models: &HashMap<&'static str, (Mesh, Image)>,
    textured: HashMap<Look, Textured>,
    built: &[BuiltThing],
) -> Made {
    let food = food::of_the_looks(models);
    let models = models
        .iter()
        .filter_map(|(&name, (mesh, image))| Some((name, Soup::read(mesh, |at| texel(image, at))?)))
        .collect();
    let make = |&look: &Look| {
        let finished = |copy| soup_of(look, &models, copy).finished();
        let whole = finished(Copy::Light);
        let has_more = |part| matches!(part, Part::Model(name, _) if !is_food(name) && (light_copy(name).is_some() || dress_of(name).is_some()));
        let has_more = look.parts().into_iter().any(has_more);
        let full = has_more.then(|| soup_of(look, &models, Copy::Whole));
        let patch = whole.patch();
        let [most, most_far] = look.most_from_afar();
        let mut far = boxed(&look.frame(), whole.color());
        if look.textured().is_some() {
            // Until its textured meshes take the place of the first two, or when they are missing.
            let far = far.simpler(most_far, FAR);
            return (look, [far.clone(), far.clone(), far], patch, None);
        }
        let middle = if let Some(stand_ins) = stand_ins_of(look) {
            let left = most.saturating_sub(stand_ins.len());
            let mut middle = finished(Copy::WithoutStandIns).simpler(left, NEARER);
            middle.add(&stand_ins, Transform::IDENTITY);
            middle
        } else {
            whole.simpler(most, NEARER)
        };
        if far.len() == 0 {
            far = whole.simpler(most_far, FAR);
        }
        let near = if food.contains_key(&look) { finished(Copy::LightWithoutFood) } else { whole };
        // Only food shows there from near. This copy never does.
        let near = if near.len() == 0 { middle.clone() } else { near };
        (look, [near, middle, far], patch, full)
    };
    let (plants, all): (Vec<Look>, Vec<Look>) = Look::all().partition(|it| it.is_plant());
    let grown = work::on_all_cores(&plants, |&look| {
        let far = [flora::Detail::Some, flora::Detail::Far].map(|it| flora::mesh(look, it));
        (look, far, flora::patch(look))
    });
    let mut patches = HashMap::new();
    let mut soups: HashMap<Look, [Soup; 3]> = HashMap::new();
    let mut full_ones = HashMap::new();
    for (look, details, patch, full) in work::on_all_cores(&all, make) {
        patches.extend(patch.map(|patch| (look, patch)));
        full_ones.extend(full.map(|full| (look, full)));
        soups.insert(look, details);
    }
    let cloth = Look::all().filter_map(|look| {
        let (bulb, Part::Model(name, place)) = look.lit_cloth()? else { return None };
        let mut parasol = Soup::default();
        parasol.add(models.get(name)?, place);
        // A copy gets round where the finish lets the light flow over it.
        let round = copy_of(&parasol.finished(), Grade::Round);
        Some((look, [parasol, round].map(|copy| copy.shining(bulb, CLOTH))))
    });
    let mut looks: HashMap<_, _> =
        soups.iter().map(|(&look, details)| (look, details.each_ref().map(Soup::mesh))).collect();
    let mut plain = Vec::new();
    for (look, [some, far], patch) in grown {
        plain.push((look, Source::Grown));
        patches.extend(patch.map(|patch| (look, patch)));
        looks.insert(look, [some.clone(), some, far]);
    }
    let far = regions(built, &soups);
    let (mut textures, mut wheels) = (HashMap::new(), HashMap::new());
    for (look, Textured { meshes: [mut near, mut light], texture, rolling }) in textured {
        if let Ok(triangles) = near.triangles() {
            let tree = Tree::new(triangles.map(|it| it.vertices).collect());
            patches.extend(patch::patch_under(&tree).map(|patch| (look, patch)));
        }
        smooth::round_off(&mut near, ROUND);
        smooth::round_off(&mut light, ROUND);
        if let Some([whole, middle, _]) = looks.get_mut(&look) {
            (*whole, *middle) = (near, light);
            textures.insert(look, texture);
            wheels.extend(rolling.map(|mut it| {
                smooth::round_off(&mut it.frame, ROUND);
                smooth::round_off(&mut it.wheel, ROUND);
                (look, it)
            }));
        }
    }
    // Better copies come from the parts of a look. A textured one has none.
    let whole =
        soups.into_iter().filter(|&(look, _)| look.textured().is_none() && !is_only_food(look));
    let whole = whole
        .map(|(look, [whole, ..])| {
            let full = full_ones.remove(&look).map(Source::Raw);
            (look, full.unwrap_or(Source::Finished(whole)))
        })
        .collect::<Vec<_>>();
    // Plants first: they are quick to make, and stand everywhere.
    let whole = plain.into_iter().chain(whole).collect();
    Made { looks, whole, patches, cloth: cloth.collect(), far, food, textures, rolling: wheels }
}

pub(super) fn make(
    mut commands: Commands,
    mut making: ResMut<Making>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    (mut shrinking, pictures): (ResMut<Shrinking>, Res<Pictures>),
    (paint, leaves): (Res<TownPaint>, Res<PlantPaint>),
    choice: Option<Res<QualityChoice>>,
) {
    if !making.0.as_ref().is_some_and(Work::is_ready) {
        return;
    }
    let Some(work) = making.0.take() else { return };
    let Made { looks, whole, patches, cloth, far, food, textures, rolling } = work.finish();
    commands.insert_resource(Foods::new(food, &pictures, &mut meshes, &mut materials));
    let paint = paint.0.clone();
    let level = quality::now(choice);
    for (region, mesh) in far {
        let far = FarTown(region);
        commands.spawn((
            Name::new("Far town"),
            far_range(&far, level),
            far,
            Transform::from_translation(middle_of(region)),
            Mesh3d(meshes.add(mesh)),
            MeshMaterial3d(paint.clone()),
            // Shadows only reach things that show a nearer look.
            NotShadowCaster,
        ));
    }
    let looks = looks.into_iter();
    // Looks that wear the same picture share one material.
    let mut papers: HashMap<Handle<Image>, Handle<StandardMaterial>> = HashMap::new();
    let textured: HashMap<_, _> = textures
        .into_iter()
        .map(|(look, texture)| {
            let paper = papers.entry(texture).or_insert_with_key(|texture| {
                shrinking.add(texture.clone());
                materials.add(StandardMaterial {
                    base_color_texture: Some(texture.clone()),
                    perceptual_roughness: 1.0,
                    ..default()
                })
            });
            (look, paper.clone())
        })
        .collect();
    let rolling = rolling.into_iter().map(|(look, Rolling { frame, wheel, at })| {
        (look, Rolling { frame: meshes.add(frame), wheel: meshes.add(wheel), at })
    });
    commands.insert_resource(Looks {
        rolling: rolling.collect(),
        textured,
        meshes: looks.map(|(look, details)| (look, details.map(|it| meshes.add(it)))).collect(),
        patches: patches.into_iter().map(|(look, mesh)| (look, meshes.add(mesh))).collect(),
        paint,
        leaves: leaves.0.clone(),
        cloth: cloth
            .into_iter()
            .map(|(look, copies)| (look, copies.map(|it| meshes.add(it))))
            .collect(),
        shine: materials.add(StandardMaterial {
            alpha_mode: AlphaMode::Add,
            unlit: true,
            ..default()
        }),
    });
    commands.insert_resource(Better::new(whole));
    commands.remove_resource::<Making>();
}
