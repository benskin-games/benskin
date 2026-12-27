//! The light that comes through the parasols at night.

use bevy::{camera::visibility::VisibilityRange, light::NotShadowCaster, prelude::*};

use super::{looks::Looks, place_of, ranges::fade};
use crate::{
    finish::ModelDetail,
    lamps,
    quality::{self, QualityChoice},
    sky::StreetLight,
    town_detail::{Better, Grade},
    town_look::Look,
};

/// How much light comes through the cloth of a parasol, right above its bulb.
const THROUGH_THE_CLOTH: f32 = 2.6;
/// Farther than this, only the glow of its bulb shows, in metres. Each cloth is a draw call.
const CLOTH_SHINES_UP_TO: f32 = 120.0;

/// The light that comes through a parasol at night.
#[derive(Component)]
pub(super) struct LitCloth;

/// Puts the light through the parasol of this look, if it has one, on something that shows its models.
pub(super) fn put(look: Look, looks: &Looks, thing: &mut ChildSpawnerCommands) {
    // `light` gives it the shape of the copy that shows.
    let Some([cloth, _]) = looks.cloth.get(&look) else { return };
    thing.spawn((
        LitCloth,
        VisibilityRange {
            start_margin: 0.0..0.0,
            end_margin: fade(CLOTH_SHINES_UP_TO),
            use_aabb: false,
        },
        Mesh3d(cloth.clone()),
        MeshMaterial3d(looks.shine.clone()),
        NotShadowCaster,
        place_of(look),
        Visibility::Hidden,
    ));
}

/// Lights the cloths with the street lamps, and gives each the shape of the copy that shows.
pub(super) fn light(
    street: Option<Res<StreetLight>>,
    made: Option<(Res<Looks>, Res<Better>)>,
    (choice, asked): (Option<Res<QualityChoice>>, Res<ModelDetail>),
    mut materials: ResMut<Assets<StandardMaterial>>,
    things: Query<&Look>,
    mut cloths: Query<(&ChildOf, &mut Mesh3d, &mut Visibility), With<LitCloth>>,
) {
    let (Some(light), Some((looks, better))) = (street, made) else { return };
    let grade = Grade::of(quality::now(choice), *asked);
    let shown = if light.lamps > 0.0 { Visibility::Inherited } else { Visibility::Hidden };
    for (thing, mut mesh, mut visibility) in &mut cloths {
        visibility.set_if_neq(shown);
        let Ok(look) = things.get(thing.parent()) else { continue };
        let Some([plain, round]) = looks.cloth.get(look) else { continue };
        // Any other light would lie partly under the cloth.
        let is_round = grade == Grade::Round && better.copy(*look, grade).is_some();
        let right = if is_round { round } else { plain };
        if mesh.0 != *right {
            mesh.0 = right.clone();
        }
    }
    let color = (lamps::on_the_ground() * (THROUGH_THE_CLOTH * light.lamps)).into();
    if materials.get(&looks.shine).is_some_and(|shine| shine.base_color != color)
        && let Some(mut shine) = materials.get_mut(&looks.shine)
    {
        shine.base_color = color;
    }
}
