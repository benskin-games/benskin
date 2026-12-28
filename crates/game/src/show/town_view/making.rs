//! Turns what the files of a look hold into the meshes that the town shows.

use std::collections::HashMap;

use bevy::prelude::*;

use super::{
    Rolling, afar,
    built::frame_of,
    coarse,
    copies::{Copy, has_more, soup_of, stand_ins_of},
    facades::Facade,
    files::{Raw, RawTextured},
    food,
    light_copies::is_only_food,
    pictures::texel,
};
use crate::{
    finish::ROUND,
    flora, lamp_post,
    measured::measured,
    patch,
    roof_garden::has_an_old_roof,
    shade::Tree,
    smooth,
    soup::{Soup, Spare, Top, weather},
    town_detail::{Grade, Source, copy_of},
    town_look::{Look, Part},
    work,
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

/// Everything that shows one look.
pub(super) struct Made {
    /// From near to far.
    pub(super) meshes: [Mesh; 3],
    /// The far look again, for the mesh of its part of the map.
    pub(super) far: Soup,
    /// The look before that, which wears the same pictures.
    pub(super) middle: Option<Soup>,
    /// What shows from halfway and from far in the place of the light copy.
    pub(super) afar: afar::Each<afar::Copy>,
    /// What its sides look like, for both.
    pub(super) facade: Option<Facade>,
    /// What better copies come from. The first of `meshes` may be a light copy.
    pub(super) source: Option<Source>,
    /// The dark patch that it leaves on the ground.
    pub(super) patch: Option<Mesh>,
    /// The light that comes through its parasol: for the plain copy, and for the round one.
    pub(super) cloth: Option<[Mesh; 2]>,
    /// The material of a look with a texture.
    pub(super) paint: Option<StandardMaterial>,
    pub(super) rolling: Option<Rolling<Mesh>>,
    /// The food on it, whole and light, and what it wears. The nearest of `meshes` is without it.
    pub(super) food: Option<([Mesh; 2], StandardMaterial)>,
    /// The places on its roof where plants may grow.
    pub(super) tops: Vec<Top>,
}

/// Makes the meshes of `look`, with pauses.
pub(super) async fn make(look: Look, mut raw: Raw) -> Made {
    // One whose plain model wears a picture too only takes other files.
    let is_apart = look != look.plain() && !look.plain().is_textured();
    let detailed = raw.textured.take_if(|_| is_apart);
    let copies = std::mem::take(&mut raw.afar);
    let made = make_plain(look.plain(), raw).await;
    let made = match detailed {
        Some(detailed) => in_detail(made, detailed).await,
        None => made,
    };
    work::pause().await;
    let afar = afar::finished(look, copies, &made)
        .map(|copy| copy.map(|(mesh, paint)| (measured(mesh), paint)));
    Made { afar, meshes: made.meshes.map(measured), ..made }
}

/// A building with its detailed model and the light copy of it. Its largest parts and the patch under it
/// come from the plain model.
async fn in_detail(plain: Made, detailed: RawTextured) -> Made {
    let RawTextured { mut whole, mut light, paint, .. } = detailed;
    for mesh in [&mut whole, &mut light] {
        work::pause().await;
        smooth::round_off(mesh, ROUND);
    }
    let mut tops = Vec::new();
    if !plain.tops.is_empty() {
        work::pause().await;
        tops = weather(&mut whole, &plain.tops);
        work::pause().await;
        weather(&mut light, &plain.tops);
    }
    let [.., far] = plain.meshes;
    // Only the far look wears the pictures of the plain model: the light copy has its own.
    let meshes = [whole, light, far];
    Made { meshes, middle: None, source: None, paint: Some(paint), tops, ..plain }
}

async fn make_plain(look: Look, raw: Raw) -> Made {
    if look.is_plant() {
        return grown(look).await;
    }
    let food = food::of(look, &raw.models).zip(raw.skin);
    let mut models: HashMap<&'static str, Soup> = HashMap::new();
    for (name, (mesh, image)) in raw.models {
        work::pause().await;
        let soup = Soup::read(&mesh, |at| texel(&image, at));
        models.extend(soup.map(|soup| (name, soup)));
    }
    let whole = soup_of(look, &models, Copy::Light).unlit().await;
    let (mut whole, tree) = whole.lit().await;
    let is_old = has_an_old_roof(look);
    let aged = |soup: Soup| if is_old { soup.weathered() } else { soup };
    whole = aged(whole);
    let tops = whole.tops();
    work::pause().await;
    let [most, most_far] = look.most_from_afar();
    let mut far = frame_of(look, whole.color());
    if look.is_spread_goods() {
        let coarse = raw.textured.as_ref().map(|it| coarse::coarser(&it.light, most_far));
        let mut made = with_its_texture(raw.textured, far).await;
        if let Some(coarse) = coarse {
            made.meshes[2] = coarse;
            // The pictures of its sides belong to the boxes, which would take its place.
            made.facade = None;
        }
        return made;
    }
    if look.is_textured() {
        let is_a_vehicle = matches!(look, Look::Vehicle(_));
        let textured = raw.textured.map(|it| if is_a_vehicle { it.dusty() } else { it });
        return with_its_texture(textured, far.simpler_inside(most_far, FAR)).await;
    }
    // A bridge hangs over the water, and its patch would lie on its road. A quay stands in it.
    let patch = if matches!(look, Look::Bridge(_) | Look::Quay(_)) {
        None
    } else {
        patch::patch_under(&tree)
    };
    work::pause().await;
    let middle = if let Some(stand_ins) = stand_ins_of(look) {
        let left = most.saturating_sub(stand_ins.len());
        let plain = soup_of(look, &models, Copy::WithoutStandIns);
        let mut middle = aged(plain.finishing().await).simpler(left, NEARER);
        middle.add(&stand_ins, Transform::IDENTITY);
        middle
    } else if lamp_post::is_one(look) {
        // Fewer sides, and nothing left out: without its arm, the head would float.
        soup_of(look, &models, Copy::WithoutStandIns).finishing().await
    } else {
        whole.simpler(most, NEARER)
    };
    work::pause().await;
    if far.len() == 0 {
        far = whole.simpler_inside(most_far, FAR);
    }
    let [middle, far] = [middle, far].map(|copy| copy.weathered_like(&tops));
    work::pause().await;
    let facade = Facade::of(&whole).await;
    let near = match &food {
        // `food.rs` shows it from near, so this copy never does.
        Some(_) if is_only_food(look) => middle.clone(),
        Some(_) => aged(soup_of(look, &models, Copy::LightWithoutFood).finishing().await),
        None => whole,
    };
    work::pause().await;
    let full = has_more(look).then(|| Source::Raw(soup_of(look, &models, Copy::Whole)));
    let cloth = cloth_of(look, &models).await;
    Made {
        meshes: [&near, &middle, &far].map(Soup::mesh),
        far,
        middle: Some(middle),
        afar: [None, None],
        facade,
        source: (!is_only_food(look)).then(|| full.unwrap_or(Source::Finished(near))),
        patch,
        cloth,
        paint: None,
        rolling: None,
        food,
        tops,
    }
}

/// A plant comes from no file: the game grows it.
async fn grown(look: Look) -> Made {
    let near = flora::mesh(look, flora::Detail::Some);
    work::pause().await;
    let far = flora::portrait(look).unwrap_or_else(|| flora::mesh(look, flora::Detail::Far));
    work::pause().await;
    Made {
        meshes: [near.clone(), near, far],
        far: Soup::default(),
        middle: None,
        afar: [None, None],
        facade: None,
        source: Some(Source::Grown),
        patch: flora::patch(look).await,
        cloth: None,
        paint: None,
        rolling: None,
        food: None,
        tops: Vec::new(),
    }
}

async fn cloth_of(look: Look, models: &HashMap<&'static str, Soup>) -> Option<[Mesh; 2]> {
    let (bulb, Part::Model(name, place)) = look.lit_cloth()? else { return None };
    let mut parasol = Soup::default();
    parasol.add(models.get(name)?, place);
    // A copy gets round where the finish lets the light flow over it.
    let round = copy_of(&parasol.finishing().await, Grade::Round).await;
    Some([parasol, round].map(|copy| copy.shining(bulb, CLOTH)))
}

/// The meshes of a look with a texture. What shows from far stands in for all of them when its files are missing.
async fn with_its_texture(raw: Option<RawTextured>, far: Soup) -> Made {
    let boxes = far.mesh();
    let mut made = Made {
        meshes: [boxes.clone(), boxes.clone(), boxes],
        far,
        middle: None,
        afar: [None, None],
        facade: None,
        source: None,
        patch: None,
        cloth: None,
        paint: None,
        rolling: None,
        food: None,
        tops: Vec::new(),
    };
    let Some(RawTextured { whole, light, paint, picture, rolling }) = raw else { return made };
    work::pause().await;
    if let Some(picture) = picture {
        made.facade = Facade::of_textured(&whole, &picture).await;
    }
    let (mut near, mut light) = (whole, light);
    if let Ok(triangles) = near.triangles() {
        let tree = Tree::grow(triangles.map(|it| it.vertices).collect()).await;
        made.patch = patch::patch_under(&tree).map(patch::under_a_vehicle);
    }
    for mesh in [&mut near, &mut light] {
        work::pause().await;
        smooth::round_off(mesh, ROUND);
    }
    [made.meshes[0], made.meshes[1]] = [near, light];
    made.paint = Some(paint);
    if let Some(mut rolling) = rolling {
        work::pause().await;
        smooth::round_off(&mut rolling.frame, ROUND);
        work::pause().await;
        smooth::round_off(&mut rolling.wheel, ROUND);
        if let Some(front) = &mut rolling.front {
            work::pause().await;
            smooth::round_off(front, ROUND);
        }
        made.rolling = Some(rolling);
    }
    made
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_detailed_building_keeps_its_own_light_copy() {
        let boxes = |size| Soup::boxed(Vec3::ZERO, Vec3::splat(size), [1.0; 4]);
        let mut plain = work::now(with_its_texture(None, boxes(1.0)));
        plain.middle = Some(boxes(1.0));
        let detailed = RawTextured {
            whole: boxes(2.0).mesh(),
            light: boxes(2.0).mesh(),
            paint: StandardMaterial::default(),
            picture: None,
            rolling: None,
        };
        let made = work::now(in_detail(plain, detailed));
        // `loading.rs` puts the middle shape in the place of the light copy.
        assert!(made.middle.is_none(), "the plain model would take its place");
    }
}
