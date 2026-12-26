//! Joins the models of a look, and says what stands in for those full of fruit. They have too many
//! triangles for the light levels, and too many small parts to leave out one by one. So each has a
//! light copy, and from some way off a plain body with a heap on it. The crates of bottles stand like
//! the sheets of a roof, which become one board from far, so plain boxes stand in for them.

use std::{collections::HashMap, f32::consts::TAU};

use bevy::prelude::*;

use super::making::PLAIN;
use crate::{
    lamp_post,
    soup::Soup,
    town_look::{Look, Part, dress_of},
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
const SOOT: Color = Color::srgb_u8(0x36, 0x36, 0x38);
const TIN: Color = Color::srgb_u8(0xa3, 0xad, 0xb5);
const CLAY: Color = Color::srgb_u8(0xb8, 0x5a, 0x34);
const SACK: Color = Color::srgb_u8(0xcf, 0xc6, 0xae);
const DOUGH: Color = Color::srgb_u8(0xc8, 0x8c, 0x5a);
const BARK: Color = Color::srgb_u8(0x6e, 0x3a, 0x26);
const OLD_WOOD: Color = Color::srgb_u8(0x7a, 0x55, 0x40);
const GREY_WOOD: Color = Color::srgb_u8(0x6a, 0x64, 0x5a);
/// How many bumps the edge of a heap has.
const SIDES: u8 = 10;

/// The models that have a light copy, with the file of that copy. It shows its own texture, or that of
/// the whole model.
const LIGHT_COPIES: [(&str, &str); 71] = [
    ("building-hill-house", "building-hill-house-simple"),
    ("building-hill-house-2", "building-hill-house-2-simple"),
    ("building-hill-house-3", "building-hill-house-3-simple"),
    ("building-hill-mast", "building-hill-mast-simple"),
    ("building-market-shed", "building-market-shed-simple"),
    ("building-bridge-path", "building-bridge-path-light"),
    ("building-bridge-path-long", "building-bridge-path-long-light"),
    ("building-bridge-stone", "building-bridge-stone-light"),
    ("building-bridge-stone-short", "building-bridge-stone-short-light"),
    ("building-bridge-tar", "building-bridge-tar-light"),
    ("building-bridge-tar-short", "building-bridge-tar-short-light"),
    ("building-bridge-wood", "building-bridge-wood-light"),
    ("building-bridge-wood-short", "building-bridge-wood-short-light"),
    ("building-covered-market", "building-covered-market-light"),
    ("building-goods-shed", "building-goods-shed-light"),
    ("building-lele-monument", "building-lele-monument-light"),
    ("building-market-gate", "building-market-gate-light"),
    ("building-old-wagon", "building-old-wagon-light"),
    ("building-parade-stand", "building-parade-stand-light"),
    ("building-station", "building-station-light"),
    ("building-town-hall", "building-town-hall-light"),
    ("building-market-shed-2", "building-market-shed-2-light"),
    ("building-stadium-gate", "building-stadium-gate-light"),
    ("building-stadium-roof", "building-stadium-roof-light"),
    ("building-stadium-stand", "building-stadium-stand-light"),
    ("building-stadium-terrace", "building-stadium-terrace-light"),
    ("building-stadium-wall-2", "building-stadium-wall-2-light"),
    ("building-stadium-wall", "building-stadium-wall-light"),
    ("building-banana-shed", "building-banana-shed-light"),
    ("building-cattle-pen", "building-cattle-pen-light"),
    ("building-cattle-ramp", "building-cattle-ramp-light"),
    ("building-cattle-shed", "building-cattle-shed-light"),
    ("building-cocoa-dryer", "building-cocoa-dryer-light"),
    ("building-monument-drums", "building-monument-drums-light"),
    ("building-monument-rider", "building-monument-rider-light"),
    ("building-zebu-statue", "building-zebu-statue-light"),
    ("prop-basket-peppers", "prop-basket-peppers-light"),
    ("prop-basket-tomatoes", "prop-basket-tomatoes-light"),
    ("prop-crate-mangoes", "prop-crate-mangoes-light"),
    ("prop-crate-oranges", "prop-crate-oranges-light"),
    ("prop-crate-tomatoes", "prop-crate-tomatoes-light"),
    ("prop-food-beignet-fire", "prop-food-beignet-fire-light"),
    ("prop-food-beignet-stool", "prop-food-beignet-stool-light"),
    ("prop-food-braise", "prop-food-braise-light"),
    ("prop-food-breakfast", "prop-food-breakfast-light"),
    ("prop-food-palm-wine", "prop-food-palm-wine-light"),
    ("prop-food-pot", "prop-food-pot-light"),
    ("prop-food-soya", "prop-food-soya-light"),
    ("prop-food-water", "prop-food-water-light"),
    ("prop-fuel-bottles", "prop-fuel-bottles-light"),
    ("prop-floodlight", "prop-floodlight-light"),
    ("prop-goal", "prop-goal-light"),
    ("prop-goods-avocados", "prop-goods-avocados-light"),
    ("prop-goods-charcoal", "prop-goods-charcoal-light"),
    ("prop-goods-fish", "prop-goods-fish-light"),
    ("prop-goods-greens", "prop-goods-greens-light"),
    ("prop-goods-onions", "prop-goods-onions-light"),
    ("prop-goods-peanuts", "prop-goods-peanuts-light"),
    ("prop-goods-pineapples", "prop-goods-pineapples-light"),
    ("prop-goods-plantains", "prop-goods-plantains-light"),
    ("prop-goods-potatoes", "prop-goods-potatoes-light"),
    ("prop-goods-roots", "prop-goods-roots-light"),
    ("prop-goods-tomatoes", "prop-goods-tomatoes-light"),
    ("prop-goods-watermelons", "prop-goods-watermelons-light"),
    ("prop-sign-a-vendre", "prop-sign-a-vendre-light"),
    ("prop-sign-coiffure", "prop-sign-coiffure-light"),
    ("prop-sign-couture", "prop-sign-couture-light"),
    ("prop-sign-marche", "prop-sign-marche-light"),
    ("prop-sign-milestone", "prop-sign-milestone-light"),
    ("prop-sign-photo", "prop-sign-photo-light"),
    ("prop-sign-pneus", "prop-sign-pneus-light"),
];

/// The file of the light copy of this model, if it has one.
pub(super) fn light_copy(model: &str) -> Option<&'static str> {
    LIGHT_COPIES.iter().find(|(whole, _)| *whole == model).map(|&(_, light)| light)
}

