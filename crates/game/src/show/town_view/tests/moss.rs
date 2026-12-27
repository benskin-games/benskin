//! A house keeps its moss at every distance.

use bevy::mesh::VertexAttributeValues;

use super::{near::Standing, *};
use crate::roof_garden::has_an_old_roof;
use benskin_sim::quality::{Platform, Quality};

/// From one place to the next, in metres.
const EVERY: f32 = 0.3;

/// The places of a model from above, and whether what the rain falls on there may have moss.
fn from_above(mesh: &Mesh) -> HashMap<IVec2, (f32, bool)> {
    let corners = mesh.attribute(Mesh::ATTRIBUTE_POSITION).unwrap().as_float3().unwrap();
    let Some(VertexAttributeValues::Float32x4(colors)) = mesh.attribute(Mesh::ATTRIBUTE_COLOR)
    else {
        return HashMap::new();
    };
    let order: Vec<usize> = mesh.indices().unwrap().iter().collect();
    let mut seen: HashMap<IVec2, (f32, bool)> = HashMap::new();
    for triangle in order.as_chunks::<3>().0 {
        let [a, b, c] = triangle.map(|at| Vec3::from(corners[at]));
        let area = (b - a).xz().perp_dot((c - a).xz());
        // Nobody sees the back of a triangle, such as the underside of a sheet.
        if area > -1e-6 {
            continue;
        }
        let low = (a.min(b).min(c).xz() / EVERY).ceil().as_ivec2();
        let high = (a.max(b).max(c).xz() / EVERY).floor().as_ivec2();
        for (x, z) in (low.x..=high.x).flat_map(|x| (low.y..=high.y).map(move |z| (x, z))) {
            let at = Vec2::new(x as f32, z as f32) * EVERY - a.xz();
            let one = at.perp_dot((c - a).xz()) / area;
            let other = (b - a).xz().perp_dot(at) / area;
            let up = a.y + (b.y - a.y) * one + (c.y - a.y) * other;
            let place = seen.entry(IVec2::new(x, z)).or_insert((f32::MIN, false));
            if one >= 0.0 && other >= 0.0 && one + other <= 1.0 && up > place.0 {
                *place = (up, colors[triangle[0]][3] > 63.0);
            }
        }
    }
    seen.retain(|_, (up, _)| *up > f32::MIN);
    seen
}

#[test]
fn a_roof_with_moss_has_it_from_near_and_from_far() {
    let mut count = 0;
    let mut bald = Vec::new();
    for (look, copies) in &MADE.looks {
        let [near, middle, far] = copies.each_ref().map(from_above);
        let mossy: Vec<_> = near.iter().filter(|(_, it)| it.1).collect();
        if mossy.len() < 50 {
            continue;
        }
        count += 1;
        // Where the simpler copy has a roof at all: it leaves out small ones.
        let share = |copy: &HashMap<IVec2, (f32, bool)>| {
            let there = mossy.iter().filter_map(|(at, (up, _))| {
                copy.get(at).filter(|it| (it.0 - up).abs() < 1.0).map(|it| it.1)
            });
            let there: Vec<bool> = there.collect();
            let kept = there.iter().filter(|it| **it).count();
            if there.is_empty() { 1.0 } else { kept as f32 / there.len() as f32 }
        };
        let (middle, far) = (share(&middle), share(&far));
        if middle.min(far) < 0.7 {
            bald.push(format!("{look:?}: {middle:.2} of its moss further, {far:.2} from far"));
        }
    }
    assert!(count > 20, "{count} looks have moss");
    assert!(bald.is_empty(), "{}", bald.join("\n"));
}

/// The detailed copies of the houses with old roofs, from the real models.
fn detailed() -> HashMap<Look, [Mesh; 2]> {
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
    .init_resource::<Shape>()
    .insert_resource(QualityChoice { tier: Quality::High, platform: Platform::Computer });
    app.finish();
    app.cleanup();
    app.update();
    let looks: Vec<Look> = Look::all()
        .filter(|look| has_an_old_roof(*look))
        .map(|look| look.on(Level::Full))
        .filter(|look| *look != look.plain())
        .collect();
    // Only these stand on the map, all beside the player.
    let standing = looks.iter().map(|&look| Standing { at: Vec2::ZERO, look }).collect();
    app.world_mut().resource_mut::<Loading>().standing = standing;
    let start = Instant::now();
    let is_there = |app: &App| {
        let known = &app.world().resource::<Looks>().meshes;
        looks.iter().all(|look| known.contains_key(look))
    };
    while !is_there(&app) {
        app.update();
        assert!(start.elapsed() < Duration::from_secs(180), "the models never load");
    }
    let meshes = app.world().resource::<Assets<Mesh>>();
    let known = app.world().resource::<Looks>();
    let copies = |look: &Look| {
        let [near, middle, _] = &known.meshes[look];
        assert!(known.mossy.contains_key(look), "{look:?} cannot show its moss");
        [near, middle].map(|mesh| meshes.get(mesh).cloned().unwrap())
    };
    looks.iter().map(|look| (*look, copies(look))).collect()
}

#[test]
fn a_detailed_house_has_the_moss_of_the_plain_one() {
    let mut count = 0;
    let mut wrong = Vec::new();
    for (look, copies) in detailed() {
        let plain = from_above(&MADE.looks[&look.plain()][0]);
        let mossy: Vec<_> = plain.iter().filter(|(_, it)| it.1).map(|it| it.0).collect();
        if mossy.len() < 50 {
            continue;
        }
        count += 1;
        for copy in &copies {
            let seen = from_above(copy);
            let kept = mossy.iter().filter(|at| seen.get(*at).is_some_and(|it| it.1)).count();
            let all = seen.values().filter(|it| it.1).count();
            let [share, more] = [kept, all].map(|it| it as f32 / mossy.len() as f32);
            // Some sheets of the plain kitchen have no moss, and it has only a few.
            if share < 0.7 || more > 1.7 {
                wrong.push(format!("{look:?}: {share:.2} of the moss, {more:.2} times as wide"));
            }
        }
    }
    assert!(count > 10, "{count} detailed looks have moss");
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}
