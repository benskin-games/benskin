//! Shows the town with its models. Each thing has three looks, from its whole model down to its
//! largest parts, and shows one of them by its distance. Their colours are in their corners, so
//! they all share one material and no texture. Only a vehicle has a texture, except from far.
//!
//! The far looks of what people built are always there, joined into a few large meshes: a draw call
//! for each kind of house would be too many. The parts of a far look are also in the nearer looks,
//! at the same place and of the same colour, so nobody sees both.

use std::{
    collections::{BTreeMap, HashMap},
    f32::consts::{FRAC_PI_2, PI},
};

use benskin_sim::{map::Map, quality::Level};
use bevy::{
    asset::RenderAssetUsages,
    camera::visibility::VisibilityRange,
    gltf::{Gltf, GltfLoaderSettings, GltfMaterial, GltfMesh, GltfNode},
    light::NotShadowCaster,
    prelude::*,
};

use crate::{
    cars::Car,
    cars_view::Wheel,
    coats,
    finish::{FinishPlugin, Finished, ModelDetail, ROUND, TownPaint},
    ground::{Shape, Streamed, Town},
    lamps::{self, StreetLamp},
    parts::Workshop,
    patch::{self, Lying, PatchPlugin},
    purse::{self, Kiosk},
    quality::{self, QualityChoice},
    shade::Tree,
    sky::{self, StreetLight},
    smooth,
    soup::{Soup, Spare},
    town::{self, Built, Edition, Parked, Placed},
    town_detail::{Better, Grade, improve},
    town_look::{Look, Part, Reach},
    work::{self, Work},
};

/// Side of a part of the map whose far looks are one mesh, in metres.
const REGION: f32 = 130.0;
/// How far away the middle of such a part shows on the light levels, in metres. `town.rs` lets things
/// go at about the same distance.
const FAR_WHEN_LIGHT: f32 = 250.0;
/// A rider sees wheels turn up to here at least, in metres.
const ROLLS_WITHIN: f32 = 18.0;
/// Farther than the camera sees, in metres.
const OUT_OF_SIGHT: f32 = 2_000.0;
/// What the main parts of a house do without: undersides below the eyes of a rider, and edges that
/// are thinner than a pixel.
const NEARER: Spare = Spare::Edges { thin: 0.04, under: 1.5 };
/// What the largest parts do without, 78 metres away or more: every underside, and the edges of
/// every board.
const FAR: Spare = Spare::Edges { thin: 0.25, under: f32::MAX };
/// The patches on the ground show at least and at most this far, in metres.
const PATCHES_SHOW: (f32, f32) = (12.0, 70.0);
/// The cloth of a parasol is higher than this, in metres.
const CLOTH: f32 = 1.72;
/// How much light comes through the cloth of a parasol, right above its bulb.
const THROUGH_THE_CLOTH: f32 = 2.6;
/// Farther than this, only the glow of its bulb shows, in metres. Each cloth is a draw call.
const CLOTH_SHINES_UP_TO: f32 = 120.0;
/// What stands in for a missing model.
const PLAIN: Color = Color::srgb_u8(0xb9, 0xb2, 0xa6);

/// Shows the buildings, the goods, the trees, the poles, the kiosk and the workshop.
pub struct TownViewPlugin;

impl Plugin for TownViewPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins((FinishPlugin, PatchPlugin)).add_systems(Startup, load).add_systems(
            Update,
            (
                read.run_if(resource_exists::<Files>),
                make.run_if(resource_exists::<Making>),
                name_the_looks,
                dress.run_if(resource_exists::<Looks>),
                light_the_cloth.after(sky::light_the_street),
                follow_the_tier
                    .run_if(
                        resource_exists_and_changed::<QualityChoice>
                            .or_else(resource_changed::<ModelDetail>),
                    )
                    .after(dress),
                improve.run_if(resource_exists::<Better>),
            )
                .chain(),
        );
    }
}

