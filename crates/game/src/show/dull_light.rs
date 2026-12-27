//! A cheaper light for the ground, the town and the plants on a phone: `dull_light.wesl`.
//!
//! These cover most of the picture, and the graphics chip of a phone works on each of their pixels. A
//! shader is made without the light of the engine, instead of asking in each pixel, because a chip keeps
//! room for all that a shader could do.

use bevy::{
    prelude::*, render::render_resource::RenderPipelineDescriptor, shader::load_shader_library,
};

use crate::{
    finish::{Finished, TownPaint},
    flora::{Leafy, PlantPaint, Portrait},
    quality::QualityChoice,
    view::Earth,
    wet::Wet,
};

/// Whether a material has the light of a dull surface only. Its shader is another one then.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
pub(crate) struct Dull(pub(crate) bool);

impl Dull {
    /// Tells the shader, which has `@if(DULL)` where the two differ.
    pub(crate) fn tell(self, pipeline: &mut RenderPipelineDescriptor) {
        if self.0
            && let Some(fragment) = &mut pipeline.fragment
        {
            fragment.shader_defs.push("DULL".into());
        }
    }
}

/// Gives the weakest levels the cheaper light.
pub(crate) struct DullLightPlugin;

impl Plugin for DullLightPlugin {
    fn build(&self, app: &mut App) {
        // A test has nothing to draw with.
        if app.world().contains_resource::<Assets<Shader>>() {
            load_shader_library!(app, "dull_light.wesl");
        }
        app.add_systems(
            Update,
            (
                choose::<Earth, Wet>(|it| &it.0, |it| &mut it.extension.dull),
                choose::<TownPaint, Finished>(|it| &it.0, |it| &mut it.extension.dull),
                choose::<PlantPaint, Leafy>(|it| &it.leaves, |it| &mut it.extension.dull),
                choose::<PlantPaint, Portrait>(|it| &it.portraits, |it| &mut it.extension.dull),
            )
                .run_if(resource_exists_and_changed::<QualityChoice>),
        );
    }
}

/// What holds one material, and all of its kind. A part of the game that runs alone lacks some.
type Painted<'w, P, M> = (Option<Res<'w, P>>, Option<ResMut<'w, Assets<M>>>);

/// A system that sets the light of the one material in `P`, when it is not the right one.
fn choose<P: Resource, M: Asset>(
    paint: fn(&P) -> &Handle<M>,
    light: fn(&mut M) -> &mut Dull,
) -> impl FnMut(Res<QualityChoice>, Painted<P, M>) {
    move |choice, (holder, all)| {
        let (Some(holder), Some(mut all)) = (holder, all) else { return };
        if let Some(mut material) = all.get_mut(paint(&holder)) {
            *light(&mut material) = Dull(choice.level().is_light());
        }
    }
}

#[cfg(test)]
mod tests {
    use benskin_sim::quality::{Platform, Quality};

    use super::*;
    use crate::show::bounce;

    #[test]
    fn only_the_low_level_of_a_phone_has_the_cheaper_light() {
        let mut app = App::new();
        app.init_resource::<Assets<Wet>>().add_plugins(DullLightPlugin);
        let ground = app.world_mut().resource_mut::<Assets<Wet>>().add(Wet::default());
        app.insert_resource(Earth(ground.clone()));
        let mut is_dull_on = |tier, platform| {
            app.insert_resource(QualityChoice { tier, platform });
            app.update();
            let grounds = app.world().resource::<Assets<Wet>>();
            grounds.get(&ground).expect("it is there").extension.dull.0
        };
        assert!(is_dull_on(Quality::Low, Platform::Phone));
        assert!(!is_dull_on(Quality::Medium, Platform::Phone));
        assert!(!is_dull_on(Quality::High, Platform::Phone));
        assert!(!is_dull_on(Quality::Low, Platform::Computer));
    }

    #[test]
    fn the_ground_throws_back_the_same_colour_as_with_the_light_of_the_engine() {
        let shader = include_str!("dull_light.wesl");
        let numbers = shader
            .split_once("FROM_THE_GROUND: vec3<f32> = vec3(")
            .and_then(|(_, rest)| rest.split_once(')'))
            .expect("the shader names the colour")
            .0;
        let color = numbers.split(',').map(|it| it.trim().parse().expect("a number"));
        let color = Vec3::from_slice(&color.collect::<Vec<f32>>());
        assert!(color.abs_diff_eq(bounce::below(-1.0), 0.002), "{color}");
    }
}