/// What a heap lies in.
#[derive(Clone, Copy, PartialEq)]
enum Holder {
    Nothing,
    Crate,
    /// A basket, a bowl or a sack: how wide its foot and its edge are from the middle, in metres, and
    /// its colours.
    Round(f32, f32, [Color; 2]),
}

/// What stands in for a model full of fruit, or of food.
struct Fruit {
    /// Half the width and half the depth of the heap, and how high it starts and ends, in metres.
    half: Vec2,
    up: (f32, f32),
    colors: [Color; 2],
    holder: Holder,
}

/// What stands in for the model of this name, if it is full of fruit.
fn fruit(model: &str) -> Option<Fruit> {
    let heap =
        |half: (f32, f32), up, colors, holder| Fruit { half: half.into(), up, colors, holder };
    let basket = |colors| {
        heap((0.23, 0.23), (0.25, 0.37), colors, Holder::Round(0.17, 0.255, [CANE, DARK_CANE]))
    };
    let crate_of = |colors| heap((0.25, 0.165), (0.21, 0.31), colors, Holder::Crate);
    let round = |foot, edge, color| Holder::Round(foot, edge, [color; 2]);
    Some(match model {
        "prop-basket-peppers" => basket([GREEN, DARK_GREEN]),
        "prop-basket-tomatoes" => basket([RED, DARK_RED]),
        "prop-crate-mangoes" => crate_of([YELLOW, ORANGE]),
        "prop-crate-oranges" => crate_of([ORANGE, YELLOW]),
        "prop-crate-tomatoes" => crate_of([RED, DARK_RED]),
        "prop-food-beignet-fire" => {
            heap((0.27, 0.27), (0.3, 0.38), [DOUGH, OLD_WOOD], round(0.22, 0.32, SOOT))
        }
        "prop-food-braise" => {
            heap((0.25, 0.25), (0.22, 0.32), [YELLOW, SOOT], round(0.23, 0.26, SOOT))
        }
        "prop-food-pot" => heap((0.31, 0.31), (0.62, 0.7), [TIN, TIN], round(0.27, 0.32, TIN)),
        "prop-food-soya" => {
            heap((0.42, 0.42), (0.56, 0.65), [BARK, OLD_WOOD], round(0.25, 0.42, CLAY))
        }
        "prop-goods-avocados" => {
            heap((0.32, 0.27), (0.0, 0.34), [DARK_GREEN, GREEN], Holder::Nothing)
        }
        "prop-goods-fish" => heap((0.27, 0.27), (0.03, 0.15), [SOOT, BARK], round(0.25, 0.34, TIN)),
        "prop-goods-greens" => {
            heap((0.43, 0.27), (0.0, 0.13), [GREEN, DARK_GREEN], Holder::Nothing)
        }
        "prop-goods-onions" => {
            heap((0.21, 0.21), (0.46, 0.6), [ORANGE, OLD_WOOD], round(0.2, 0.25, SACK))
        }
        "prop-goods-pineapples" => {
            heap((0.24, 0.24), (0.24, 0.48), [GREEN, DARK_GREEN], round(0.22, 0.23, YELLOW))
        }
        "prop-goods-plantains" => heap((0.4, 0.34), (0.0, 0.38), [GREEN, YELLOW], Holder::Nothing),
        "prop-goods-potatoes" => {
            heap((0.2, 0.2), (0.32, 0.47), [DOUGH, CANE], round(0.17, 0.24, SOOT))
        }
        "prop-goods-roots" => heap((0.33, 0.3), (0.0, 0.26), [BARK, OLD_WOOD], Holder::Nothing),
        "prop-goods-tomatoes" => {
            heap((0.25, 0.25), (0.22, 0.37), [RED, DARK_RED], round(0.19, 0.29, BLUE))
        }
        "prop-goods-watermelons" => {
            heap((0.37, 0.32), (0.0, 0.47), [GREEN, DARK_GREEN], Holder::Nothing)
        }
        _ => return None,
    })
}