/// The files of the models, until each is loaded or missing.
#[derive(Resource)]
pub(crate) struct Files(HashMap<&'static str, Handle<Gltf>>);

/// The meshes of all looks, while another thread makes them.
#[derive(Resource)]
pub(crate) struct Making(Option<Work<Made>>);

/// The whole model and the light copy of something with a texture, and that texture.
struct Textured {
    meshes: [Mesh; 2],
    texture: Handle<Image>,
    rolling: Rolling<Mesh>,
}

/// The parts of a vehicle whose wheels turn.
struct Rolling<Part> {
    /// All but the wheels.
    frame: Part,
    /// The wheel of the left side. The one of the right side is the same, turned around.
    wheel: Part,
    /// The middle of each wheel.
    at: Vec<Vec3>,
}

/// What the models give.
struct Made {
    looks: HashMap<Look, [Mesh; 3]>,
    /// The whole models, from which better copies come.
    whole: Vec<(Look, Soup)>,
    /// The dark patch that each look leaves on the ground.
    patches: HashMap<Look, Mesh>,
    /// The light that comes through the parasols.
    cloth: HashMap<Look, Mesh>,
    /// The far looks of what people built, for each part of the map, and the middle of that part.
    far: Vec<(Region, Mesh)>,
    /// The textures of the looks that have one.
    textures: HashMap<Look, Handle<Image>>,
    rolling: HashMap<Look, Rolling<Mesh>>,
}

/// The meshes of each look, from near to far, and the material that they share.
#[derive(Resource)]
struct Looks {
    meshes: HashMap<Look, [Handle<Mesh>; 3]>,
    patches: HashMap<Look, Handle<Mesh>>,
    paint: Handle<Finished>,
    cloth: HashMap<Look, Handle<Mesh>>,
    /// Adds light to what is behind it.
    shine: Handle<StandardMaterial>,
    /// The materials of the looks that have a texture.
    textured: HashMap<Look, Handle<StandardMaterial>>,
    rolling: HashMap<Look, Rolling<Handle<Mesh>>>,
}

/// The light that comes through a parasol at night.
#[derive(Component)]
struct LitCloth;

/// The far looks of all that people built in one part of the map.
#[derive(Component)]
pub struct FarTown(Region);

/// One of the three looks of something: 0 is the whole model.
#[derive(Component)]
pub struct Detail(pub u8);

fn load(mut commands: Commands, assets: Res<AssetServer>) {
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
    let painted = names.map(|name| open(name, RenderAssetUsages::MAIN_WORLD));
    let textured = Look::all().filter_map(Look::textured).flatten();
    let textured = textured.map(|name| open(name, RenderAssetUsages::RENDER_WORLD));
    let files = painted.chain(textured);
    commands.insert_resource(Files(files.collect()));
}

type Models<'w> = (Res<'w, Assets<Gltf>>, Res<'w, Assets<GltfNode>>, Res<'w, Assets<GltfMesh>>);

