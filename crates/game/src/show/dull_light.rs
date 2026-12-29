//! A cheaper light for the ground, the town and the plants on a phone: `dull_light.wesl`.
//!
//! These cover most of the picture, and the graphics chip of a phone works on each of their pixels. A
//! shader is made without the light of the engine, instead of asking in each pixel, because a chip keeps
//! room for all that a shader could do.
//!
//! On all other levels, leaves and grass have a light of their own, `leaf_light` in the same file. It
//! looks like the light of the engine and costs far less where blades lie over each other.

use bevy::{
    pbr::{ExtendedMaterial, MaterialExtension},
    prelude::*,
    render::render_resource::RenderPipelineDescriptor,
    shader::load_shader_library,
};

use crate::{
    finish::Finish,
    flora::{Turning, Wind},
    quality::QualityChoice,
    wet::Water,
};

/// Whether a material has the light of a dull surface only. Its shader is another one then.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
pub(crate) struct Dull(pub(crate) bool);

impl Dull {
    /// Tells the shader, which has `@if(DULL)` where the two differ.
    pub(crate) fn tell(self, pipeline: &mut RenderPipelineDescriptor) {
        if let (Ok(probe), Some(fragment)) = (std::env::var("BENSKIN_LEAF"), &mut pipeline.fragment) {
            for word in probe.split(',').filter(|it| !it.is_empty()) {
                fragment.shader_defs.push(format!("PROBE_{word}").into());
            }
        }
        if self.0
            && let Some(fragment) = &mut pipeline.fragment
        {
            fragment.shader_defs.push("DULL".into());
        }
    }
}

/// Gives a phone the cheaper light, but not on its highest level.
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
                choose::<Water>(|it| &mut it.dull),
                choose::<Finish>(|it| &mut it.dull),
                choose::<Wind>(|it| &mut it.dull),
                choose::<Turning>(|it| &mut it.dull),
            )
                .run_if(resource_exists::<QualityChoice>),
        );
    }
}

/// All materials with this on top. A part of the game that runs alone lacks some.
type All<'w, E> = Option<ResMut<'w, Assets<ExtendedMaterial<StandardMaterial, E>>>>;

/// A system that gives the right light to each material that has another one. It looks in each frame,
/// because a detailed building brings a material of its own when it loads. There are few of them.
fn choose<E: MaterialExtension>(
    light: fn(&mut E) -> &mut Dull,
) -> impl FnMut(Res<QualityChoice>, All<E>)
where
    for<'a> Dull: From<&'a E>,
{
    move |choice, all| {
        let Some(mut all) = all else { return };
        let right = Dull(choice.has_cheaper_light());
        let others = all.iter().filter(|(_, it)| Dull::from(&it.extension) != right);
        for id in others.map(|(id, _)| id).collect::<Vec<_>>() {
            if let Some(mut material) = all.get_mut(id) {
                *light(&mut material.extension) = right;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use benskin_sim::quality::{Platform, Quality};

    use super::*;
    use crate::{
        finish::Finished,
        flora::{Leafy, Portrait},
        show::bounce,
        wet::Wet,
    };

    #[test]
    fn the_low_and_the_medium_level_of_a_phone_have_the_cheaper_light() {
        let mut app = App::new();
        app.init_resource::<Assets<Wet>>()
            .init_resource::<Assets<Finished>>()
            .init_resource::<Assets<Leafy>>()
            .init_resource::<Assets<Portrait>>()
            .add_plugins(DullLightPlugin);
        let mut is_dull_on = |tier, platform| {
            app.insert_resource(QualityChoice { tier, platform });
            // A building that loads later, while the level stays.
            app.update();
            let world = app.world_mut();
            world.resource_mut::<Assets<Wet>>().add(Wet::default());
            world.resource_mut::<Assets<Finished>>().add(Finished::default());
            world.resource_mut::<Assets<Leafy>>().add(Leafy::default());
            world.resource_mut::<Assets<Portrait>>().add(Portrait::default());
            app.update();
            let world = app.world();
            let mut lights = Vec::new();
            lights.extend(world.resource::<Assets<Wet>>().iter().map(|(_, it)| it.extension.dull));
            lights.extend(
                world.resource::<Assets<Finished>>().iter().map(|(_, it)| it.extension.dull),
            );
            lights
                .extend(world.resource::<Assets<Leafy>>().iter().map(|(_, it)| it.extension.dull));
            lights.extend(
                world.resource::<Assets<Portrait>>().iter().map(|(_, it)| it.extension.dull),
            );
            assert!(lights.iter().all(|it| *it == lights[0]), "{lights:?}");
            lights[0].0
        };
        assert!(is_dull_on(Quality::Low, Platform::Phone));
        assert!(is_dull_on(Quality::Medium, Platform::Phone));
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

    #[test]
    fn leaves_keep_the_shadows_of_the_sun_in_their_own_light() {
        for shader in [include_str!("flora/leafy.wesl"), include_str!("flora/portrait.wesl")] {
            assert!(shader.contains("let lit = leaf_light(pbr_input);"));
        }
        let light = include_str!("dull_light.wesl");
        let of_leaves = light.split_once("fn leaf_light").expect("leaves have a light").1;
        let of_leaves = of_leaves.split_once("\n}").expect("it ends").0;
        assert!(of_leaves.contains("past = fetch_directional_shadow("));
    }
}
