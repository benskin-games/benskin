use std::{
    collections::{HashMap, HashSet},
    sync::{Arc, LazyLock},
    time::{Duration, Instant},
};

use benskin_sim::{
    clutter::clutter,
    map::{BuildingKind, Map},
    region::Region as Place,
    relief::Relief,
};
use bevy::{
    log::LogPlugin,
    render::{RenderPlugin, settings::WgpuSettings},
    winit::WinitPlugin,
};

use super::*;
use super::{
    far::{FAR_WHEN_LIGHT, Region, middle_of},
    far_groups::Together,
};
use crate::{
    coats,
    ground::{Shape, Town},
    soup::Soup,
    street,
    town::is_scenery,
};

mod afar;
mod ahead;
mod far_boxes;
mod far_inside;
mod moss;
mod moving;
mod solids;
mod standing;
mod walls;

/// The most triangles of the town that a rider sees at once on the lowest tier. The ground takes
/// up to 20,000 of its 90,000, and people, animals and bikes need the rest.
const MOST_TRIANGLES: usize = 21_000;
/// The most meshes of the town at once: each one is a draw call.
const MOST_MESHES: usize = 40;

/// What the real models give.
struct Made {
    looks: HashMap<Look, [Mesh; 3]>,
    cloth: HashMap<Look, [Mesh; 2]>,
    food: HashMap<Look, [Mesh; 2]>,
    far: Vec<(Region, Mesh)>,
    from_afar: HashMap<Look, Arc<Soup>>,
}

/// The meshes of every look, from the real models. They load once for all tests: twice at the same
/// time took over a minute on a busy machine.
static MADE: LazyLock<Made> = LazyLock::new(made);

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
    app.world_mut().resource_mut::<Loading>().everything = true;
    app.finish();
    app.cleanup();
    let start = Instant::now();
    while !app.world().resource::<Loading>().is_done() {
        app.update();
        // They take 23 s on a free machine, and over 60 s on one that is busy with other tests.
        assert!(start.elapsed() < Duration::from_secs(180), "the models never load");
    }
    let world = app.world_mut();
    // The groups show the same houses as their parts, never both at once.
    let mut far = world.query_filtered::<(&FarTown, &Mesh3d), Without<Together>>();
    let Looks { meshes: looks, cloth, food, .. } = world.resource::<Looks>();
    let meshes = world.resource::<Assets<Mesh>>();
    let get = |mesh: &Handle<Mesh>| meshes.get(mesh).cloned().unwrap();
    let far = far.iter(world).map(|(far, mesh)| (far.0, get(&mesh.0))).collect();
    let food = food.iter().map(|(&look, (copies, _))| (look, copies.each_ref().map(get)));
    let food: HashMap<_, _> = food.collect();
    let looks = looks.iter().map(|(&look, details)| {
        let [near, middle, far] = details.each_ref().map(get);
        let near = match food.get(&look) {
            Some([_, light]) if !light_copies::is_only_food(look) => together(&near, light),
            Some([_, light]) => light.clone(),
            None => near,
        };
        (look, [near, middle, far])
    });
    let cloth = cloth.iter().map(|(&look, copies)| (look, copies.each_ref().map(get)));
    let from_afar = world.resource::<FarTowns>().from_afar.clone();
    Made { looks: looks.collect(), cloth: cloth.collect(), food, far, from_afar }
}

/// The shape of a stall and its food, without colours.
fn together(stall: &Mesh, food: &Mesh) -> Mesh {
    let [mut both, food] = [stall, food].map(|mesh| {
        let corners = mesh.attribute(Mesh::ATTRIBUTE_POSITION).unwrap().clone();
        Mesh::new(mesh.primitive_topology(), mesh.asset_usage)
            .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, corners)
            .with_inserted_indices(mesh.indices().unwrap().clone())
    });
    both.merge(&food).unwrap();
    both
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
    let Made { looks, far, .. } = &*MADE;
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
                // Its mirrors and its ladder may reach a little over the edge.
                let edge = half + 0.14;
                let fits = low.x > -edge.x && low.z > -edge.z && low.y > -0.001;
                assert!(fits && high.x < edge.x && high.z < edge.z, "{kind:?}: {low} {high}");
            }
        }
        if let Look::Building(kind, _) = look {
            let (low, high) = bounds(&details[0]);
            let size = look.size();
            let (width, depth) = (high.x - low.x, high.z - low.z);
            // Only parasols and roofs reach over the edge.
            assert!(width < size.x + 0.8 && depth < size.z + 0.8, "{kind:?}: {width} {depth}");
            assert!(width > size.x * 0.8 && depth > size.z * 0.5, "{kind:?}: {width} {depth}");
            // A house on a hill has a foundation in the ground.
            let deepest = if kind == BuildingKind::HillHouse { -1.0 } else { -0.2 };
            assert!(low.y > deepest && low.y < 0.2, "{kind:?} floats");
        }
    }

    fits_the_lowest_tier(&street::map(), far);
}