/// Once every file is there, starts to make the looks.
fn read(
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
    if !files.0.values().all(is_settled) {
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
    // A vehicle: its parts hang from one that stays at the origin. Its front is at -x in the file.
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
        Some(whole.rotated_by(turn))
    };
    let rolling = |file: &Handle<Gltf>| {
        let is_wheel = |name: &str| name.starts_with("wheel");
        let wheels = scenes.get(file)?.nodes.iter().filter_map(|node| nodes.get(node));
        let wheels: Vec<_> = wheels.filter(|node| is_wheel(&node.name)).collect();
        let left = wheels.iter().find(|node| node.name == "wheel_rear_left")?;
        let mut wheel = mesh_of(left)?.rotated_by(turn);
        wheel.asset_usage = RenderAssetUsages::default();
        let at = wheels.iter().map(|node| turn * node.transform.translation).collect();
        Some(Rolling { frame: join(file, &|name| !is_wheel(name))?, wheel, at })
    };
    let texture_of = |file: &Handle<Gltf>| {
        let shape = shapes.get(scenes.get(file)?.meshes.first()?)?.primitives.first()?;
        materials.get(shape.material.as_ref()?)?.base_color_texture.clone()
    };
    let mut textured = HashMap::new();
    for look in Look::all() {
        let Some([whole, light]) = look.textured() else { continue };
        let (file, all) = (&files.0[whole], |_: &str| true);
        let opened = join(file, &all).zip(join(&files.0[light], &all));
        if let Some((meshes, (texture, rolling))) = opened.zip(texture_of(file).zip(rolling(file)))
        {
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
        if let Some(model) = open(&files.0[name]) {
            models.insert(name, model);
        } else {
            missing(name);
        }
    }
    commands.remove_resource::<Files>();
    let built = built_things(&town.0, &shape);
    commands
        .insert_resource(Making(Some(Work::start(move || make_looks(&models, textured, &built)))));
}

/// Something that people built, where, and its coat if it has one.
struct BuiltThing {
    look: Look,
    place: Transform,
    region: Region,
    coat: Option<&'static coats::Coat>,
}

/// Everything that people built, and where.
fn built_things(map: &Map, shape: &Shape) -> Vec<BuiltThing> {
    let buildings = map
        .buildings()
        .into_iter()
        .map(|it| (Look::of(it.kind, it.variant), town::place_of(&it.area, it.towards, shape)));
    let objects = map
        .objects()
        .into_iter()
        .map(|it| (Look::Object(it.kind), town::foot_of(Vec2::from(it.at), it.towards, shape)));
    let lamps = map.lamps().into_iter().map(|it| (Look::Lamp, lamps::place_of(&it, shape)));
    let vehicles = map.vehicles().into_iter().map(|it| {
        let place = town::place_of(&it.area, it.towards, shape);
        (Look::Vehicle(it.kind), place, coats::coat_of(it.kind, it.variant))
    });
    let all = buildings
        .chain(objects)
        .chain(lamps)
        .filter(|(look, _)| !look.is_plant())
        .map(|(look, place)| (look, place, None))
        .chain(vehicles);
    all.map(|(look, place, coat)| {
        let region = region(map, place.translation);
        BuiltThing { look, place, region, coat }
    })
    .collect()
}

/// Joins these boxes. Those without a colour get this one.
fn boxed(boxes: &[(Vec3, Vec3, Option<Color>)], plain: [f32; 4]) -> Soup {
    let mut joined = Soup::default();
    for &(at, size, color) in boxes {
        let color = color.map_or(plain, |it| it.to_linear().to_f32_array());
        joined.add(&Soup::boxed(at, size, color), Transform::IDENTITY);
    }
    joined
}

fn make_looks(
    models: &HashMap<&'static str, (Mesh, Image)>,
    textured: HashMap<Look, Textured>,
    built: &[BuiltThing],
) -> Made {
    let models = models
        .iter()
        .filter_map(|(&name, (mesh, image))| Some((name, Soup::read(mesh, |at| texel(image, at))?)))
        .collect();
    let make = |&look: &Look| {
        let whole = soup_of(look, &models).finished(look.is_plant());
        let patch = whole.patch();
        let [most, most_far] = look.most_from_afar();
        let (spare, spare_far) =
            if look.is_plant() { (Spare::Small, Spare::Curves) } else { (NEARER, FAR) };
        let mut far = boxed(&look.frame(), whole.color());
        if look.textured().is_some() {
            // Until its textured meshes take the place of the first two, or when they are missing.
            let far = far.simpler(most_far, spare_far);
            return (look, [far.clone(), far.clone(), far], patch);
        }
        let middle = whole.simpler(most, spare);
        if far.len() == 0 {
            far = whole.simpler(most_far, spare_far);
        }
        (look, [whole, middle, far], patch)
    };
    let all: Vec<Look> = Look::all().collect();
    let mut patches = HashMap::new();
    let mut soups: HashMap<Look, [Soup; 3]> = HashMap::new();
    for (look, details, patch) in work::on_all_cores(&all, make) {
        patches.extend(patch.map(|patch| (look, patch)));
        soups.insert(look, details);
    }
    let mut regions: BTreeMap<Region, Soup> = BTreeMap::new();
    for BuiltThing { look, place, region, coat } in built {
        if let Some([_, _, far]) = soups.get(look)
            && look.shows_from_afar()
        {
            let place = place.with_translation(place.translation - middle_of(*region));
            let painted = coat.map(|coat| {
                let mut boxes = look.frame();
                coat.paint(&mut boxes);
                boxed(&boxes, PLAIN.to_linear().to_f32_array())
                    .simpler(look.most_from_afar()[1], FAR)
            });
            regions.entry(*region).or_default().add(painted.as_ref().unwrap_or(far), place);
        }
    }
    let cloth = Look::all().filter_map(|look| {
        let (bulb, Part::Model(name, place)) = look.lit_cloth()? else { return None };
        let mut parasol = Soup::default();
        parasol.add(models.get(name)?, place);
        Some((look, parasol.shining(bulb, CLOTH)))
    });
    let mut looks: HashMap<_, _> =
        soups.iter().map(|(&look, details)| (look, details.each_ref().map(Soup::mesh))).collect();
    let (mut textures, mut wheels) = (HashMap::new(), HashMap::new());
    for (look, Textured { meshes: [mut near, mut light], texture, mut rolling }) in textured {
        if let Ok(triangles) = near.triangles() {
            let tree = Tree::new(triangles.map(|it| it.vertices).collect());
            patches.extend(patch::patch_under(&tree).map(|patch| (look, patch)));
        }
        smooth::round_off(&mut near, ROUND);
        smooth::round_off(&mut light, ROUND);
        smooth::round_off(&mut rolling.frame, ROUND);
        smooth::round_off(&mut rolling.wheel, ROUND);
        if let Some([whole, middle, _]) = looks.get_mut(&look) {
            (*whole, *middle) = (near, light);
            textures.insert(look, texture);
            wheels.insert(look, rolling);
        }
    }
    let far = regions.iter().map(|(&region, soup)| (region, soup.mesh())).collect();
    // Better copies come from the parts of a look. A textured one has none.
    let whole = soups.into_iter().filter(|(look, _)| look.textured().is_none());
    let whole = whole.map(|(look, [whole, ..])| (look, whole)).collect();
    Made { looks, whole, patches, cloth: cloth.collect(), far, textures, rolling: wheels }
}

/// A part of the map: a square of the neighbourhood, or all of the road out of it, where little
/// stands.
type Region = Option<(i32, i32)>;

fn region(map: &Map, at: Vec3) -> Region {
    let part = (at.xz() / REGION).round().as_ivec2();
    map.is_in_a_zone(at.x, at.z).then_some((part.x, part.y))
}

/// Where the mesh of a part of the map has its origin.
fn middle_of(region: Region) -> Vec3 {
    region.map_or(Vec3::ZERO, |(x, z)| Vec3::new(x as f32, 0.0, z as f32) * REGION)
}

/// Up to how far the far looks of a part of the map show. The road out of it is too long to hide.
fn far_range(far: &FarTown, level: Level) -> VisibilityRange {
    let is_hidden = level.is_light() && far.0.is_some();
    VisibilityRange::abrupt(0.0, if is_hidden { FAR_WHEN_LIGHT } else { OUT_OF_SIGHT })
}

/// The colour of the texture there, linear.
pub(crate) fn texel(image: &Image, at: Vec2) -> [f32; 4] {
    let size = image.size();
    let last = size.max(UVec2::ONE) - UVec2::ONE;
    let at = (at * size.as_vec2()).as_uvec2().min(last);
    image.get_color_at(at.x, at.y).unwrap_or(PLAIN).to_linear().to_f32_array()
}

/// All the models of a look together, or a plain box when one of them is missing.
fn soup_of(look: Look, models: &HashMap<&'static str, Soup>) -> Soup {
    let mut soup = Soup::default();
    for part in look.parts() {
        match part {
            Part::Plain(middle, size, color) => {
                let plain = Soup::boxed(middle, size, color.to_linear().to_f32_array());
                soup.add(&plain, Transform::IDENTITY);
            }
            Part::Model(name, place) => {
                let Some(model) = models.get(name) else {
                    let size = look.size();
                    return Soup::boxed(
                        Vec3::Y * size.y / 2.0,
                        size,
                        PLAIN.to_linear().to_f32_array(),
                    );
                };
                soup.add(model, place);
            }
        }
    }
    soup
}

fn make(
    mut commands: Commands,
    mut making: ResMut<Making>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    paint: Res<TownPaint>,
    choice: Option<Res<QualityChoice>>,
) {
    if !making.0.as_ref().is_some_and(Work::is_ready) {
        return;
    }
    let Some(work) = making.0.take() else { return };
    let Made { looks, whole, patches, cloth, far, textures, rolling } = work.finish();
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
    let textured = textures.into_iter().map(|(look, texture)| {
        let base_color_texture = Some(texture);
        let paint = StandardMaterial { base_color_texture, perceptual_roughness: 1.0, ..default() };
        (look, materials.add(paint))
    });
    let rolling = rolling.into_iter().map(|(look, Rolling { frame, wheel, at })| {
        (look, Rolling { frame: meshes.add(frame), wheel: meshes.add(wheel), at })
    });
    commands.insert_resource(Looks {
        rolling: rolling.collect(),
        textured: textured.collect(),
        meshes: looks.map(|(look, details)| (look, details.map(|it| meshes.add(it)))).collect(),
        patches: patches.into_iter().map(|(look, mesh)| (look, meshes.add(mesh))).collect(),
        paint,
        cloth: cloth.into_iter().map(|(look, mesh)| (look, meshes.add(mesh))).collect(),
        shine: materials.add(StandardMaterial {
            alpha_mode: AlphaMode::Add,
            unlit: true,
            ..default()
        }),
    });
    commands.insert_resource(Better::new(whole));
    commands.remove_resource::<Making>();
}

type New<Kind> = (With<Kind>, Without<Look>);
type NewOf<'w, 's, Kind> = Query<'w, 's, (Entity, &'static Kind), New<Kind>>;

fn name_the_looks(
    mut commands: Commands,
    buildings: Query<(Entity, &Built, &Edition), New<Built>>,
    objects: Query<(Entity, &Placed), New<Placed>>,
    (parked, cars): (NewOf<Parked>, NewOf<Car>),
    lamps: Query<Entity, New<StreetLamp>>,
    kiosks: Query<Entity, New<Kiosk>>,
    workshops: Query<Entity, New<Workshop>>,
) {
    let buildings = buildings.iter().map(|(it, kind, edition)| (it, Look::of(kind.0, edition.0)));
    let looks = buildings
        .chain(objects.iter().map(|(it, kind)| (it, Look::Object(kind.0))))
        .chain(parked.iter().map(|(it, kind)| (it, Look::Vehicle(kind.0))))
        .chain(cars.iter().map(|(it, car)| (it, Look::Vehicle(car.kind()))))
        .chain(lamps.iter().map(|it| (it, Look::Lamp)))
        .chain(kiosks.iter().map(|it| (it, Look::Kiosk)))
        .chain(workshops.iter().map(|it| (it, Look::Workshop)));
    for (entity, look) in looks {
        commands.entity(entity).insert(look).insert_if_new(Visibility::default());
    }
}

/// Where the models of a look are, seen from the entity. The kiosk and the workshop have their
/// origin in the middle of their box, and look towards the main street.
pub(crate) fn place_of(look: Look) -> Transform {
    let (down, turn) = match look {
        Look::Kiosk => (purse::KIOSK_SIZE.y / 2.0, -FRAC_PI_2),
        Look::Workshop => (crate::parts::WORKSHOP_SIZE.y / 2.0, FRAC_PI_2),
        _ => (0.0, 0.0),
    };
    Transform::from_xyz(0.0, -down, 0.0).with_rotation(Quat::from_rotation_y(turn))
}

/// From how far one of the three looks shows, and up to how far.
fn range(look: Look, detail: u8, level: Level, drives: bool) -> VisibilityRange {
    let Reach { mut whole, middle } = look.reach(level);
    if drives {
        // Only the whole model has wheels that turn.
        whole = whole.max(ROLLS_WITHIN);
    }
    match detail {
        0 => VisibilityRange::abrupt(0.0, whole),
        1 => VisibilityRange::abrupt(whole, middle),
        _ => VisibilityRange::abrupt(middle, look.last_seen(level).unwrap_or(OUT_OF_SIGHT)),
    }
}

/// A patch shows under the whole model only. Farther away it is a thin line.
fn patch_reach(look: Look, level: Level) -> f32 {
    look.reach(level).whole.clamp(PATCHES_SHOW.0, PATCHES_SHOW.1)
}

fn dress(
    mut commands: Commands,
    (looks, better): (Res<Looks>, Res<Better>),
    asked: Res<ModelDetail>,
    choice: Option<Res<QualityChoice>>,
    waiting: Query<(Entity, &Look, Has<Car>), Without<Dressed>>,
) {
    let level = quality::now(choice);
    let grade = Grade::of(level, *asked);
    for (entity, &look, drives) in &waiting {
        let Some(meshes) = looks.meshes.get(&look) else { continue };
        // The kiosk and the workshop are not on the list of what stands on the map.
        let is_joined =
            !drives && !look.is_plant() && !matches!(look, Look::Kiosk | Look::Workshop);
        let details = if is_joined { 2 } else { 3 };
        let textured = looks.textured.get(&look);
        let rolling = looks.rolling.get(&look).filter(|_| drives);
        commands.entity(entity).insert(Dressed).with_children(|thing| {
            for (detail, mesh) in (0..).zip(meshes).take(details) {
                let mesh = rolling.filter(|_| detail == 0).map_or(mesh, |it| &it.frame);
                let better = better.copy(look, grade).filter(|_| detail == 0);
                let mut thing = thing.spawn((
                    Detail(detail),
                    Streamed,
                    Mesh3d(better.unwrap_or(mesh).clone()),
                    range(look, detail, level, drives),
                    place_of(look),
                ));
                // The far look has plain colours in its corners.
                match textured.filter(|_| detail < 2) {
                    Some(paint) => thing.insert(MeshMaterial3d(paint.clone())),
                    None => thing.insert(MeshMaterial3d(looks.paint.clone())),
                };
            }
            if let Some(mesh) = looks.patches.get(&look) {
                thing.spawn((
                    Lying { mesh: mesh.clone(), reach: patch_reach(look, level), moves: false },
                    Streamed,
                    place_of(look) * patch::raised(),
                ));
            }
            let wheels = rolling.zip(textured).into_iter();
            for (wheel, paint, &at) in
                wheels.flat_map(|(it, paint)| it.at.iter().map(move |at| (&it.wheel, paint, at)))
            {
                let around = Quat::from_rotation_y(if at.x > 0.0 { 0.0 } else { PI });
                thing.spawn((
                    Detail(0),
                    Wheel,
                    Streamed,
                    Mesh3d(wheel.clone()),
                    MeshMaterial3d(paint.clone()),
                    range(look, 0, level, drives),
                    Transform::from_translation(at).with_rotation(around),
                ));
            }
            if let Some(cloth) = looks.cloth.get(&look) {
                thing.spawn((
                    LitCloth,
                    VisibilityRange::abrupt(0.0, CLOTH_SHINES_UP_TO),
                    Mesh3d(cloth.clone()),
                    MeshMaterial3d(looks.shine.clone()),
                    NotShadowCaster,
                    place_of(look),
                    Visibility::Hidden,
                ));
            }
        });
    }
}

fn light_the_cloth(
    light: Option<Res<StreetLight>>,
    looks: Option<Res<Looks>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut cloths: Query<&mut Visibility, With<LitCloth>>,
) {
    let (Some(light), Some(looks)) = (light, looks) else { return };
    let shown = if light.lamps > 0.0 { Visibility::Inherited } else { Visibility::Hidden };
    for mut visibility in &mut cloths {
        visibility.set_if_neq(shown);
    }
    if (light.is_changed() || looks.is_added())
        && let Some(mut shine) = materials.get_mut(&looks.shine)
    {
        shine.base_color = (lamps::on_the_ground() * (THROUGH_THE_CLOTH * light.lamps)).into();
    }
}

/// Something that shows its models.
#[derive(Component)]
pub struct Dressed;

fn follow_the_tier(
    choice: Option<Res<QualityChoice>>,
    asked: Res<ModelDetail>,
    made: Option<(Res<Looks>, Res<Better>)>,
    looks: Query<(&Look, Has<Car>)>,
    mut details: Query<(&Detail, &ChildOf, &mut VisibilityRange, &mut Mesh3d)>,
    mut regions: Query<(&FarTown, &mut VisibilityRange), Without<Detail>>,
    mut patches: Query<(&ChildOf, &mut Lying)>,
) {
    let level = quality::now(choice);
    for (far, mut shown) in &mut regions {
        *shown = far_range(far, level);
    }
    for (thing, mut patch) in &mut patches {
        if let Ok((&look, _)) = looks.get(thing.parent()) {
            patch.reach = patch_reach(look, level);
        }
    }
    for (detail, thing, mut shown, mut mesh) in &mut details {
        if let Ok((&look, drives)) = looks.get(thing.parent()) {
            *shown = range(look, detail.0, level, drives);
            // A car that drives has wheels of its own, and no better copy.
            if detail.0 == 0
                && !drives
                && let Some((plain, better)) = &made
                && let Some([whole, ..]) = plain.meshes.get(&look)
            {
                let shown = better.copy(look, Grade::of(level, *asked)).unwrap_or(whole);
                if mesh.0 != *shown {
                    mesh.0 = shown.clone();
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use std::{
        collections::HashSet,
        time::{Duration, Instant},
    };

    use bevy::{
        log::LogPlugin,
        render::{RenderPlugin, settings::WgpuSettings},
        winit::WinitPlugin,
    };

    use super::*;
    use crate::street;

    /// The most triangles of the town that a rider sees at once on the lowest tier. The ground takes
    /// up to 20,000 of its 60,000, and people, animals and bikes need the rest.
    const MOST_TRIANGLES: usize = 14_000;
    /// The most meshes of the town at once: each one is a draw call.
    const MOST_MESHES: usize = 40;

    /// The meshes of every look, from the real models.
    fn made() -> Made {
        let mut app = App::new();
        let no_graphics = WgpuSettings { backends: None, ..default() };
        app.add_plugins((
            DefaultPlugins
                .set(RenderPlugin { render_creation: no_graphics.into(), ..default() })
                .disable::<WinitPlugin>()
                .disable::<LogPlugin>(),
            TownViewPlugin,
        ))
        .init_resource::<Town>()
        .init_resource::<Shape>();
        app.finish();
        app.cleanup();
        let start = Instant::now();
        while !app.world().contains_resource::<Looks>() {
            app.update();
            assert!(start.elapsed() < Duration::from_secs(20), "the models never load");
        }
        let world = app.world_mut();
        let mut far = world.query::<(&FarTown, &Mesh3d)>();
        let looks = &world.resource::<Looks>().meshes;
        let meshes = world.resource::<Assets<Mesh>>();
        let get = |mesh: &Handle<Mesh>| meshes.get(mesh).cloned().unwrap();
        let far = far.iter(world).map(|(far, mesh)| (far.0, get(&mesh.0))).collect();
        let looks = looks.iter().map(|(&look, details)| (look, details.each_ref().map(get)));
        Made {
            looks: looks.collect(),
            whole: Vec::new(),
            patches: HashMap::new(),
            cloth: HashMap::new(),
            far,
            textures: HashMap::new(),
            rolling: HashMap::new(),
        }
    }

    fn triangles(mesh: &Mesh) -> usize {
        mesh.indices().map_or(0, |order| order.len() / 3)
    }

    fn bounds(mesh: &Mesh) -> (Vec3, Vec3) {
        let corners = mesh.attribute(Mesh::ATTRIBUTE_POSITION).unwrap().as_float3().unwrap();
        let corners = || corners.iter().copied().map(Vec3::from);
        (corners().fold(Vec3::MAX, Vec3::min), corners().fold(Vec3::MIN, Vec3::max))
    }

    #[test]
    fn every_model_fits_its_ground_and_the_town_fits_the_lowest_tier() {
        let Made { looks, far, .. } = made();
        let far: Vec<_> = far
            .iter()
            .map(|(region, mesh)| {
                let (low, high) = bounds(mesh);
                let middle = middle_of(*region);
                (*region, triangles(mesh), (low + middle, high + middle))
            })
            .collect();
        for look in Look::all() {
            let details = &looks[&look];
            let [_, middle, far] = details.each_ref().map(triangles);
            assert!(
                middle <= look.most_from_afar()[0] && (1..=look.most_from_afar()[1]).contains(&far),
                "{look:?}"
            );
            if let Look::Vehicle(kind) = look {
                assert!(triangles(&details[0]) > middle, "{kind:?} has no model");
                let half = look.size() / 2.0;
                for (low, high) in details.each_ref().map(bounds) {
                    let fits = low.x > -half.x - 0.06 && low.z > -half.z - 0.06 && low.y > -0.06;
                    assert!(fits && high.x < half.x + 0.06 && high.z < half.z + 0.06, "{kind:?}");
                }
            }
            if let Look::Building(kind, _) = look {
                let (low, high) = bounds(&details[0]);
                let size = look.size();
                let (width, depth) = (high.x - low.x, high.z - low.z);
                // Only parasols and roofs reach over the edge.
                assert!(width < size.x + 0.8 && depth < size.z + 0.8, "{kind:?}: {width} {depth}");
                assert!(width > size.x * 0.8 && depth > size.z * 0.5, "{kind:?}: {width} {depth}");
                assert!(low.y > -0.2 && low.y < 0.2, "{kind:?} floats");
            }
        }

        let map = street::map();
        let buildings = map.buildings().into_iter();
        let buildings =
            buildings.map(|it| (Vec2::from(it.area.middle()), Look::of(it.kind, it.variant)));
        let objects =
            map.objects().into_iter().map(|it| (Vec2::from(it.at), Look::Object(it.kind)));
        let lamps = map.lamps().into_iter().map(|it| (Vec2::from(it.at), Look::Lamp));
        let vehicles = map.vehicles().into_iter();
        let vehicles = vehicles.map(|it| {
            // Each paint is a draw call of its own.
            let paint = coats::coat_of(it.kind, it.variant).map(std::ptr::from_ref);
            (Vec2::from(it.area.middle()), Look::Vehicle(it.kind), paint)
        });
        let town: Vec<_> = buildings
            .chain(objects)
            .chain(lamps)
            .map(|(at, look)| (at, look, None))
            .chain(vehicles)
            .collect();
        let (mut worst, mut most_meshes) = ((0, Vec2::ZERO), 0);
        for street in &map.streets {
            let (from, to) = (Vec2::from(street.from), Vec2::from(street.to));
            let ahead = (to - from).normalize();
            for step in 0..=(street.length() / 5.0) as u16 {
                let eye = from + ahead * 5.0 * f32::from(step);
                for looking in [ahead, -ahead] {
                    let (mut seen, mut meshes) = (0, HashSet::new());
                    // 45 degrees to each side is more than a wide phone shows. What stands at the
                    // edge of the view shows too.
                    let shows = |at: Vec2, half: f32| {
                        let inner = at - eye + looking * half * std::f32::consts::SQRT_2;
                        inner.dot(looking) > inner.length() * std::f32::consts::FRAC_1_SQRT_2
                    };
                    for (region, count, (low, high)) in &far {
                        let away = middle_of(*region).xz().distance(eye);
                        let is_near = region.is_none() || away < FAR_WHEN_LIGHT;
                        if is_near
                            && shows(low.midpoint(*high).xz(), (high - low).xz().length() / 2.0)
                        {
                            seen += count;
                            meshes.insert((None, None, *region, 0));
                        }
                    }
                    for &(at, look, paint) in &town {
                        // The camera is 4 metres above the road.
                        let near = at.distance(eye).hypot(4.0);
                        let reach = look.reach(Level::Light);
                        let last = look.last_seen(Level::Light).unwrap_or(250.0);
                        let gone = if look.is_plant() { last } else { reach.middle };
                        if near > gone || !shows(at, look.size().xz().length() / 2.0) {
                            continue;
                        }
                        let detail =
                            usize::from(near >= reach.whole) + usize::from(near >= reach.middle);
                        seen += triangles(&looks[&look][detail]);
                        meshes.insert((Some(look), paint, None, detail));
                    }
                    if seen > worst.0 {
                        worst = (seen, eye);
                    }
                    most_meshes = most_meshes.max(meshes.len());
                }
            }
        }
        println!("{} triangles at {}, {most_meshes} meshes", worst.0, worst.1);
        assert!(worst.0 <= MOST_TRIANGLES, "{} triangles at {}", worst.0, worst.1);
        assert!(most_meshes <= MOST_MESHES, "{most_meshes} meshes");
    }
}
