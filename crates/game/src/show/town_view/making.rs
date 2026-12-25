//! Turns what the files of a look hold into the meshes that the town shows.

use std::collections::HashMap;

use bevy::{asset::RenderAssetUsages, prelude::*};

use super::{
    Rolling,
    built::boxed,
    copies::{Copy, has_more, soup_of, stand_ins_of},
    files::{Pieces, Raw, RawTextured, turned},
};
use crate::{
    finish::ROUND,
    flora, lamp_post, patch,
    shade::Tree,
    smooth,
    soup::{Soup, Spare},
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
    /// What better copies come from. The first of `meshes` may be a light copy.
    pub(super) source: Option<Source>,
    /// The dark patch that it leaves on the ground.
    pub(super) patch: Option<Mesh>,
    /// The light that comes through its parasol: for the plain copy, and for the round one.
    pub(super) cloth: Option<[Mesh; 2]>,
    pub(super) texture: Option<Handle<Image>>,
    pub(super) rolling: Option<Rolling<Mesh>>,
}

/// Makes the meshes of `look`, with pauses.
pub(super) async fn make(look: Look, raw: Raw) -> Made {
    if look.is_plant() {
        return grown(look).await;
    }
    let mut models: HashMap<&'static str, Soup> = HashMap::new();
    for (name, (pieces, image)) in raw.models {
        work::pause().await;
        let soup = join(pieces).and_then(|mesh| Soup::read(&mesh, |at| texel(&image, at)));
        models.extend(soup.map(|soup| (name, soup)));
    }
    let whole = soup_of(look, &models, Copy::Light).unlit().await;
    let (whole, tree) = whole.lit().await;
    work::pause().await;
    let [most, most_far] = look.most_from_afar();
    let mut far = boxed(&look.frame(), whole.color());
    if look.textured().is_some() {
        return with_its_texture(look, raw.textured, far.simpler_inside(most_far, FAR)).await;
    }
    let patch = patch::patch_under(&tree);
    work::pause().await;
    let middle = if let Some(stand_ins) = stand_ins_of(look) {
        let left = most.saturating_sub(stand_ins.len());
        let plain = soup_of(look, &models, Copy::WithoutStandIns);
        let mut middle = plain.finishing().await.simpler(left, NEARER);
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
    work::pause().await;
    let full = has_more(look).then(|| Source::Raw(soup_of(look, &models, Copy::Whole)));
    let cloth = cloth_of(look, &models).await;
    Made {
        meshes: [&whole, &middle, &far].map(Soup::mesh),
        far,
        source: Some(full.unwrap_or(Source::Finished(whole))),
        patch,
        cloth,
        texture: None,
        rolling: None,
    }
}

/// A plant comes from no file: the game grows it.
async fn grown(look: Look) -> Made {
    let near = flora::mesh(look, flora::Detail::Some);
    work::pause().await;
    let far = flora::mesh(look, flora::Detail::Far);
    work::pause().await;
    Made {
        meshes: [near.clone(), near, far],
        far: Soup::default(),
        source: Some(Source::Grown),
        patch: flora::patch(look).await,
        cloth: None,
        texture: None,
        rolling: None,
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

/// The meshes of a look with a texture. Its boxes stand in for all of them when its files are missing.
async fn with_its_texture(look: Look, raw: Option<RawTextured>, far: Soup) -> Made {
    let boxes = far.mesh();
    let mut made = Made {
        meshes: [boxes.clone(), boxes.clone(), boxes],
        far,
        source: None,
        patch: None,
        cloth: None,
        texture: None,
        rolling: None,
    };
    let Some(RawTextured { whole, light, texture, rolling }) = raw else { return made };
    let Some((near, light)) = join(whole).zip(join(light)) else { return made };
    work::pause().await;
    let [mut near, mut light] = [near, light].map(|mesh| mesh.transformed_by(look.turned()));
    if let Ok(triangles) = near.triangles() {
        let tree = Tree::grow(triangles.map(|it| it.vertices).collect()).await;
        made.patch = patch::patch_under(&tree);
    }
    for mesh in [&mut near, &mut light] {
        work::pause().await;
        smooth::round_off(mesh, ROUND);
    }
    [made.meshes[0], made.meshes[1]] = [near, light];
    made.texture = Some(texture);
    if let Some(rolling) = rolling
        && let Some(frame) = join(rolling.frame)
    {
        work::pause().await;
        let [mut frame, mut wheel] = [frame, rolling.wheel].map(|it| it.rotated_by(turned()));
        wheel.asset_usage = RenderAssetUsages::default();
        smooth::round_off(&mut frame, ROUND);
        work::pause().await;
        smooth::round_off(&mut wheel, ROUND);
        made.rolling = Some(Rolling { frame, wheel, at: rolling.at });
    }
    made
}

/// All these pieces in one mesh.
fn join(pieces: Pieces) -> Option<Mesh> {
    let pieces = pieces.into_iter().map(|(mesh, place)| mesh.transformed_by(place));
    let mut whole = pieces.reduce(|mut whole, piece| {
        whole.merge(&piece).ok();
        whole
    })?;
    whole.asset_usage = RenderAssetUsages::default();
    Some(whole)
}

/// The colour of the texture there, linear.
pub(crate) fn texel(image: &Image, at: Vec2) -> [f32; 4] {
    let size = image.size();
    let last = size.max(UVec2::ONE) - UVec2::ONE;
    let at = (at * size.as_vec2()).as_uvec2().min(last);
    image.get_color_at(at.x, at.y).unwrap_or(PLAIN).to_linear().to_f32_array()
}
