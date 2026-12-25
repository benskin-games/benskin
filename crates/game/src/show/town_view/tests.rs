use std::{
    collections::{BTreeSet, HashMap, HashSet},
    sync::LazyLock,
    time::{Duration, Instant},
};

use bevy::{
    log::LogPlugin,
    render::{RenderPlugin, settings::WgpuSettings},
    winit::WinitPlugin,
};

use super::*;
use super::{
    built::all_things,
    far::{FAR_WHEN_LIGHT, Region, middle_of},
    near::{Standing, needs, standing_on},
};
use crate::{
    coats,
    ground::{Shape, Town},
    street,
};

mod standing;

/// The most triangles of the town that a rider sees at once on the lowest tier. The ground takes
/// up to 20,000 of its 90,000, and people, animals and bikes need the rest.
const MOST_TRIANGLES: usize = 21_000;
/// The most meshes of the town at once: each one is a draw call.
const MOST_MESHES: usize = 40;

/// What the real models give.
struct Made {
    looks: HashMap<Look, [Mesh; 3]>,
    cloth: HashMap<Look, [Mesh; 2]>,
    far: Vec<(Region, Mesh)>,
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
        assert!(start.elapsed() < Duration::from_secs(60), "the models never load");
    }
    let world = app.world_mut();
    let mut far = world.query::<(&FarTown, &Mesh3d)>();
    let Looks { meshes: looks, cloth, .. } = world.resource::<Looks>();
    let meshes = world.resource::<Assets<Mesh>>();
    let get = |mesh: &Handle<Mesh>| meshes.get(mesh).cloned().unwrap();
    let far = far.iter(world).map(|(far, mesh)| (far.0, get(&mesh.0))).collect();
    let looks = looks.iter().map(|(&look, details)| (look, details.each_ref().map(get)));
    let cloth = cloth.iter().map(|(&look, copies)| (look, copies.each_ref().map(get)));
    Made { looks: looks.collect(), cloth: cloth.collect(), far }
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
    let objects = map.objects().into_iter().map(|it| (Vec2::from(it.at), Look::Object(it.kind)));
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

#[test]
fn the_light_through_a_round_parasol_is_round_too() {
    let Made { cloth, .. } = &*MADE;
    assert!(!cloth.is_empty());
    for (look, [plain, round]) in cloth {
        assert!(triangles(round) > triangles(plain), "{look:?}");
    }
}

/// The files that the game needs before the player sees the first map, on any level.
#[test]
fn the_list_of_the_first_models_is_right() {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../scripts/first-models.txt");
    let standing: Vec<Standing> = {
        let (map, shape) = (street::map(), Shape::default());
        standing_on(&map, &all_things(&map, &shape))
    };
    let first: BTreeSet<_> =
        [Level::Least, Level::Light, Level::Medium, Level::Strong, Level::Full]
            .into_iter()
            .flat_map(|level| needs(&standing, Vec2::ZERO, level))
            .filter(|(_, need)| need.at_the_start)
            .flat_map(|(look, _)| files::names(look))
            .collect();
    let right = first.into_iter().fold(String::new(), |all, name| all + name + "\n");
    if std::env::var_os("BENSKIN_WRITE_LISTS").is_some() {
        std::fs::write(path, &right).unwrap();
    }
    let list = std::fs::read_to_string(path).unwrap_or_default();
    assert!(
        list == right,
        "other models stand near the start now: run `just first-models`, and check `just size`"
    );
}
