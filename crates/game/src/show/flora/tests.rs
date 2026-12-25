use super::*;
use crate::street;

fn plants() -> impl Iterator<Item = Look> {
    Look::all().filter(|look| look.is_plant())
}

#[test]
fn a_plant_has_fewer_triangles_from_further_away() {
    for look in plants() {
        let count = |detail| grown(look, detail).unwrap().triangles();
        let all = [Detail::Best, Detail::Good, Detail::Some, Detail::Far].map(count);
        println!("{look:?}: {all:?}");
        assert!(all.is_sorted_by(|more, less| more > less), "{look:?}: {all:?}");
        let [most, most_far] = look.most_from_afar();
        assert!(all[0] < 6_000 && all[2] <= most && all[3] <= most_far, "{look:?}: {all:?}");
    }
}

#[test]
fn a_plant_stands_on_the_ground_and_keeps_its_size() {
    for look in plants() {
        let bounds = |detail| {
            let corners = || grown(look, detail).unwrap().faces().into_iter().flatten();
            (corners().fold(Vec3::MAX, Vec3::min), corners().fold(Vec3::MIN, Vec3::max))
        };
        let (low, high) = bounds(Detail::Best);
        assert!((-0.6..0.02).contains(&low.y), "{look:?} starts at {low}");
        let (_, far) = bounds(Detail::Far);
        assert!((0.7..1.35).contains(&(far.y / high.y)), "{look:?}: {high} and {far}");
    }
}

#[test]
fn no_branch_goes_through_a_wall() {
    let map = street::map();
    let solid = Solid::of(&map);
    let mut shapes = Shapes::default();
    let mut through = Vec::new();
    for object in map.objects() {
        let foot = Vec3::new(object.at.0, 0.0, object.at.1);
        let look = Look::of_object(object.kind, foot.xz());
        if !look.is_plant() {
            continue;
        }
        let place = as_it_grew(look, foot, &solid, &mut shapes);
        let corners: Vec<Vec3> = grown(look, Detail::Some)
            .unwrap()
            .faces()
            .into_iter()
            .flatten()
            .map(|at| foot + place.transform_point(at))
            .collect();
        for building in map.buildings() {
            let is_inside = |at: &Vec3| {
                at.y < building.height && building.area.grown(-0.1).contains(at.x, at.z)
            };
            if corners.iter().any(is_inside) {
                through.push((look, building.kind, foot));
            }
        }
    }
    assert!(through.is_empty(), "{through:?}");
}
