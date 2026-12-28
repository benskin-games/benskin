//! The mesh of one part of the map as it looks from far.

use std::{collections::HashMap, sync::Arc};

use bevy::{asset::RenderAssetUsages, prelude::*};

use super::{
    built::{BuiltThing, boxed, frame_of},
    far::middle_of,
    far_groups::{Tall, Whole, is_tall},
    far_near::is_a_house,
    making::{FAR, PLAIN},
};
use crate::{measured::measured, soup::Soup, town_look::Look, work};

/// The roof of what stands in for a house: its colour, and its share of the height.
const ROOF: (Color, f32) = (Color::srgb_u8(0x9a, 0x7d, 0x6c), 0.14);

/// The mesh of a part to show, the same to keep, and that of what is tall. Where it is split, also that of what
/// is no house, if there is any.
pub(super) type Joined = (Mesh, Whole, Tall, Option<Option<Mesh>>);

/// The far looks of all these things in one mesh, those of the tall ones, and those of what is no house.
pub(super) async fn joined(
    things: Arc<Vec<BuiltThing>>,
    known: HashMap<Look, Arc<Soup>>,
    is_split: bool,
) -> Joined {
    let [mut all, mut tall, mut others] = [(); 3].map(|()| Soup::default());
    let mut plain: HashMap<Look, Soup> = HashMap::new();
    for thing in things.iter() {
        let BuiltThing { look, place, region, coat } = thing;
        work::pause().await;
        let place = place.with_translation(place.translation - middle_of(*region));
        let painted = coat.filter(|_| known.contains_key(look)).map(|coat| {
            let shape = |boxes: &[(Vec3, Vec3, Option<Color>)]| {
                boxed(boxes, PLAIN.to_linear().to_f32_array())
                    .simpler_inside(look.most_from_afar()[1], FAR)
            };
            let mut boxes = look.frame();
            let before = shape(&boxes);
            coat.paint(&mut boxes);
            let after = shape(&boxes);
            known.get(look).map_or_else(|| after.clone(), |it| it.in_a_coat(&before, &after))
        });
        let far = match (&painted, known.get(look)) {
            (Some(painted), _) => painted,
            (None, Some(far)) => far,
            (None, None) => plain.entry(*look).or_insert_with(|| stand_in(*look)),
        };
        all.stand(far, place);
        if is_tall(thing) {
            tall.stand(far, place);
        }
        if is_split && !is_a_house(*look) {
            others.stand(far, place);
        }
    }
    work::pause().await;
    let mesh_of = |shapes: &Soup| {
        let mut mesh = shapes.mesh_with_faces();
        // It loses the triangles of what breaks, so it stays in RAM too: see `gone`.
        mesh.asset_usage = RenderAssetUsages::default();
        measured(mesh)
    };
    let mesh = mesh_of(&all);
    let others = is_split.then(|| (others.len() > 0).then(|| mesh_of(&others)));
    (mesh.clone(), Whole(Arc::new(mesh)), Tall::of(&tall), others)
}

/// What stands in for something whose files are not there yet: its frame, or a plain house with a roof.
fn stand_in(look: Look) -> Soup {
    let walls = PLAIN.to_linear().to_f32_array();
    let frame = frame_of(look, walls);
    if frame.len() > 0 {
        return frame;
    }
    let size = look.size();
    if size.y < 2.0 {
        return Soup::boxed(Vec3::Y * size.y / 2.0, size, walls);
    }
    let (color, share) = ROOF;
    let (roof, wall) = (size.y * share, size.y * (1.0 - share));
    let inside = Vec3::new(0.9, 1.0, 0.9);
    let mut house = Soup::boxed(Vec3::Y * wall / 2.0, size.with_y(wall) * inside, walls);
    let roof = Soup::boxed(
        Vec3::Y * (wall + roof / 2.0),
        size.with_y(roof),
        color.to_linear().to_f32_array(),
    );
    house.add(&roof, Transform::IDENTITY);
    house
}

#[cfg(test)]
mod tests {
    use benskin_sim::map::BuildingKind;

    use super::*;

    const HOUSE: Look = Look::Building(BuildingKind::House, 0);

    #[test]
    fn a_plain_house_is_as_large_as_the_real_one() {
        let (low, high) = {
            let house = stand_in(HOUSE).mesh();
            let corners = house.attribute(Mesh::ATTRIBUTE_POSITION).unwrap().as_float3().unwrap();
            let corners = || corners.iter().copied().map(Vec3::from);
            (corners().fold(Vec3::MAX, Vec3::min), corners().fold(Vec3::MIN, Vec3::max))
        };
        assert!((high - low).abs_diff_eq(HOUSE.size(), 0.01));
    }
}
