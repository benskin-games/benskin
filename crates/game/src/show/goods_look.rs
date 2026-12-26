//! The goods of the market that wear one picture together, `materials/market-goods`. A pitch that sells
//! only these is one mesh with that picture, so it costs as little to draw as any other pitch.

use bevy::prelude::*;

use benskin_sim::quality::Level;

use crate::town_look::{Part, Reach};

/// Goods in a bowl, on a mat or in a sack.
pub(crate) struct Goods {
    /// Its files: the whole model, and a light copy that shows the same picture.
    pub(crate) files: [&'static str; 2],
    /// Along `x`, up and along `z`, in metres.
    pub(crate) size: Vec3,
    /// In kilograms: an estimate.
    pub(crate) weight: f32,
}

const fn goods(files: [&'static str; 2], size: [f32; 3], weight: f32) -> Goods {
    Goods { files, size: Vec3::from_array(size), weight }
}

const GOODS: [Goods; 17] = [
    goods(
        ["prop-goods-cassava-sticks", "prop-goods-cassava-sticks-simple"],
        [0.6, 0.34, 0.6],
        10.0,
    ),
    goods(["prop-goods-cocoa", "prop-goods-cocoa-simple"], [0.97, 0.36, 1.0], 25.0),
    goods(["prop-goods-coffee", "prop-goods-coffee-simple"], [0.62, 0.42, 0.62], 15.0),
    goods(["prop-goods-crayfish", "prop-goods-crayfish-simple"], [0.61, 0.75, 0.46], 25.0),
    goods(["prop-goods-ginger", "prop-goods-ginger-simple"], [0.62, 0.21, 0.62], 10.0),
    goods(["prop-goods-herbs", "prop-goods-herbs-simple"], [0.63, 0.48, 0.58], 6.0),
    goods(["prop-goods-kola", "prop-goods-kola-simple"], [0.5, 0.26, 0.5], 8.0),
    goods(["prop-goods-medicine", "prop-goods-medicine-simple"], [1.3, 0.6, 1.19], 15.0),
    goods(["prop-goods-ndole", "prop-goods-ndole-simple"], [1.1, 0.77, 0.85], 20.0),
    goods(["prop-goods-okra", "prop-goods-okra-simple"], [1.0, 0.2, 0.9], 12.0),
    goods(["prop-goods-palm-nuts", "prop-goods-palm-nuts-simple"], [1.11, 0.54, 1.19], 45.0),
    goods(
        ["prop-goods-papaya-soursop", "prop-goods-papaya-soursop-simple"],
        [0.85, 0.53, 0.78],
        20.0,
    ),
    goods(["prop-goods-safou", "prop-goods-safou-simple"], [0.79, 0.43, 1.0], 15.0),
    goods(["prop-goods-smoked-fish", "prop-goods-smoked-fish-simple"], [0.7, 0.08, 0.7], 5.0),
    goods(["prop-goods-smoked-meat", "prop-goods-smoked-meat-simple"], [0.75, 0.43, 0.65], 15.0),
    goods(["prop-goods-sugar-cane", "prop-goods-sugar-cane-simple"], [1.15, 0.36, 0.63], 25.0),
    goods(["prop-tea-basket", "prop-tea-basket-simple"], [0.38, 0.61, 0.34], 4.0),
];

/// The goods whose whole model has this name.
pub(crate) fn of(model: &str) -> Option<&'static Goods> {
    GOODS.iter().find(|it| it.files[0] == model)
}

/// A box for each of these goods. They only show when the files are missing.
pub(crate) fn frame(parts: &[Part]) -> Vec<(Vec3, Vec3, Option<Color>)> {
    const EARTH: Color = Color::srgb_u8(0x6b, 0x4a, 0x2c);
    let boxes = parts.iter().filter_map(|part| match part {
        Part::Model(name, place) => {
            let size = of(name)?.size;
            Some((place.translation + Vec3::Y * size.y / 2.0, size, Some(EARTH)))
        }
        Part::Plain(..) => None,
    });
    boxes.collect()
}

/// The most triangles of the light copy and of a coarse one, which the game makes: of one of the goods,
/// and of a pitch of them.
pub(crate) const MOST_FROM_AFAR: [[usize; 2]; 2] = [[1_300, 360], [7_800, 1_800]];

/// Each whole model has up to 9,000 triangles and each light copy 1,300, and pitches stand side by
/// side. So a rider only sees the whole ones from close by, and a coarse copy after the light one. The
/// light levels show no pitch at all.
pub(crate) fn reach(level: Level) -> Reach {
    match level {
        Level::Least => Reach { whole: 0.05, middle: 6.0 },
        Level::Light => Reach { whole: 0.1, middle: 8.0 },
        Level::Medium => Reach { whole: 0.2, middle: 14.0 },
        Level::Strong => Reach { whole: 7.0, middle: 40.0 },
        Level::Full => Reach { whole: 14.0, middle: 80.0 },
    }
}
