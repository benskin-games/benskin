//! Whoever is far from the camera has no model, only their plain shape.
//!
//! A model has a skeleton of twenty to sixty parts. The animals of a whole map had 20,000 of them, half of
//! everything in the game, and a phone spent most of each frame on moving parts that nobody could see.

use benskin_sim::quality::Level;
use bevy::prelude::*;

use super::{Going, Model, NEAR_WHEN_LIGHT, Shown, StandIn, fingers::KeepStill};
use crate::{
    client::Passenger,
    hazard::Goat,
    mirror::Eye,
    quality::{self, QualityChoice},
    walking::DrawnNear,
};

/// How much earlier than it is drawn a model starts to come, in metres: a fast bike rides this far in
/// more than a second.
const COMES_EARLY: f32 = 30.0;
/// A model stays until it is this much farther, so that it does not come and go, in metres.
const LEAVES_LATE: f32 = 20.0;

/// This model is too far away to have its scene.
#[derive(Component)]
pub(super) struct Away;

/// Probe: `BENSKIN_REACH` in metres.
fn full_reach() -> f32 {
    static REACH: std::sync::OnceLock<f32> = std::sync::OnceLock::new();
    *REACH.get_or_init(|| {
        std::env::var("BENSKIN_REACH").ok().and_then(|it| it.parse().ok()).unwrap_or(f32::INFINITY)
    })
}

/// Up to how far from the camera a body has its models, in metres. `near` is how far the lowest level
/// draws them.
fn reach(level: Level, near: f32) -> f32 {
    let seen = match level {
        Level::Least | Level::Light => 0.0,
        Level::Medium => 120.0,
        Level::Strong => 200.0,
        Level::Full => full_reach(),
    };
    seen.max(near + COMES_EARLY)
}

type Who = (
    &'static Transform,
    &'static GlobalTransform,
    Has<ChildOf>,
    &'static Children,
    Option<&'static DrawnNear>,
    Option<&'static Visibility>,
);
type MayLoseThem = (With<Going>, Without<Goat>, Without<Passenger>);
type ItsScene = (Has<Away>, Has<Shown>, Has<WorldAssetRoot>);

/// Sends the models of far bodies away, and calls those of near ones. A body without a plain shape only
/// loses its models while all of it is hidden: nothing would stand in for them.
///
/// The few goats that block the road and the few clients keep theirs everywhere.
pub(super) fn come_and_go(
    mut commands: Commands,
    tier: Option<Res<QualityChoice>>,
    eye: Option<Single<&GlobalTransform, Eye>>,
    bodies: Query<Who, MayLoseThem>,
    models: Query<ItsScene, With<Model>>,
    stand_ins: Query<(), With<StandIn>>,
    (children, scenes): (Query<&Children>, Query<(), With<WorldAssetRoot>>),
) {
    let Some(eye) = eye else { return };
    let level = quality::now(tier);
    for (here, place, hangs, parts, near, look) in &bodies {
        let stands_in = parts.iter().any(|part| stand_ins.contains(part));
        let may_go = stands_in || look == Some(&Visibility::Hidden);
        // Whoever just came has no place in the world yet, only their own.
        let at = if hangs { place.translation() } else { here.translation };
        let distance = eye.translation().distance(at);
        let near = near.map_or(NEAR_WHEN_LIGHT, |near| near.0);
        let reach = if stands_in { reach(level, near) } else { near + COMES_EARLY };
        for part in parts {
            let Ok((is_away, is_there, has_scene)) = models.get(*part) else { continue };
            if is_away && distance < reach {
                commands.entity(*part).remove::<Away>();
            } else if may_go
                && !is_away
                && distance > reach + if has_scene { LEAVES_LATE } else { 0.0 }
                // Bevy would still bring a scene that is on its way.
                && is_there == has_scene
            {
                // What hangs on a hand goes first, as in `show`.
                for held in children.iter_descendants(*part).filter(|&it| scenes.contains(it)) {
                    commands.entity(held).try_despawn();
                }
                commands.entity(*part).remove::<(Shown, KeepStill, WorldAssetRoot)>().insert(Away);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use benskin_sim::quality::{Platform, Quality};

    use super::*;

    /// A camera at the start of the world, and someone with a model on a phone.
    fn street(tier: Quality) -> App {
        let mut app = App::new();
        app.insert_resource(QualityChoice { tier, platform: Platform::Phone })
            .add_systems(Update, come_and_go);
        app.world_mut().spawn((Camera3d::default(), GlobalTransform::IDENTITY));
        app
    }

    fn someone(app: &mut App, distance: f32) -> (Entity, Entity) {
        let place = Transform::from_xyz(distance, 0.0, 0.0);
        let body = app.world_mut().spawn((Going::default(), place, Visibility::Inherited)).id();
        let scene = (Shown::default(), WorldAssetRoot(Handle::default()));
        let model = app.world_mut().spawn((Model::Zebu, scene, ChildOf(body))).id();
        (body, model)
    }

    fn has_a_scene(app: &mut App, model: Entity) -> bool {
        app.update();
        let model = app.world().entity(model);
        assert_ne!(model.contains::<Away>(), model.contains::<WorldAssetRoot>());
        model.contains::<WorldAssetRoot>()
    }

    fn go_to(app: &mut App, body: Entity, distance: f32) {
        app.world_mut().get_mut::<Transform>(body).unwrap().translation.x = distance;
    }

    #[test]
    fn a_model_leaves_far_away_and_may_come_back_before_it_is_drawn() {
        let mut app = street(Quality::Low);
        let (body, model) = someone(&mut app, 60.0);
        app.world_mut().spawn((StandIn, ChildOf(body)));
        assert!(has_a_scene(&mut app, model));
        go_to(&mut app, body, 100.0);
        assert!(!has_a_scene(&mut app, model));
        go_to(&mut app, body, NEAR_WHEN_LIGHT + COMES_EARLY - 1.0);
        app.update();
        assert!(!app.world().entity(model).contains::<Away>());
    }

    #[test]
    fn a_higher_level_keeps_models_farther_away_and_the_highest_keeps_all() {
        for (tier, distance, stays) in [
            (Quality::Low, 100.0, false),
            (Quality::Medium, 100.0, true),
            (Quality::Medium, 150.0, false),
        ] {
            let mut app = street(tier);
            let (body, model) = someone(&mut app, distance);
            app.world_mut().spawn((StandIn, ChildOf(body)));
            assert_eq!(has_a_scene(&mut app, model), stays, "{tier:?} at {distance} m");
        }
        assert_eq!(reach(Level::Full, NEAR_WHEN_LIGHT), f32::INFINITY);
    }

    #[test]
    fn whoever_has_no_plain_shape_keeps_the_model_unless_all_of_them_is_hidden() {
        let mut app = street(Quality::Low);
        let (body, model) = someone(&mut app, 300.0);
        assert!(has_a_scene(&mut app, model));
        app.world_mut().entity_mut(body).insert(Visibility::Hidden);
        assert!(!has_a_scene(&mut app, model));
    }

    #[test]
    fn a_scene_on_its_way_arrives_before_it_can_leave() {
        let mut app = street(Quality::Low);
        let (body, model) = someone(&mut app, 300.0);
        app.world_mut().spawn((StandIn, ChildOf(body)));
        app.world_mut().entity_mut(model).remove::<Shown>();
        assert!(has_a_scene(&mut app, model));
        app.world_mut().entity_mut(model).insert(Shown::default());
        assert!(!has_a_scene(&mut app, model));
    }
}