/// Which files a look is made of.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Copy {
    /// With the detail that only the game knows: see `dress_of`.
    Whole,
    /// The light copy of each model that has one.
    Light,
    /// Nothing in the place of the models that have a stand-in.
    WithoutStandIns,
}

/// Whether a look has more to show up close than its light copy.
pub(super) fn has_more(look: Look) -> bool {
    let has_more = |part| matches!(part, Part::Model(name, _) if light_copy(name).is_some() || dress_of(name).is_some());
    lamp_post::is_one(look) || look.parts().into_iter().any(has_more)
}

/// All the models of a look together, or a plain box when one of them is missing.
pub(super) fn soup_of(look: Look, models: &HashMap<&'static str, Soup>, copy: Copy) -> Soup {
    let of_a_lamp = match copy {
        Copy::Whole => lamp_post::Detail::Whole,
        Copy::Light => lamp_post::Detail::Light,
        Copy::WithoutStandIns => lamp_post::Detail::Far,
    };
    if let Some(lamp) = lamp_post::soup(look, of_a_lamp) {
        return lamp;
    }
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
                let light = light_copy(name).filter(|_| copy == Copy::Light);
                let light = light.and_then(|it| models.get(it));
                let Some(model) = light.or_else(|| models.get(name)) else {
                    let size = look.size();
                    return Soup::boxed(
                        Vec3::Y * size.y / 2.0,
                        size,
                        PLAIN.to_linear().to_f32_array(),
                    );
                };
                match dress_of(name).filter(|_| copy == Copy::Whole) {
                    Some(dress) => soup.add(&model.dressed(dress), place),
                    None => soup.add(model, place),
                }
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
    /// What the heap lies in, without its bottom.
    fn body(&self) -> Soup {
        let rim = self.up.0;
        let Holder::Round(foot_ring, edge, colors) = self.holder else {
            if self.holder == Holder::Nothing {
                return Soup::default();
            }
            // Two boards on each side, of different woods.
            let size = Vec3::new(0.55, rim / 2.0 - 0.01, 0.38);
            let board = |up: f32, wide: f32, color: Color| {
                let size = size * Vec3::new(wide, 1.0, wide);
                Soup::boxed(Vec3::Y * rim * up, size, color.to_linear().to_f32_array())
            };
            let mut body = board(0.25, 0.98, OLD_WOOD);
            body.add(&board(0.78, 1.0, GREY_WOOD), Transform::IDENTITY);
            return body;
        };
        let colors = colors.map(|it| it.to_linear().to_f32_array());
        let at = |side: u8, ring: f32, up: f32| {
            let turn = on_a_ring(side, SIDES) * ring;
            Vec3::new(turn.x, up, turn.y)
        };
        let triangles = (0..SIDES).flat_map(|side| {
            let (foot, foot_beside) = (at(side, foot_ring, 0.0), at(side + 1, foot_ring, 0.0));
            let (top, top_beside) = (at(side, edge, rim + 0.02), at(side + 1, edge, rim + 0.02));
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
            let turn = if self.holder != Holder::Crate {
                turn
            } else {
                turn / turn.abs().max_element().max(0.8) * ring
            };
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
