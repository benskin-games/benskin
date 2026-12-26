//! Wet clothes are darker and shine. Only the numbers of the paint change, on a copy that belongs to one
//! person, so nobody costs one more thing to draw.

use bevy::prelude::*;

use crate::{drenched::Drenched, driver_view::Astride, textures::CopyOf, walking::Model};

/// Share of its light that soaked cloth still gives back, and how rough it is. Dry cloth is matte.
const SOAKED: f32 = 0.5;
const SOAKED_ROUGHNESS: f32 = 0.45;
/// Nobody sees a smaller change, and each one sends the paint to the graphics chip again.
const SMALLEST_CHANGE: f32 = 0.03;

/// The paint of this mesh is a wet copy, and this is how wet it is.
#[derive(Component)]
struct WetCloth(f32);

/// Shows who is wet.
pub struct WetClothesPlugin;

impl Plugin for WetClothesPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, wear);
    }
}

/// Whether the clothes look different enough from what is shown.
fn is_seen(shown: f32, wet: f32) -> bool {
    (shown - wet).abs() > SMALLEST_CHANGE || (shown != wet && (wet == 0.0 || wet == 1.0))
}

/// The paint of a dry person, this wet.
fn soaked(dry: &StandardMaterial, wet: f32) -> StandardMaterial {
    let color = dry.base_color.to_linear();
    let left = 1.0 + (SOAKED - 1.0) * wet;
    StandardMaterial {
        base_color: (color * left).with_alpha(color.alpha).into(),
        perceptual_roughness: dry.perceptual_roughness
            + (SOAKED_ROUGHNESS - dry.perceptual_roughness).min(0.0) * wet,
        ..dry.clone()
    }
}

type APerson = Or<(With<Astride>, With<Model>)>;
type Paint = (
    &'static mut MeshMaterial3d<StandardMaterial>,
    Option<(&'static CopyOf, &'static mut WetCloth)>,
);

fn wear(
    mut commands: Commands,
    mut materials: ResMut<Assets<StandardMaterial>>,
    people: Query<(Entity, &ChildOf), APerson>,
    drenched: Query<&Drenched>,
    children: Query<&Children>,
    mut paints: Query<Paint>,
) {
    for (person, body) in &people {
        let Ok(wet) = drenched.get(body.parent()).map(|it| it.wet()) else { continue };
        for part in children.iter_descendants(person) {
            let Ok((mut paint, copy)) = paints.get_mut(part) else { continue };
            match copy {
                Some((dry, _)) if wet <= 0.0 => {
                    paint.0 = dry.0.clone();
                    commands.entity(part).remove::<(CopyOf, WetCloth)>();
                }
                Some((_, shown)) if !is_seen(shown.0, wet) => {}
                Some((dry, mut shown)) => {
                    let Some(next) = materials.get(&dry.0).map(|dry| soaked(dry, wet)) else {
                        continue;
                    };
                    shown.0 = wet;
                    if let Some(mut now) = materials.get_mut(&paint.0) {
                        // The texture may have grown since: `textures` gives it to the copy only.
                        let texture = now.base_color_texture.clone();
                        *now = StandardMaterial { base_color_texture: texture, ..next };
                    }
                }
                None if wet <= SMALLEST_CHANGE => {}
                None => {
                    // Paint without light belongs to a sign, and not to someone's clothes.
                    let Some(dry) = materials.get(&paint.0).filter(|dry| !dry.unlit) else {
                        continue;
                    };
                    let copy = soaked(dry, wet);
                    let dry = std::mem::replace(&mut paint.0, materials.add(copy));
                    commands.entity(part).insert((CopyOf(dry), WetCloth(wet)));
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use benskin_sim::weather::Weather;

    use super::*;

    /// Someone on a bike with one mesh, who wears this paint.
    fn app(paint: StandardMaterial) -> (App, Entity, Entity, AssetId<StandardMaterial>) {
        let mut app = App::new();
        app.init_resource::<Assets<StandardMaterial>>().add_plugins(WetClothesPlugin);
        let paint = app.world_mut().resource_mut::<Assets<StandardMaterial>>().add(paint);
        let first = paint.id();
        let body = app.world_mut().spawn(Drenched::default()).id();
        let model = app.world_mut().spawn((Model::Driver, ChildOf(body))).id();
        let mesh = app.world_mut().spawn((MeshMaterial3d(paint), ChildOf(model))).id();
        (app, body, mesh, first)
    }

    fn get_wet(app: &mut App, body: Entity, weather: Weather, seconds: f32) {
        let now = app.world().get::<Drenched>(body).map(|it| it.0).unwrap_or_default();
        let next = Drenched(now.after(weather, 1.0, false, seconds));
        app.world_mut().entity_mut(body).insert(next);
        app.update();
    }

    fn worn(app: &App, mesh: Entity) -> (AssetId<StandardMaterial>, f32, f32) {
        let paint = &app.world().get::<MeshMaterial3d<StandardMaterial>>(mesh).unwrap().0;
        let materials = app.world().resource::<Assets<StandardMaterial>>();
        let shown = materials.get(paint).unwrap();
        (paint.id(), shown.base_color.to_linear().red, shown.perceptual_roughness)
    }

    #[test]
    fn wet_clothes_are_darker_and_shine_until_they_are_dry_again() {
        let dry = StandardMaterial { perceptual_roughness: 0.9, ..default() };
        let (mut app, body, mesh, first) = app(dry);
        get_wet(&mut app, body, Weather::Rain, 5.0);
        let damp = worn(&app, mesh);
        get_wet(&mut app, body, Weather::Rain, 60.0);
        let soaked = worn(&app, mesh);
        assert!(damp.0 != first && soaked.0 == damp.0, "one copy for each person");
        assert!(1.0 > damp.1 && damp.1 > soaked.1 && 0.9 > damp.2 && damp.2 > soaked.2);
        let materials = app.world().resource::<Assets<StandardMaterial>>();
        assert_eq!(materials.get(first).unwrap().perceptual_roughness, 0.9, "others stay dry");
        get_wet(&mut app, body, Weather::Dry, 600.0);
        assert_eq!(worn(&app, mesh).0, first);
    }

    #[test]
    fn a_sign_above_someone_stays_as_it_is() {
        let (mut app, body, mesh, first) = app(StandardMaterial { unlit: true, ..default() });
        get_wet(&mut app, body, Weather::Rain, 60.0);
        assert_eq!(worn(&app, mesh).0, first);
        assert_eq!(app.world().resource::<Assets<StandardMaterial>>().len(), 1);
    }

    #[test]
    fn a_paint_that_shines_already_never_gets_rougher() {
        let shiny = StandardMaterial { perceptual_roughness: 0.1, ..default() };
        assert_eq!(soaked(&shiny, 1.0).perceptual_roughness, 0.1);
    }
}
