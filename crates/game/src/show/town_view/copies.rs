//! Joins the models of a look, and says what stands in for those full of fruit. They have too many
//! triangles for the light levels, and too many small parts to leave out one by one. So each has a
//! light copy, and from some way off a plain body with a heap on it. The crates of bottles stand like
//! the sheets of a roof, which become one board from far, so plain boxes stand in for them.

use std::{collections::HashMap, f32::consts::TAU};

use bevy::prelude::*;

use super::making::PLAIN;
use crate::{
    soup::Soup,
    town_look::{Look, Part},
};

const RED: Color = Color::srgb_u8(0xc8, 0x36, 0x2b);
const DARK_RED: Color = Color::srgb_u8(0x96, 0x28, 0x20);
const GREEN: Color = Color::srgb_u8(0x3f, 0x7d, 0x3a);
const DARK_GREEN: Color = Color::srgb_u8(0x2c, 0x5a, 0x2a);
const ORANGE: Color = Color::srgb_u8(0xd8, 0x72, 0x38);
const YELLOW: Color = Color::srgb_u8(0xe8, 0xb6, 0x2c);
const BLUE: Color = Color::srgb_u8(0x2f, 0x63, 0xa6);
const CANE: Color = Color::srgb_u8(0xa8, 0x72, 0x4c);
const DARK_CANE: Color = Color::srgb_u8(0x82, 0x54, 0x3a);
const OLD_WOOD: Color = Color::srgb_u8(0x7a, 0x55, 0x40);
const GREY_WOOD: Color = Color::srgb_u8(0x6a, 0x64, 0x5a);
/// How many bumps the edge of a heap has.
const SIDES: u8 = 10;

/// A model full of fruit.
pub(super) struct Fruit {
    /// The file of its light copy. It shows the texture of the whole model.
    pub(super) light: &'static str,
    /// Half the width and half the depth of the heap, and how high it starts and ends, in metres.
    half: Vec2,
    up: (f32, f32),
    colors: [Color; 2],
    is_round: bool,
}

/// What stands in for the model of this name, if it is full of fruit.
pub(super) fn fruit(model: &str) -> Option<Fruit> {
    let basket = |light, colors| Fruit {
        light,
        half: Vec2::splat(0.23),
        up: (0.25, 0.37),
        colors,
        is_round: true,
    };
    let crate_of = |light, colors| Fruit {
        light,
        half: Vec2::new(0.25, 0.165),
        up: (0.21, 0.31),
        colors,
        is_round: false,
    };
    Some(match model {
        "prop-basket-peppers" => basket("prop-basket-peppers-light", [GREEN, DARK_GREEN]),
        "prop-basket-tomatoes" => basket("prop-basket-tomatoes-light", [RED, DARK_RED]),
        "prop-crate-mangoes" => crate_of("prop-crate-mangoes-light", [YELLOW, ORANGE]),
        "prop-crate-oranges" => crate_of("prop-crate-oranges-light", [ORANGE, YELLOW]),
        "prop-crate-tomatoes" => crate_of("prop-crate-tomatoes-light", [RED, DARK_RED]),
        _ => return None,
    })
}

/// Which files a look is made of.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Copy {
    Whole,
    /// The light copy of each model that has one.
    Light,
    /// Nothing in the place of the models that have a stand-in.
    WithoutStandIns,
}