#[test]
fn the_other_maps_fit_the_lowest_tier() {
    // The large town has a test of its own. In the forest, trees fill the picture and not houses.
    let is_open = |place: &Place| !matches!(place, Place::LargeTown | Place::ForestVillage);
    for place in Place::ALL.into_iter().filter(is_open) {
        let map = Map::of(place, street::SEED);
        let shape = Shape(Relief::of(&map));
        let far = far::joined_at_once(built::all_things(&map, &shape), &MADE.from_afar);
        println!("{place:?}:");
        fits_the_lowest_tier(&map, &far);
    }
}

/// Looks along every street of a map, both ways. `far` is what stands in for its houses from far.
fn fits_the_lowest_tier(map: &Map, far: &[(Region, Mesh)]) {
    let Made { looks, food, .. } = &*MADE;
    let far: Vec<_> = far
        .iter()
        .map(|(region, mesh)| {
            let (low, high) = bounds(mesh);
            let middle = middle_of(*region);
            (*region, triangles(mesh), (low + middle, high + middle))
        })
        .collect();
    let buildings = map.buildings().into_iter();
    let buildings =
        buildings.map(|it| (Vec2::from(it.area.middle()), Look::of(it.kind, it.variant)));
    let objects = map.objects().into_iter().map(|it| {
        let at = Vec2::from(it.at);
        (at, Look::of_object(it.kind, at).on(Level::Light))
    });
    let lamps = map.lamps().into_iter().map(|it| (Vec2::from(it.at), Look::Lamp));
    let vehicles = map.vehicles().into_iter();
    let vehicles = vehicles.map(|it| {
        // Each paint is a draw call of its own.
        let paint = coats::coat_of(it.kind, it.variant).map(std::ptr::from_ref);
        (Vec2::from(it.area.middle()), Look::Vehicle(it.kind), paint)
    });
    // Of what people keep beside their house, only the water of a washer shows here.
    let water = clutter(map).into_iter().filter(|it| !is_scenery(it.kind));
    let water = water.map(|it| (Vec2::from(it.area.middle()), Look::Beside(it.kind)));
    let town: Vec<_> = buildings
        .chain(objects)
        .chain(water)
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
                    if is_near && shows(low.midpoint(*high).xz(), (high - low).xz().length() / 2.0)
                    {
                        seen += count;
                        meshes.insert((None, None, *region, 0));
                    }
                }
                for &(at, look, paint) in &town {
                    // The camera is 4 metres above the road.
                    let near = at.distance(eye).hypot(4.0);
                    let reach = look.reach(Level::Light);
                    // Up to where `town.rs` keeps it, when it does not go away before.
                    let kept = if look.is_plant() { 250.0 } else { 440.0 };
                    let last = look.last_seen(Level::Light).unwrap_or(kept);
                    let gone = if look.stands_alone() { last } else { reach.middle };
                    if near > gone || !shows(at, look.size().xz().length() / 2.0) {
                        continue;
                    }
                    let detail =
                        usize::from(near >= reach.whole) + usize::from(near >= reach.middle);
                    seen += triangles(&looks[&look][detail]);
                    meshes.insert((Some(look), paint, None, detail));
                    if detail == 0 && food.contains_key(&look) {
                        meshes.insert((Some(look), None, None, usize::MAX));
                    }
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

#[test]
fn the_light_through_a_round_parasol_is_round_too() {
    let Made { cloth, .. } = &*MADE;
    assert!(!cloth.is_empty());
    for (look, [plain, round]) in cloth {
        assert!(triangles(round) > triangles(plain), "{look:?}");
    }
}

#[test]
fn food_has_the_size_that_it_flies_with_and_a_light_copy() {
    let Made { food, .. } = &*MADE;
    let stalls = food.keys().filter(|look| matches!(look, Look::Building(..))).count();
    assert!(stalls >= 9, "only {stalls} stalls have food with a picture");
    for (&look, [whole, light]) in food {
        assert!(triangles(light) * 2 < triangles(whole), "{look:?}");
        if let Look::Ware(name) = look {
            assert!(triangles(whole) <= 8_500 && triangles(light) <= 1_350, "{name}");
            for (low, high) in [whole, light].map(bounds) {
                let off = (high - low - look.size()).abs().max_element();
                assert!(off < 0.12 && low.y.abs() < 0.02, "{name} is {off} m off");
            }
        }
    }
}