/// All the models of a look together, or a plain box when one of them is missing.
pub(super) fn soup_of(look: Look, models: &HashMap<&'static str, Soup>, copy: Copy) -> Soup {
    let mut soup = Soup::default();
    for part in look.parts() {
        match part {
            Part::Plain(middle, size, color) => {
                let plain = Soup::boxed(middle, size, color.to_linear().to_f32_array());
                soup.add(&plain, Transform::IDENTITY);
            }
            Part::Model(name, place) => {
                if copy == Copy::WithoutStandIns && stand_in(name).is_some() {
                    continue;
                }
                let light = fruit(name).filter(|_| copy == Copy::Light);
                let light = light.and_then(|it| models.get(it.light));
                let Some(model) = light.or_else(|| models.get(name)) else {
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

/// The plain shape that stands in for this model from some way off, if its own largest parts would not
/// look like it.
fn stand_in(model: &str) -> Option<Soup> {
    if model == "prop-bottle-crates" {
        // The middle and the colour of each crate.
        let crates = [
            (-0.44, 0.135, 0.01, YELLOW),
            (0.0, 0.135, 0.0, RED),
            (0.44, 0.135, 0.0, YELLOW),
            (-0.42, 0.4, 0.02, BLUE),
            (0.03, 0.4, 0.0, YELLOW),
            (-0.39, 0.67, -0.02, RED),
        ];
        let mut all = Soup::default();
        for (x, y, z, color) in crates {
            let (middle, size) = (Vec3::new(x, y, z), Vec3::new(0.4, 0.26, 0.3));
            let one = Soup::boxed(middle, size, color.to_linear().to_f32_array());
            all.add(&one, Transform::IDENTITY);
        }
        return Some(all);
    }
    let fruit = fruit(model)?;
    let mut all = fruit.body();
    all.add(&fruit.heap(), Transform::IDENTITY);
    Some(all)
}

/// Everything that stands in for models of this look, if anything does.
pub(super) fn stand_ins_of(look: Look) -> Option<Soup> {
    let places = look.parts().into_iter().filter_map(|part| match part {
        Part::Model(name, place) => Some((stand_in(name)?, place)),
        Part::Plain(..) => None,
    });
    places.fold(None, |all, (soup, place)| {
        let mut all = all.unwrap_or_default();
        Soup::add(&mut all, &soup, place);
        Some(all)
    })
}

/// The corner of a ring with this many sides, on a circle of 1.
fn on_a_ring(side: u8, sides: u8) -> Vec2 {
    Vec2::from_angle(f32::from(side) * TAU / f32::from(sides))
}

impl Fruit {
    /// The basket or the crate, without its bottom.
    fn body(&self) -> Soup {
        let rim = self.up.0;
        if !self.is_round {
            // Two boards on each side, of different woods.
            let size = Vec3::new(0.55, rim / 2.0 - 0.01, 0.38);
            let board = |up: f32, wide: f32, color: Color| {
                let size = size * Vec3::new(wide, 1.0, wide);
                Soup::boxed(Vec3::Y * rim * up, size, color.to_linear().to_f32_array())
            };
            let mut body = board(0.25, 0.98, OLD_WOOD);
            body.add(&board(0.78, 1.0, GREY_WOOD), Transform::IDENTITY);
            return body;
        }
        let colors = [CANE, DARK_CANE].map(|it| it.to_linear().to_f32_array());
        let at = |side: u8, ring: f32, up: f32| {
            let turn = on_a_ring(side, SIDES) * ring;
            Vec3::new(turn.x, up, turn.y)
        };
        let triangles = (0..SIDES).flat_map(|side| {
            let (foot, foot_beside) = (at(side, 0.17, 0.0), at(side + 1, 0.17, 0.0));
            let (top, top_beside) = (at(side, 0.255, rim + 0.02), at(side + 1, 0.255, rim + 0.02));
            [
                ([foot, top, foot_beside], colors[0]),
                ([foot_beside, top, top_beside], colors[usize::from(side % 2)]),
            ]
        });
        Soup::flat(triangles)
    }

    /// A heap with bumps and patches of both colours, open below: nobody sees that.
    fn heap(&self) -> Soup {
        let (low, high) = self.up;
        let at = |ring: f32, side: u8, height: f32| {
            let turn = on_a_ring(side, SIDES) * ring;
            let bump = if side.is_multiple_of(2) { 1.0 } else { 0.75 };
            // The heap of a crate reaches into its corners.
            let turn =
                if self.is_round { turn } else { turn / turn.abs().max_element().max(0.8) * ring };
            Vec3::new(
                turn.x * self.half.x,
                low + (high - low) * height * bump,
                turn.y * self.half.y,
            )
        };
        let colors = self.colors.map(|it| it.to_linear().to_f32_array());
        let triangles = (0..SIDES).flat_map(|side| {
            let (outer, next) = (at(1.0, side, 0.0), at(1.0, side + 1, 0.0));
            let (inner, beside) = (at(0.7, side, 0.75), at(0.7, side + 1, 0.75));
            let top = Vec3::Y * high;
            let [one, other] = [0, 1].map(|it| colors[usize::from(it == side % 3)]);
            [
                ([outer, inner, next], one),
                ([next, inner, beside], other),
                ([inner, top, beside], one),
            ]
        });
        Soup::flat(triangles)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_heap_looks_upwards_and_stays_in_its_crate() {
        let fruit = fruit("prop-crate-mangoes").unwrap();
        let mesh = fruit.heap().mesh();
        let read = |name| mesh.attribute(name).unwrap().as_float3().unwrap().to_vec();
        assert!(read(Mesh::ATTRIBUTE_NORMAL).iter().all(|normal| normal[1] > 0.0));
        let is_inside = |at: &[f32; 3]| at[0].abs() <= 0.27 && at[2].abs() <= 0.185 && at[1] < 0.32;
        assert!(read(Mesh::ATTRIBUTE_POSITION).iter().all(is_inside));
    }

    #[test]
    fn the_side_of_a_basket_looks_outwards() {
        let mesh = fruit("prop-basket-peppers").unwrap().body().mesh();
        let read = |name| mesh.attribute(name).unwrap().as_float3().unwrap().to_vec();
        let (corners, normals) = (read(Mesh::ATTRIBUTE_POSITION), read(Mesh::ATTRIBUTE_NORMAL));
        let outwards = |(at, normal): (&[f32; 3], &[f32; 3])| at[0] * normal[0] + at[2] * normal[2];
        assert!(corners.iter().zip(&normals).map(outwards).all(|it| it > 0.0));
    }
}
